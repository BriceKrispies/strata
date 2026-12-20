#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc_1::*;
use nmkp_std_char_cyc_2::*;
use nmkp_std_char_cyc_3::*;
use nmkp_std_char_cyc_4::*;
use nmkp_std_char_cyc_5::*;
use nmkp_std_char_cyc_6::*;
use nmkp_std_char_cyc_7::*;
use nmkp_std_char_cyc_8::*;
use nmkp_std_cmp::*;
use nmkp_std_crypto::*;
use nmkp_std_eq::*;
use nmkp_std_f64::*;
use nmkp_std_int::*;
use nmkp_std_json::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_activation::*;
use nmkp_strata_kernel_agents_cyc_1::*;
use nmkp_strata_kernel_agents_cyc_2::*;
use nmkp_strata_kernel_agents_cyc_3::*;
use nmkp_strata_kernel_agents_cyc_4::*;
use nmkp_strata_kernel_approvals::*;
use nmkp_strata_kernel_automation::*;
use nmkp_strata_kernel_blocks::*;
use nmkp_strata_kernel_canon::*;
use nmkp_strata_kernel_capabilities::*;
use nmkp_strata_kernel_debug_cyc_1::*;
use nmkp_strata_kernel_debug_cyc_2::*;
use nmkp_strata_kernel_declared_types::*;
use nmkp_strata_kernel_intent::*;
use nmkp_strata_kernel_json::*;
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
use nmkp_strata_types_3::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_552c482f {
C0,
C1(Tstrata_kernel_triggers_Scopes),
}
#[derive(Clone)]
pub struct Tstd_Option_552c482f { pub v: Arc<__nm_Tstd_Option_552c482f> }

impl Tstd_Option_552c482f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C0) } }
}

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
pub struct Tstrata_kernel_triggers_LostAuthority {
pub f_0: Tstrata_types_WorkflowId,
pub f_1: Tstrata_types_PrincipalId,
pub f_2: Tstrata_types_RoleId,
pub f_3: Arc<str>,
}

impl Tstrata_kernel_triggers_LostAuthority {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_triggers_LostAuthority { f_0: Tstrata_types_WorkflowId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_2: Tstrata_types_RoleId { f_0: Arc::<str>::from("") }, f_3: Arc::<str>::from("") } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_triggers_Reads {
C0(Tstrata_types_Scope, Arc<str>),
C1(Tstrata_types_Scope, Arc<str>, Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_kernel_triggers_Reads { pub v: Arc<__nm_Tstrata_kernel_triggers_Reads> }

impl Tstrata_kernel_triggers_Reads {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_triggers_Reads { v: Arc::new(__nm_Tstrata_kernel_triggers_Reads::C0(Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) }, Arc::<str>::from(""))) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_triggers_Scopes {
pub f_0: Tstd_Option_f8e46209,
pub f_1: Tstd_Option_f8e46209,
pub f_2: Tstd_Option_f8e46209,
}

impl Tstrata_kernel_triggers_Scopes {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_triggers_Scopes { f_0: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_1: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_2: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_cd1932ba {
C0(Tstd_Option_552c482f),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_cd1932ba { pub v: Arc<__nm_Tstrata_types_Result_cd1932ba> }

impl Tstrata_types_Result_cd1932ba {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C0(Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C0) })) } }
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

pub fn k_strata_kernel_agents_agents_of_f294e576_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema) -> Tstd_Set_129b97bf {
let mut t_0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_10: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut v_11: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_13: Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_PrincipalId> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> Tstrata_types_PrincipalId { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_PrincipalId>);
let mut t_14: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut r_18: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_23: u64 = 0u64;
let mut t_24: u64 = 0u64;
let mut t_26: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_27: Arc<str> = Arc::<str>::from("");
let mut r_28: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a1.clone());
t_2 = k_std_map_keys_3a6562bb(a0);
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.agents.agents_of");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = t_4.f_2.clone();
t_9 = k_std_set_elements_46e3272e(t_8);
t_3 = k_std_array_concat_14a561e9_u(t_3, t_9);
t_5 = (t_5).wrapping_add(1u64);
}
t_10 = a1.f_21.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_18 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_11 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> Tstrata_types_PrincipalId { k_strata_kernel_agents_agents_of_f294e576_u_l_12(_a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_PrincipalId>) };
t_14 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_15 = 0u64;
t_16 = (v_11.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.agents.agents_of");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
{ let __v = (&*(t_13.clone()))(v_11[__nm_ix(t_15)].clone()); __nm_push("strata.kernel.agents.agents_of", &mut t_14, __v); }
t_15 = (t_15).wrapping_add(1u64);
}
r_18 = t_14;
}
_ => {
__nm_trap();
}
}
}
t_19 = k_std_array_concat_14a561e9_u(t_3, r_18);
t_20 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_21 = t_20;
t_23 = 0u64;
t_24 = (t_19.len() as u64);
'l_L_25: loop {
__nm_tick("strata.kernel.agents.agents_of");
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = t_19[__nm_ix(t_23)].clone();
t_26 = k_strata_kernel_agents_agent_named_60dd6bb0(t_22.clone());
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_28 = t_21;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_27 = __f0.clone();
r_28 = { let mut __t = t_21; let __v = t_22; __nm_push("strata.kernel.agents.agents_of", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_21 = r_28;
t_23 = (t_23).wrapping_add(1u64);
}
return k_std_set_of_array_c128c3e2_u(t_0, t_21);
}

pub fn k_strata_kernel_agents_agents_of_f294e576_u_l_12(mut a0: Tstrata_types_ScopedRole) -> Tstrata_types_PrincipalId {
return a0.f_0.clone();
}

pub fn k_strata_kernel_agents_made_by_b9c03b91_u(mut a0: Tstd_Tuple2_aa4f8bcf, mut a1: Tstd_Tuple2_aa4f8bcf) -> Tstd_Option_ac72a09a {
let mut t_0: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_2: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_5: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_6: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_11: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_12: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_21: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_22: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_23: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut r_30: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_31: Arc<str> = Arc::<str>::from("");
let mut r_32: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut r_34: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = a1.f_0.clone();
t_1 = a1.f_1.clone();
t_2 = k_strata_kernel_agents_agents_of_f294e576_u(t_0, t_1);
t_3 = k_std_set_elements_46e3272e(t_2);
t_4 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.agents.made_by");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_10 = a1.f_0.clone();
t_11 = a1.f_1.clone();
t_12 = k_strata_kernel_agents_admin_powers_9aa32daf_u(t_10, t_11, t_6.clone());
t_13 = k_std_set_elements_d9bfcab4(t_12);
t_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_15 = t_14;
t_17 = 0u64;
t_18 = (t_13.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.agents.made_by");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_13[__nm_ix(t_17)].clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_20 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_21 = a0.f_0.clone();
t_22 = a0.f_1.clone();
t_23 = k_strata_kernel_agents_admin_powers_9aa32daf_u(t_21, t_22, t_6.clone());
t_24 = k_std_set_has_d3ea80de_u(t_20, t_23, t_16.clone());
t_25 = ((t_24) ^ (1u8));
if (t_25) != 0 {
t_26 = t_6.f_0.clone();
t_27 = __nm_cat(&*(Arc::<str>::from(" would hold an administration power: ")), &*(t_16));
t_28 = __nm_cat(&*(t_26), &*(t_27));
t_29 = __nm_cat(&*(Arc::<str>::from("the agent ")), &*(t_28));
r_30 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_29)) };
} else {
r_30 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_32 = r_30;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_31 = __f0.clone();
r_32 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
t_15 = r_32;
t_17 = (t_17).wrapping_add(1u64);
}
r_34 = t_15;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_33 = __f0.clone();
r_34 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_33)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_34;
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_kernel_duties_conflicts_f8895411_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema) -> Tstd_Set_dc075c48 {
let mut t_0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_1: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_2: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_3: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_4: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_6: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_7: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_8: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_13: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_14: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_15: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut v_16: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_17: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_19: Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_PrincipalId> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> Tstrata_types_PrincipalId { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_PrincipalId>);
let mut t_20: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut r_24: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_25: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_27: Tstd_Set_dc075c48 = Tstd_Set_dc075c48::__nm_zero();
let mut t_28: Tstd_Set_dc075c48 = Tstd_Set_dc075c48::__nm_zero();
let mut t_29: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut x_33: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_34: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_35: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_36: u8 = 0u8;
let mut t_37: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_38: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_39: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_40: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_41: u64 = 0u64;
let mut t_42: u64 = 0u64;
let mut t_44: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_45: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_46: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_47: Arc<Vec<Tstrata_types_SeparationDef>> = Arc::new(Vec::new());
let mut t_48: Tstd_Set_dc075c48 = Tstd_Set_dc075c48::__nm_zero();
let mut t_49: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_50: u64 = 0u64;
let mut t_51: u64 = 0u64;
let mut t_53: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_54: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: u8 = 0u8;
let mut t_57: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_58: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: u8 = 0u8;
let mut t_61: u8 = 0u8;
let mut t_62: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_63: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>>);
let mut t_64: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_65: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>);
let mut t_66: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_67: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>);
let mut t_68: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_69: Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple4_ff2235b7| -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>);
let mut t_70: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Tstd_Tuple4_ff2235b7 = Tstd_Tuple4_ff2235b7::__nm_zero();
let mut r_77: Tstd_Set_dc075c48 = Tstd_Set_dc075c48::__nm_zero();
let mut r_78: Tstd_Set_dc075c48 = Tstd_Set_dc075c48::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_1 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_3 = k_std_map_keys_3a6562bb(a0.clone());
t_4 = k_std_set_of_array_c128c3e2_u(t_2, t_3);
t_5 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a1.clone());
t_6 = k_std_set_empty_f826041f();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.duties.conflicts");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
t_12 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_13 = t_8.f_2.clone();
t_7 = k_std_set_union_8196d67e_u(t_12, t_7, t_13);
t_9 = (t_9).wrapping_add(1u64);
}
t_14 = k_std_set_union_8196d67e_u(t_1, t_4, t_7);
t_15 = a1.f_21.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_24 = k_std_set_empty_f826041f();
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_16 = __f0.clone();
t_17 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_19 = { (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> Tstrata_types_PrincipalId { k_strata_kernel_duties_conflicts_f8895411_u_l_18(_a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_PrincipalId>) };
t_20 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_21 = 0u64;
t_22 = (v_16.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.duties.conflicts");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
{ let __v = (&*(t_19.clone()))(v_16[__nm_ix(t_21)].clone()); __nm_push("strata.kernel.duties.conflicts", &mut t_20, __v); }
t_21 = (t_21).wrapping_add(1u64);
}
r_24 = k_std_set_of_array_c128c3e2_u(t_17, t_20);
}
_ => {
__nm_trap();
}
}
}
t_25 = k_std_set_union_8196d67e_u(t_0, t_14, r_24);
t_26 = k_std_set_elements_46e3272e(t_25);
t_27 = k_std_set_empty_79e6692b();
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.duties.conflicts");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_26[__nm_ix(t_30)].clone();
x_33 = k_strata_kernel_duties_roles_held_f95cc0d8_u(a0.clone(), a1.clone(), t_29.clone());
t_34 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_35 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_36 = k_std_set_has_4580e789_u(t_34, x_33.clone(), t_35);
if (t_36) != 0 {
r_78 = t_28;
} else {
t_37 = k_std_set_elements_7ed4fff1(x_33);
t_38 = k_std_set_empty_f00da84b();
t_39 = t_38;
t_41 = 0u64;
t_42 = (t_37.len() as u64);
'l_L_43: loop {
__nm_tick("strata.kernel.duties.conflicts");
if ((((t_41) >= (t_42)) as u8)) != 0 {
break 'l_L_43;
} else {
}
t_40 = t_37[__nm_ix(t_41)].clone();
t_44 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_45 = k_strata_kernel_rules_role_capabilities_72752e36_u(a1.clone(), t_40);
t_39 = k_std_set_union_d531662b_u(t_44, t_39, t_45);
t_41 = (t_41).wrapping_add(1u64);
}
x_46 = t_39;
t_47 = k_strata_kernel_duties_effective_cbf989f4(a1.clone());
t_48 = t_28;
t_50 = 0u64;
t_51 = (t_47.len() as u64);
'l_L_52: loop {
__nm_tick("strata.kernel.duties.conflicts");
if ((((t_50) >= (t_51)) as u8)) != 0 {
break 'l_L_52;
} else {
}
t_49 = t_47[__nm_ix(t_50)].clone();
t_53 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_54 = t_49.f_1.clone();
t_55 = t_54.f_0.clone();
t_56 = k_std_set_has_d3ea80de_u(t_53, x_46.clone(), t_55);
t_57 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_58 = t_49.f_3.clone();
t_59 = t_58.f_0.clone();
t_60 = k_std_set_has_d3ea80de_u(t_57, x_46.clone(), t_59);
t_61 = ((t_56) & (t_60));
if (t_61) != 0 {
t_62 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_63 = k_std_Tuple4_cmp_6ba4ded7(t_62);
t_64 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_65 = (&*(t_63))(t_64);
t_66 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_67 = (&*(t_65))(t_66);
t_68 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_69 = (&*(t_67))(t_68);
t_70 = t_49.f_0.clone();
t_71 = t_70.f_0.clone();
t_72 = t_49.f_1.clone();
t_73 = t_72.f_0.clone();
t_74 = t_49.f_3.clone();
t_75 = t_74.f_0.clone();
t_76 = Tstd_Tuple4_ff2235b7 { f_0: t_29.clone(), f_1: t_71, f_2: t_73, f_3: t_75 };
r_77 = k_std_set_insert_d1341d3e_u(t_69, t_48, t_76);
} else {
r_77 = t_48;
}
t_48 = r_77;
t_50 = (t_50).wrapping_add(1u64);
}
r_78 = t_48;
}
t_28 = r_78;
t_30 = (t_30).wrapping_add(1u64);
}
return t_28;
}

pub fn k_strata_kernel_duties_conflicts_f8895411_u_l_18(mut a0: Tstrata_types_ScopedRole) -> Tstrata_types_PrincipalId {
return a0.f_0.clone();
}

pub fn k_strata_kernel_duties_effective_cbf989f4(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_SeparationDef>> {
let mut t_0: Arc<Vec<Tstrata_kernel_duties_Separation>> = Arc::new(Vec::new());
let mut t_10: Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> Tstrata_types_SeparationDef> = (Arc::new(|_p0: Tstrata_kernel_duties_Separation| -> Tstrata_types_SeparationDef { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> Tstrata_types_SeparationDef>);
let mut t_11: Arc<Vec<Tstrata_types_SeparationDef>> = Arc::new(Vec::new());
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut v_16: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut r_17: Arc<Vec<Tstrata_types_SeparationDef>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_duties_SEPARATIONS_54ab75b5(0u8);
t_10 = { (Arc::new(move |_a0: Tstrata_kernel_duties_Separation| -> Tstrata_types_SeparationDef { k_strata_kernel_duties_effective_cbf989f4_l_1(_a0) }) as Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> Tstrata_types_SeparationDef>) };
t_11 = Arc::new(Vec::<Tstrata_types_SeparationDef>::new());
t_12 = 0u64;
t_13 = (t_0.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.duties.effective");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
{ let __v = (&*(t_10.clone()))(t_0[__nm_ix(t_12)].clone()); __nm_push("strata.kernel.duties.effective", &mut t_11, __v); }
t_12 = (t_12).wrapping_add(1u64);
}
t_15 = a0.f_24.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_a89b1db4::C0 => {
r_17 = Arc::new(Vec::<Tstrata_types_SeparationDef>::new());
}
__nm_Tstd_Option_a89b1db4::C1(__f0) => {
v_16 = __f0.clone();
r_17 = k_std_map_values_e9e333c4(v_16);
}
_ => {
__nm_trap();
}
}
}
return k_std_array_concat_77768f39_u(t_11, r_17);
}

pub fn k_strata_kernel_duties_effective_cbf989f4_l_1(mut a0: Tstrata_kernel_duties_Separation) -> Tstrata_types_SeparationDef {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
t_2 = a0.f_0.clone();
t_3 = Tstrata_types_SeparationId { f_0: t_2 };
t_4 = a0.f_2.clone();
t_5 = Tstrata_types_CapabilityName { f_0: t_4 };
t_6 = a0.f_1.clone();
t_7 = a0.f_4.clone();
t_8 = Tstrata_types_CapabilityName { f_0: t_7 };
t_9 = a0.f_3.clone();
return Tstrata_types_SeparationDef { f_0: t_3, f_1: t_5, f_2: t_6, f_3: t_8, f_4: t_9 };
}

pub fn k_strata_kernel_duties_made_by_87134150_u(mut a0: Tstd_Tuple2_aa4f8bcf, mut a1: Tstd_Tuple2_aa4f8bcf) -> Tstd_Option_ac72a09a {
let mut t_13: Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> u8> = (Arc::new(|_p0: Tstd_Tuple4_ff2235b7| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> u8>);
let mut t_14: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_15: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_16: Tstd_Set_dc075c48 = Tstd_Set_dc075c48::__nm_zero();
let mut t_17: Arc<Vec<Tstd_Tuple4_ff2235b7>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstd_Tuple4_ff2235b7>> = Arc::new(Vec::new());
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_35: Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> u8> = (Arc::new(|_p0: Tstd_Tuple4_ff2235b7| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> u8>);
let mut t_36: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_37: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_38: Tstd_Set_dc075c48 = Tstd_Set_dc075c48::__nm_zero();
let mut t_39: Arc<Vec<Tstd_Tuple4_ff2235b7>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<Tstd_Tuple4_ff2235b7>> = Arc::new(Vec::new());
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut x_43: Tstd_Tuple4_ff2235b7 = Tstd_Tuple4_ff2235b7::__nm_zero();
let mut t_58: Arc<dyn Fn(Tstrata_types_SeparationDef) -> u8> = (Arc::new(|_p0: Tstrata_types_SeparationDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SeparationDef) -> u8>);
let mut t_59: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_60: Arc<Vec<Tstrata_types_SeparationDef>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<Tstrata_types_SeparationDef>> = Arc::new(Vec::new());
let mut t_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut t_64: u8 = 0u8;
let mut t_79: Arc<dyn Fn(Tstrata_types_SeparationDef) -> u8> = (Arc::new(|_p0: Tstrata_types_SeparationDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SeparationDef) -> u8>);
let mut t_80: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_81: Arc<Vec<Tstrata_types_SeparationDef>> = Arc::new(Vec::new());
let mut t_82: Arc<Vec<Tstrata_types_SeparationDef>> = Arc::new(Vec::new());
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut x_85: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_86: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut r_94: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_95: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_13 = { let __c0 = a0.f_0.clone(); let __c1 = a0.f_1.clone(); (Arc::new(move |_a0: Tstd_Tuple4_ff2235b7| -> u8 { k_strata_kernel_duties_made_by_87134150_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> u8>) };
t_14 = a1.f_0.clone();
t_15 = a1.f_1.clone();
t_16 = k_strata_kernel_duties_conflicts_f8895411_u(t_14, t_15);
t_17 = k_std_set_elements_471df1d4(t_16);
t_18 = k_std_array_filter_66e6161d_u(t_13, t_17);
t_19 = __nm_bofu((((t_18.len() as u64)) as u128));
t_20 = Big::S(0i64);
t_21 = __nm_beq(t_19, t_20);
if (t_21) != 0 {
r_95 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
} else {
t_35 = { let __c0 = a0.f_0.clone(); let __c1 = a0.f_1.clone(); (Arc::new(move |_a0: Tstd_Tuple4_ff2235b7| -> u8 { k_strata_kernel_duties_made_by_87134150_u_l_22(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> u8>) };
t_36 = a1.f_0.clone();
t_37 = a1.f_1.clone();
t_38 = k_strata_kernel_duties_conflicts_f8895411_u(t_36, t_37);
t_39 = k_std_set_elements_471df1d4(t_38);
t_40 = k_std_array_filter_66e6161d_u(t_35, t_39);
t_41 = Big::S(0i64);
t_42 = __nm_bofu((((t_40.len() as u64)) as u128));
if (((__nm_blt(t_41.clone(), Big::S(0i64))) | (__nm_ble(t_42, t_41.clone())))) != 0 {
__nm_fail("strata.kernel.duties.made_by", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_43 = t_40[__nm_ix(((__nm_btos(t_41)) as u64))].clone();
t_58 = { let __c0 = x_43.f_1.clone(); let __c1 = x_43.f_2.clone(); let __c2 = x_43.f_3.clone(); (Arc::new(move |_a0: Tstrata_types_SeparationDef| -> u8 { k_strata_kernel_duties_made_by_87134150_u_l_44(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SeparationDef) -> u8>) };
t_59 = a1.f_1.clone();
t_60 = k_strata_kernel_duties_effective_cbf989f4(t_59);
t_61 = k_std_array_filter_917370f7_u(t_58, t_60);
t_62 = __nm_bofu((((t_61.len() as u64)) as u128));
t_63 = Big::S(0i64);
t_64 = __nm_beq(t_62, t_63);
if (t_64) != 0 {
r_94 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
} else {
t_79 = { let __c0 = x_43.f_1.clone(); let __c1 = x_43.f_2.clone(); let __c2 = x_43.f_3.clone(); (Arc::new(move |_a0: Tstrata_types_SeparationDef| -> u8 { k_strata_kernel_duties_made_by_87134150_u_l_65(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SeparationDef) -> u8>) };
t_80 = a1.f_1.clone();
t_81 = k_strata_kernel_duties_effective_cbf989f4(t_80);
t_82 = k_std_array_filter_917370f7_u(t_79, t_81);
t_83 = Big::S(0i64);
t_84 = __nm_bofu((((t_82.len() as u64)) as u128));
if (((__nm_blt(t_83.clone(), Big::S(0i64))) | (__nm_ble(t_84, t_83.clone())))) != 0 {
__nm_fail("strata.kernel.duties.made_by", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_85 = t_82[__nm_ix(((__nm_btos(t_83)) as u64))].clone();
t_86 = x_43.f_0.clone();
t_87 = t_86.f_0.clone();
t_88 = x_85.f_2.clone();
t_89 = x_85.f_4.clone();
t_90 = __nm_cat(&*(Arc::<str>::from(" and the role that ")), &*(t_89));
t_91 = __nm_cat(&*(t_88), &*(t_90));
t_92 = __nm_cat(&*(Arc::<str>::from(" would hold the role that ")), &*(t_91));
t_93 = __nm_cat(&*(t_87), &*(t_92));
r_94 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_93)) };
}
r_95 = r_94;
}
return r_95;
}

pub fn k_strata_kernel_duties_made_by_87134150_u_l_0(mut cp_9: Tstd_Map_b4c7e4e8, mut cp_10: Tstrata_types_TenantSchema, mut a0: Tstd_Tuple4_ff2235b7) -> u8 {
let mut t_1: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_2: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>>);
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>);
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>);
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple4_ff2235b7| -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>);
let mut t_11: Tstd_Set_dc075c48 = Tstd_Set_dc075c48::__nm_zero();
let mut t_12: u8 = 0u8;
t_1 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_2 = k_std_Tuple4_cmp_6ba4ded7(t_1);
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = (&*(t_2))(t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = (&*(t_4))(t_5);
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = (&*(t_6))(t_7);
t_11 = k_strata_kernel_duties_conflicts_f8895411_u(cp_9, cp_10);
t_12 = k_std_set_has_77722f10_u(t_8, t_11, a0);
return ((t_12) ^ (1u8));
}

pub fn k_strata_kernel_duties_made_by_87134150_u_l_22(mut cp_31: Tstd_Map_b4c7e4e8, mut cp_32: Tstrata_types_TenantSchema, mut a0: Tstd_Tuple4_ff2235b7) -> u8 {
let mut t_23: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_24: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>>);
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>);
let mut t_27: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_28: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>);
let mut t_29: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_30: Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple4_ff2235b7| -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>);
let mut t_33: Tstd_Set_dc075c48 = Tstd_Set_dc075c48::__nm_zero();
let mut t_34: u8 = 0u8;
t_23 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_24 = k_std_Tuple4_cmp_6ba4ded7(t_23);
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_26 = (&*(t_24))(t_25);
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_28 = (&*(t_26))(t_27);
t_29 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_30 = (&*(t_28))(t_29);
t_33 = k_strata_kernel_duties_conflicts_f8895411_u(cp_31, cp_32);
t_34 = k_std_set_has_77722f10_u(t_30, t_33, a0);
return ((t_34) ^ (1u8));
}

pub fn k_strata_kernel_duties_made_by_87134150_u_l_44(mut cp_47: Arc<str>, mut cp_51: Arc<str>, mut cp_56: Arc<str>, mut a0: Tstrata_types_SeparationDef) -> u8 {
let mut t_45: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_48: u8 = 0u8;
let mut t_49: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut t_54: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_57: u8 = 0u8;
t_45 = a0.f_0.clone();
t_46 = t_45.f_0.clone();
t_48 = k_std_eq_str_3d2bf7a2_u(t_46, cp_47);
t_49 = a0.f_1.clone();
t_50 = t_49.f_0.clone();
t_52 = k_std_eq_str_3d2bf7a2_u(t_50, cp_51);
t_53 = ((t_48) & (t_52));
t_54 = a0.f_3.clone();
t_55 = t_54.f_0.clone();
t_57 = k_std_eq_str_3d2bf7a2_u(t_55, cp_56);
return ((t_53) & (t_57));
}

pub fn k_strata_kernel_duties_made_by_87134150_u_l_65(mut cp_68: Arc<str>, mut cp_72: Arc<str>, mut cp_77: Arc<str>, mut a0: Tstrata_types_SeparationDef) -> u8 {
let mut t_66: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_69: u8 = 0u8;
let mut t_70: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_73: u8 = 0u8;
let mut t_74: u8 = 0u8;
let mut t_75: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_78: u8 = 0u8;
t_66 = a0.f_0.clone();
t_67 = t_66.f_0.clone();
t_69 = k_std_eq_str_3d2bf7a2_u(t_67, cp_68);
t_70 = a0.f_1.clone();
t_71 = t_70.f_0.clone();
t_73 = k_std_eq_str_3d2bf7a2_u(t_71, cp_72);
t_74 = ((t_69) & (t_73));
t_75 = a0.f_3.clone();
t_76 = t_75.f_0.clone();
t_78 = k_std_eq_str_3d2bf7a2_u(t_76, cp_77);
return ((t_74) & (t_78));
}

pub fn k_strata_kernel_duties_roles_held_f95cc0d8_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_PrincipalId) -> Tstd_Set_a4e5261e {
let mut t_0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_3: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_5: Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_RoleId> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> Tstrata_types_RoleId { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_RoleId>);
let mut t_6: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(a0, a1.clone(), a2.clone());
t_2 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_3 = k_strata_kernel_scoped_of_8d431571_u(a1, a2);
t_5 = { (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> Tstrata_types_RoleId { k_strata_kernel_duties_roles_held_f95cc0d8_u_l_4(_a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_RoleId>) };
t_6 = Arc::new(Vec::<Tstrata_types_RoleId>::new());
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.duties.roles_held");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
{ let __v = (&*(t_5.clone()))(t_3[__nm_ix(t_7)].clone()); __nm_push("strata.kernel.duties.roles_held", &mut t_6, __v); }
t_7 = (t_7).wrapping_add(1u64);
}
t_10 = k_std_set_of_array_d69bd383_u(t_2, t_6);
return k_std_set_union_8cc807ba_u(t_0, t_1, t_10);
}

pub fn k_strata_kernel_duties_roles_held_f95cc0d8_u_l_4(mut a0: Tstrata_types_ScopedRole) -> Tstrata_types_RoleId {
return a0.f_1.clone();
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

pub fn k_strata_kernel_ledger_account_key_30bdee25(mut a0: Tstrata_types_LedgerAccountId) -> Arc<str> {
let mut t_0: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
t_0 = a0.f_0.clone();
return t_0.f_0.clone();
}

pub fn k_strata_kernel_ledger_apply_6e91e61b_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_LedgerDelta) -> Tstrata_types_TenantState {
let mut t_0: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_1: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut r_2: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut x_3: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_4: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_7: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_10: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_11: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_12: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_13: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_16: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_23: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_24: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_25: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_28: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_29: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_30: u8 = 0u8;
let mut t_31: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_32: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_33: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_36: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_37: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_38: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_39: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_40: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_43: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_44: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_48: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_49: u64 = 0u64;
let mut t_50: u64 = 0u64;
let mut t_57: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_58: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_60: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_68: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_69: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_70: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_71: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_72: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_73: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_74: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut x_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_77: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_78: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_79: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_80: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_81: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_87: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_88: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_89: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_90: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_91: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_92: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_93: u64 = 0u64;
let mut t_94: u64 = 0u64;
let mut t_100: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_101: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_102: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_103: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_104: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_109: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_110: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_111: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_112: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_113: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_114: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut x_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_117: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_118: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_119: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_125: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_126: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_127: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut r_128: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut x_129: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_130: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_133: u64 = 0u64;
let mut t_134: u64 = 0u64;
let mut t_135: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_136: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_137: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_138: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_139: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_140: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
t_0 = a0.f_9.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_2 = k_strata_kernel_ledger_empty_state_890defb4(0u8);
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerDelta::C0(__f0) => {
v_4 = __f0.clone();
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = x_3.f_0.clone();
t_7 = v_4.f_0.clone();
t_8 = k_strata_kernel_ledger_account_key_30bdee25(t_7);
t_9 = k_std_map_insert_c33152ce_u(t_5, t_6, t_8, v_4);
t_10 = x_3.f_1.clone();
t_11 = x_3.f_2.clone();
r_128 = Tstrata_types_LedgerState { f_0: t_9, f_1: t_10, f_2: t_11 };
}
__nm_Tstrata_types_LedgerDelta::C1(__f0) => {
v_12 = __f0.clone();
t_13 = x_3.f_0.clone();
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = x_3.f_1.clone();
t_16 = v_12.f_0.clone();
t_17 = k_strata_kernel_ledger_account_key_30bdee25(t_16);
t_22 = { let __c0 = v_12.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_apply_6e91e61b_u_l_18(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_23 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_24 = x_3.f_1.clone();
t_25 = v_12.f_0.clone();
t_26 = k_strata_kernel_ledger_account_key_30bdee25(t_25);
t_27 = k_std_map_get_1c58c2e9_u(t_23, t_24, t_26);
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_29 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_28 = __f0.clone();
r_29 = v_28;
}
_ => {
__nm_trap();
}
}
}
t_30 = k_std_array_any_618d8fc9_u(t_22, r_29);
if (t_30) != 0 {
t_31 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_32 = x_3.f_1.clone();
t_33 = v_12.f_0.clone();
t_34 = k_strata_kernel_ledger_account_key_30bdee25(t_33);
t_35 = k_std_map_get_1c58c2e9_u(t_31, t_32, t_34);
{ let __nm_s = t_35;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_37 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_36 = __f0.clone();
r_37 = v_36;
}
_ => {
__nm_trap();
}
}
}
r_70 = r_37;
} else {
t_38 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_39 = x_3.f_1.clone();
t_40 = v_12.f_0.clone();
t_41 = k_strata_kernel_ledger_account_key_30bdee25(t_40);
t_42 = k_std_map_get_1c58c2e9_u(t_38, t_39, t_41);
{ let __nm_s = t_42;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_44 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_43 = __f0.clone();
r_44 = v_43;
}
_ => {
__nm_trap();
}
}
}
t_45 = { let mut __t = r_44; let __v = v_12; __nm_push("strata.kernel.ledger.apply", &mut __t, __v); __t };
t_46 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_47 = t_46;
t_49 = 0u64;
t_50 = (t_45.len() as u64);
'l_L_51: loop {
__nm_tick("strata.kernel.ledger.apply");
if ((((t_49) >= (t_50)) as u8)) != 0 {
break 'l_L_51;
} else {
}
t_48 = t_45[__nm_ix(t_49)].clone();
t_57 = { let __c0 = t_48.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_apply_6e91e61b_u_l_52(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_58 = k_std_array_filter_b5f35768_u(t_57, t_47.clone());
t_59 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_60 = { let mut __t = t_59; let __v = t_48.clone(); __nm_push("strata.kernel.ledger.apply", &mut __t, __v); __t };
t_61 = k_std_array_concat_da9859ec_u(t_58, t_60);
t_68 = { let __c0 = t_48; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_apply_6e91e61b_u_l_62(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_69 = k_std_array_filter_b5f35768_u(t_68, t_47);
t_47 = k_std_array_concat_da9859ec_u(t_61, t_69);
t_49 = (t_49).wrapping_add(1u64);
}
r_70 = t_47;
}
t_71 = k_std_map_insert_9dcaf6ae_u(t_14, t_15, t_17, r_70);
t_72 = x_3.f_2.clone();
r_128 = Tstrata_types_LedgerState { f_0: t_13, f_1: t_71, f_2: t_72 };
}
__nm_Tstrata_types_LedgerDelta::C2(__f0) => {
v_73 = __f0.clone();
t_74 = v_73.f_6.clone();
x_75 = k_strata_kernel_ledger_scope_text_dc8db58d(t_74);
t_76 = x_3.f_2.clone();
{ let __nm_s = t_76;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_78 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_77 = __f0.clone();
r_78 = v_77;
}
_ => {
__nm_trap();
}
}
}
x_79 = r_78;
t_80 = x_3.f_0.clone();
t_81 = x_3.f_1.clone();
t_87 = { let __c0 = v_73.f_0.clone(); let __c1 = v_73.f_1.clone(); let __c2 = x_75; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_apply_6e91e61b_u_l_82(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_88 = k_std_array_filter_8eab7c17_u(t_87, x_79);
t_89 = { let mut __t = t_88; let __v = v_73; __nm_push("strata.kernel.ledger.apply", &mut __t, __v); __t };
t_90 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_91 = t_90;
t_93 = 0u64;
t_94 = (t_89.len() as u64);
'l_L_95: loop {
__nm_tick("strata.kernel.ledger.apply");
if ((((t_93) >= (t_94)) as u8)) != 0 {
break 'l_L_95;
} else {
}
t_92 = t_89[__nm_ix(t_93)].clone();
t_100 = { let __c0 = t_92.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_apply_6e91e61b_u_l_96(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_101 = k_std_array_filter_8eab7c17_u(t_100, t_91.clone());
t_102 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_103 = { let mut __t = t_102; let __v = t_92.clone(); __nm_push("strata.kernel.ledger.apply", &mut __t, __v); __t };
t_104 = k_std_array_concat_006338b0_u(t_101, t_103);
t_109 = { let __c0 = t_92; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_apply_6e91e61b_u_l_105(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_110 = k_std_array_filter_8eab7c17_u(t_109, t_91);
t_91 = k_std_array_concat_006338b0_u(t_104, t_110);
t_93 = (t_93).wrapping_add(1u64);
}
t_111 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(t_91)) };
r_128 = Tstrata_types_LedgerState { f_0: t_80, f_1: t_81, f_2: t_111 };
}
__nm_Tstrata_types_LedgerDelta::C3(__f0, __f1, __f2) => {
v_112 = __f0.clone();
v_113 = __f1.clone();
v_114 = __f2.clone();
x_115 = v_114.f_0.clone();
t_116 = x_3.f_0.clone();
t_117 = x_3.f_1.clone();
t_118 = x_3.f_2.clone();
{ let __nm_s = t_118;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_127 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) };
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_119 = __f0.clone();
t_125 = { let __c0 = v_112; let __c1 = v_113; let __c2 = x_115; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_apply_6e91e61b_u_l_120(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_126 = k_std_array_filter_8eab7c17_u(t_125, v_119);
r_127 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(t_126)) };
}
_ => {
__nm_trap();
}
}
}
r_128 = Tstrata_types_LedgerState { f_0: t_116, f_1: t_117, f_2: r_127 };
}
_ => {
__nm_trap();
}
}
}
x_129 = r_128;
t_130 = a0.f_0.clone();
t_131 = a0.f_1.clone();
t_132 = a0.f_2.clone();
t_133 = a0.f_3.clone();
t_134 = a0.f_4.clone();
t_135 = a0.f_5.clone();
t_136 = a0.f_6.clone();
t_137 = a0.f_7.clone();
t_138 = a0.f_8.clone();
t_139 = Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C1(x_129)) };
t_140 = a0.f_10.clone();
return Tstrata_types_TenantState { f_0: t_130, f_1: t_131, f_2: t_132, f_3: t_133, f_4: t_134, f_5: t_135, f_6: t_136, f_7: t_137, f_8: t_138, f_9: t_139, f_10: t_140 };
}

pub fn k_strata_kernel_ledger_apply_6e91e61b_u_l_105(mut cp_106: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_107: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_108: u8 = 0u8;
t_107 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_106);
{ let __nm_s = t_107;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_108 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_108 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_108 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_108) ^ (1u8));
}

pub fn k_strata_kernel_ledger_apply_6e91e61b_u_l_120(mut cp_121: Tstrata_types_LedgerOwner, mut cp_122: Tstrata_types_LedgerUnit, mut cp_123: Arc<str>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_124: u8 = 0u8;
t_124 = k_strata_kernel_ledger_is_account_limit_446384ee_u(a0, cp_121, cp_122, cp_123);
return ((t_124) ^ (1u8));
}

pub fn k_strata_kernel_ledger_apply_6e91e61b_u_l_18(mut cp_19: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
t_20 = a0.f_1.clone();
t_21 = cp_19.f_1.clone();
return (((t_20) == (t_21)) as u8);
}

pub fn k_strata_kernel_ledger_apply_6e91e61b_u_l_52(mut cp_53: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut t_56: u8 = 0u8;
t_54 = cp_53.f_1.clone();
t_55 = a0.f_1.clone();
t_56 = (((t_54) < (t_55)) as u8);
return ((t_56) ^ (1u8));
}

pub fn k_strata_kernel_ledger_apply_6e91e61b_u_l_62(mut cp_63: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_64: u64 = 0u64;
let mut t_65: u64 = 0u64;
let mut t_66: u8 = 0u8;
let mut t_67: u8 = 0u8;
t_64 = cp_63.f_1.clone();
t_65 = a0.f_1.clone();
t_66 = (((t_64) < (t_65)) as u8);
t_67 = ((t_66) ^ (1u8));
return ((t_67) ^ (1u8));
}

pub fn k_strata_kernel_ledger_apply_6e91e61b_u_l_82(mut cp_83: Tstrata_types_LedgerUnit, mut cp_84: Tstd_Option_fa0a2375, mut cp_85: Arc<str>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_86: u8 = 0u8;
t_86 = k_strata_kernel_ledger_same_limit_6a2fc594_u(a0, cp_83, cp_84, cp_85);
return ((t_86) ^ (1u8));
}

pub fn k_strata_kernel_ledger_apply_6e91e61b_u_l_96(mut cp_97: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_98: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_99: u8 = 0u8;
t_98 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_97);
{ let __nm_s = t_98;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_99 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_99 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_99 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_99;
}

pub fn k_strata_kernel_ledger_empty_state_890defb4(mut a0: u8) -> Tstrata_types_LedgerState {
let mut t_0: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_1: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_2: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
t_0 = k_std_map_empty_d08444d2();
t_1 = k_std_map_empty_de3b46b4();
t_2 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) };
return Tstrata_types_LedgerState { f_0: t_0, f_1: t_1, f_2: t_2 };
}

pub fn k_strata_kernel_object_meta_deleted_record_32b54736_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_types_Result_761ff79a {
let mut t_0: Arc<Vec<Tstd_Tuple2_168a05a7>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Result_05666df5 = Tstrata_types_Result_05666df5::__nm_zero();
let mut t_3: Tstrata_types_Result_761ff79a = Tstrata_types_Result_761ff79a::__nm_zero();
let mut t_4: Tstrata_types_Result_761ff79a = Tstrata_types_Result_761ff79a::__nm_zero();
let mut t_5: Tstd_Tuple2_168a05a7 = Tstd_Tuple2_168a05a7::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut v_9: Tstrata_types_Result_05666df5 = Tstrata_types_Result_05666df5::__nm_zero();
let mut v_10: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_12: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_13: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Tstrata_types_Result_05666df5 = Tstrata_types_Result_05666df5::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Big = Big::default();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_Result_05666df5 = Tstrata_types_Result_05666df5::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_29: Tstrata_types_Result_05666df5 = Tstrata_types_Result_05666df5::__nm_zero();
let mut r_30: Tstrata_types_Result_761ff79a = Tstrata_types_Result_761ff79a::__nm_zero();
let mut r_31: Tstrata_types_Result_761ff79a = Tstrata_types_Result_761ff79a::__nm_zero();
let mut v_32: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_33: Tstrata_types_Result_761ff79a = Tstrata_types_Result_761ff79a::__nm_zero();
let mut v_34: Arc<str> = Arc::<str>::from("");
let mut r_35: Tstrata_types_Result_761ff79a = Tstrata_types_Result_761ff79a::__nm_zero();
let mut v_36: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_37: Tstrata_types_Result_761ff79a = Tstrata_types_Result_761ff79a::__nm_zero();
t_0 = k_strata_kernel_object_meta_removals_063464d0(a1);
t_1 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_2 = Tstrata_types_Result_05666df5 { v: Arc::new(__nm_Tstrata_types_Result_05666df5::C0(t_1)) };
t_3 = Tstrata_types_Result_761ff79a { v: Arc::new(__nm_Tstrata_types_Result_761ff79a::C0(t_2)) };
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_0.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.object_meta.deleted_records");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_0[__nm_ix(t_6)].clone();
{ let __nm_s = t_4.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_761ff79a::C0(__f0) => {
v_9 = __f0.clone();
{ let __nm_s = v_9;
match &*__nm_s.v {
__nm_Tstrata_types_Result_05666df5::C0(__f0) => {
v_10 = __f0.clone();
t_11 = t_5.f_0.clone();
x_12 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(a0.clone(), t_11);
{ let __nm_s = x_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_13 = __f0.clone();
t_14 = __nm_bofu((((v_13.len() as u64)) as u128));
t_15 = Big::S(0i64);
t_16 = __nm_beq(t_14, t_15);
if (t_16) != 0 {
t_17 = Tstrata_types_Result_05666df5 { v: Arc::new(__nm_Tstrata_types_Result_05666df5::C0(v_10)) };
r_31 = Tstrata_types_Result_761ff79a { v: Arc::new(__nm_Tstrata_types_Result_761ff79a::C0(t_17)) };
} else {
t_18 = t_5.f_1.clone();
t_19 = ((t_18) ^ (1u8));
if (t_19) != 0 {
t_20 = t_5.f_0.clone();
t_21 = t_20.f_0.clone();
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(" has ")));
t_23 = __nm_bofu((((v_13.len() as u64)) as u128));
t_24 = __nm_bdec(t_23);
t_25 = __nm_cat(&*(t_22), &*(t_24));
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(" record(s); removing it deletes them, which the change does not say")));
t_27 = Tstrata_types_Result_05666df5 { v: Arc::new(__nm_Tstrata_types_Result_05666df5::C1(t_26)) };
r_30 = Tstrata_types_Result_761ff79a { v: Arc::new(__nm_Tstrata_types_Result_761ff79a::C0(t_27)) };
} else {
t_28 = k_std_array_concat_4edfa6b5_u(v_10, v_13);
t_29 = Tstrata_types_Result_05666df5 { v: Arc::new(__nm_Tstrata_types_Result_05666df5::C0(t_28)) };
r_30 = Tstrata_types_Result_761ff79a { v: Arc::new(__nm_Tstrata_types_Result_761ff79a::C0(t_29)) };
}
r_31 = r_30;
}
r_33 = r_31;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_32 = __f0.clone();
r_33 = Tstrata_types_Result_761ff79a { v: Arc::new(__nm_Tstrata_types_Result_761ff79a::C1(v_32)) };
}
_ => {
__nm_trap();
}
}
}
r_35 = r_33;
}
__nm_Tstrata_types_Result_05666df5::C1(__f0) => {
v_34 = __f0.clone();
r_35 = t_4;
}
_ => {
__nm_trap();
}
}
}
r_37 = r_35;
}
__nm_Tstrata_types_Result_761ff79a::C1(__f0) => {
v_36 = __f0.clone();
r_37 = t_4;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_37;
t_6 = (t_6).wrapping_add(1u64);
}
return t_4;
}

pub fn k_strata_kernel_object_meta_held_roles_6a9b8bde_u(mut a0: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Option_ac72a09a {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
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
let mut v_65: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_66: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_67: Arc<Vec<Tstd_Set_a4e5261e>> = Arc::new(Vec::new());
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_71: u64 = 0u64;
let mut t_72: u64 = 0u64;
let mut t_74: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_75: u8 = 0u8;
let mut t_76: Big = Big::default();
let mut r_77: Big = Big::default();
let mut x_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: u8 = 0u8;
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut r_87: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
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
let mut v_113: Arc<str> = Arc::<str>::from("");
let mut v_114: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_115: Arc<str> = Arc::<str>::from("");
let mut v_116: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_117: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_118: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_119: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_120: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_121: Arc<str> = Arc::<str>::from("");
let mut r_122: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.object_meta.held_roles");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
v_13 = __f3.clone();
v_14 = __f4.clone();
v_15 = __f5.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_22 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_25 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_26 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_27 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_28 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_29 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_30 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_31 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_32 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_33 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_34 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_35 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_36 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_37 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_38 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_43 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_44 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_45 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_46 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_47 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_48 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_49 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_50 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_53 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_56 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_59 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_60 = __f0.clone();
v_61 = __f1.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_62 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_65 = __f0.clone();
t_66 = a0.f_6.clone();
t_67 = k_std_map_values_87b83d1c(t_66);
t_68 = Big::S(0i64);
t_69 = t_68;
t_71 = 0u64;
t_72 = (t_67.len() as u64);
'l_L_73: loop {
__nm_tick("strata.kernel.object_meta.held_roles");
if ((((t_71) >= (t_72)) as u8)) != 0 {
break 'l_L_73;
} else {
}
t_70 = t_67[__nm_ix(t_71)].clone();
t_74 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_75 = k_std_set_has_4580e789_u(t_74, t_70, v_65.clone());
if (t_75) != 0 {
t_76 = Big::S(1i64);
r_77 = __nm_badd(t_69, t_76);
} else {
r_77 = t_69;
}
t_69 = r_77;
t_71 = (t_71).wrapping_add(1u64);
}
x_78 = t_69;
t_79 = Big::S(0i64);
t_80 = __nm_blt(t_79, x_78.clone());
if (t_80) != 0 {
t_81 = v_65.f_0.clone();
t_82 = __nm_cat(&*(Arc::<str>::from("role ")), &*(t_81));
t_83 = __nm_cat(&*(t_82), &*(Arc::<str>::from(" is held by ")));
t_84 = __nm_bdec(x_78);
t_85 = __nm_cat(&*(t_83), &*(t_84));
t_86 = __nm_cat(&*(t_85), &*(Arc::<str>::from(" principal(s); revoke it first")));
r_87 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_86)) };
} else {
r_87 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_120 = r_87;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_88 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_89 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_90 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_91 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_92 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_93 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_94 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_95 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_96 = __f0.clone();
v_97 = __f1.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_98 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_99 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_100 = __f0.clone();
v_101 = __f1.clone();
v_102 = __f2.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
v_105 = __f2.clone();
v_106 = __f3.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_107 = __f0.clone();
v_108 = __f1.clone();
v_109 = __f2.clone();
v_110 = __f3.clone();
v_111 = __f4.clone();
v_112 = __f5.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_113 = __f0.clone();
v_114 = __f1.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_115 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_116 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_117 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_118 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_119 = __f0.clone();
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_120;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_121 = __f0.clone();
r_122 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_121)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_122;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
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

pub fn k_strata_kernel_read_redact_690b229f_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_a4e5261e, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Record) -> Tstrata_types_Result_41d419d2 {
let mut t_0: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_7: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_8: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_9: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_10: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_11: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_12: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_13: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_14: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_15: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_16: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut t_19: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut t_20: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut v_24: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_25: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_28: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_29: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_30: u8 = 0u8;
let mut x_31: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_32: u8 = 0u8;
let mut t_33: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_34: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_35: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut v_36: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_37: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_38: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_39: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_40: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_41: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut r_42: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut r_43: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut r_44: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut v_45: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_46: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut x_47: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut t_48: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_49: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_51: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut t_52: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut t_53: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut v_57: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_58: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_59: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_60: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_61: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_62: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_63: u8 = 0u8;
let mut x_64: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_65: u8 = 0u8;
let mut t_66: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_67: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_68: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut v_69: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_70: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_71: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_72: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_73: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_74: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut r_75: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut r_76: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut r_77: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut v_78: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_79: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut v_80: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_81: Big = Big::default();
let mut t_82: Big = Big::default();
let mut t_83: u8 = 0u8;
let mut t_84: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_86: u64 = 0u64;
let mut t_87: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_88: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_89: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_90: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_91: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_92: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_93: u64 = 0u64;
let mut t_94: u64 = 0u64;
let mut t_96: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_97: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_98: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut v_99: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_100: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut r_101: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut r_102: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
t_0 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
t_1 = k_strata_types_Principal_eq_daf11ec5_u(a1.clone(), t_0);
if (t_1) != 0 {
r_102 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(a4)) };
} else {
t_2 = a0.f_0.clone();
t_3 = t_2.f_5.clone();
t_4 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_5 = t_3.f_1.clone();
t_6 = a4.f_1.clone();
t_7 = k_std_map_get_72d7be2b_u(t_4, t_5, t_6);
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_101 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(a4)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_8 = __f0.clone();
t_9 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a4.clone())) };
t_10 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a4.clone())) };
t_11 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a4.clone())) };
t_12 = k_std_map_empty_a5915e25();
t_13 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0)) };
x_14 = Tstrata_kernel_expr_Env { f_0: t_9, f_1: t_10, f_2: t_11, f_3: t_12, f_4: a3, f_5: a1, f_6: a2, f_7: t_13 };
t_15 = v_8.f_2.clone();
t_16 = k_std_map_values_e3472a93(t_15);
t_17 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
t_18 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_17)) };
t_19 = t_18;
t_21 = 0u64;
t_22 = (t_16.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.read.redact");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = t_16[__nm_ix(t_21)].clone();
{ let __nm_s = t_19.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ad5e655a::C0(__f0) => {
v_24 = __f0.clone();
t_25 = t_20.f_6.clone();
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_44 = t_19;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_26 = __f0.clone();
t_27 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_28 = a4.f_6.clone();
t_29 = t_20.f_0.clone();
t_30 = k_std_map_has_2134c802_u(t_27, t_28, t_29);
if (t_30) != 0 {
x_31 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_26.clone(), x_14.clone());
{ let __nm_s = x_31;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_32 = __f0.clone();
if (v_32) != 0 {
r_35 = t_19;
} else {
t_33 = t_20.f_0.clone();
t_34 = { let mut __t = v_24; let __v = t_33; __nm_push("strata.kernel.read.redact", &mut __t, __v); __t };
r_35 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_34)) };
}
r_42 = r_35;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_36 = __f0.clone();
t_37 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_26, x_14.clone());
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_38 = t_20.f_0.clone();
t_39 = { let mut __t = v_24; let __v = t_38; __nm_push("strata.kernel.read.redact", &mut __t, __v); __t };
r_41 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_39)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_40 = __f0.clone();
r_41 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C1(v_40)) };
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
r_43 = r_42;
} else {
r_43 = t_19;
}
r_44 = r_43;
}
_ => {
__nm_trap();
}
}
}
r_46 = r_44;
}
__nm_Tstrata_types_Result_ad5e655a::C1(__f0) => {
v_45 = __f0.clone();
r_46 = t_19;
}
_ => {
__nm_trap();
}
}
}
t_19 = r_46;
t_21 = (t_21).wrapping_add(1u64);
}
x_47 = t_19;
t_48 = v_8.f_2.clone();
t_49 = k_std_map_values_e3472a93(t_48);
t_50 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
t_51 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_50)) };
t_52 = t_51;
t_54 = 0u64;
t_55 = (t_49.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.read.redact");
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = t_49[__nm_ix(t_54)].clone();
{ let __nm_s = t_52.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ad5e655a::C0(__f0) => {
v_57 = __f0.clone();
t_58 = t_53.f_6.clone();
{ let __nm_s = t_58;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_77 = t_52;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_59 = __f0.clone();
t_60 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_61 = a4.f_6.clone();
t_62 = t_53.f_0.clone();
t_63 = k_std_map_has_2134c802_u(t_60, t_61, t_62);
if (t_63) != 0 {
x_64 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_59.clone(), x_14.clone());
{ let __nm_s = x_64;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_65 = __f0.clone();
if (v_65) != 0 {
r_68 = t_52;
} else {
t_66 = t_53.f_0.clone();
t_67 = { let mut __t = v_57; let __v = t_66; __nm_push("strata.kernel.read.redact", &mut __t, __v); __t };
r_68 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_67)) };
}
r_75 = r_68;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_69 = __f0.clone();
t_70 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_59, x_14.clone());
{ let __nm_s = t_70;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_71 = t_53.f_0.clone();
t_72 = { let mut __t = v_57; let __v = t_71; __nm_push("strata.kernel.read.redact", &mut __t, __v); __t };
r_74 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_72)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_73 = __f0.clone();
r_74 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C1(v_73)) };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_74;
}
_ => {
__nm_trap();
}
}
}
r_76 = r_75;
} else {
r_76 = t_52;
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
r_79 = r_77;
}
__nm_Tstrata_types_Result_ad5e655a::C1(__f0) => {
v_78 = __f0.clone();
r_79 = t_52;
}
_ => {
__nm_trap();
}
}
}
t_52 = r_79;
t_54 = (t_54).wrapping_add(1u64);
}
{ let __nm_s = t_52;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ad5e655a::C0(__f0) => {
v_80 = __f0.clone();
t_81 = __nm_bofu((((v_80.len() as u64)) as u128));
t_82 = Big::S(0i64);
t_83 = __nm_beq(t_81, t_82);
if (t_83) != 0 {
r_98 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(a4)) };
} else {
t_84 = a4.f_0.clone();
t_85 = a4.f_1.clone();
t_86 = a4.f_2.clone();
t_87 = a4.f_3.clone();
t_88 = a4.f_4.clone();
t_89 = a4.f_5.clone();
t_90 = a4.f_6.clone();
t_91 = t_90;
t_93 = 0u64;
t_94 = (v_80.len() as u64);
'l_L_95: loop {
__nm_tick("strata.kernel.read.redact");
if ((((t_93) >= (t_94)) as u8)) != 0 {
break 'l_L_95;
} else {
}
t_92 = v_80[__nm_ix(t_93)].clone();
t_96 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_91 = k_std_map_remove_2e3a8cee_u(t_96, t_91, t_92);
t_93 = (t_93).wrapping_add(1u64);
}
t_97 = Tstrata_types_Record { f_0: t_84, f_1: t_85, f_2: t_86, f_3: t_87, f_4: t_88, f_5: t_89, f_6: t_91 };
r_98 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(t_97)) };
}
r_100 = r_98;
}
__nm_Tstrata_types_Result_ad5e655a::C1(__f0) => {
v_99 = __f0.clone();
r_100 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C1(v_99)) };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_100;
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

pub fn k_strata_kernel_schema_TenantSchema_invita_241ceb39_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_InvitationId, mut a2: Tstrata_types_InvitationDef) -> Tstrata_types_TenantSchema {
let mut t_0: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut v_1: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>);
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_5: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_6: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_7: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_8: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>);
let mut t_10: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut t_11: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_12: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_13: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_14: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_15: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_16: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_17: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_18: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_19: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_20: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_21: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_22: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_23: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_24: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_25: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_26: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_27: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_28: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_29: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_30: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut r_31: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_32: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
t_0 = a0.f_5.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_e14a480e::C0 => {
r_32 = a0;
}
__nm_Tstd_Option_e14a480e::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { k_strata_types_InvitationId_cmp_faf3d958(_a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>) };
t_3 = k_std_map_has_bcf68d4e_u(t_2, v_1.clone(), a1.clone());
if (t_3) != 0 {
t_4 = a0.f_0.clone();
t_5 = a0.f_1.clone();
t_6 = a0.f_2.clone();
t_7 = a0.f_3.clone();
t_8 = a0.f_4.clone();
t_9 = { (Arc::new(move |_a0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { k_strata_types_InvitationId_cmp_faf3d958(_a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>) };
t_10 = k_std_map_insert_b635af97_u(t_9, v_1, a1, a2);
t_11 = Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C1(t_10)) };
t_12 = a0.f_6.clone();
t_13 = a0.f_7.clone();
t_14 = a0.f_8.clone();
t_15 = a0.f_9.clone();
t_16 = a0.f_10.clone();
t_17 = a0.f_11.clone();
t_18 = a0.f_12.clone();
t_19 = a0.f_13.clone();
t_20 = a0.f_14.clone();
t_21 = a0.f_15.clone();
t_22 = a0.f_16.clone();
t_23 = a0.f_17.clone();
t_24 = a0.f_18.clone();
t_25 = a0.f_19.clone();
t_26 = a0.f_20.clone();
t_27 = a0.f_21.clone();
t_28 = a0.f_22.clone();
t_29 = a0.f_23.clone();
t_30 = a0.f_24.clone();
r_31 = Tstrata_types_TenantSchema { f_0: t_4, f_1: t_5, f_2: t_6, f_3: t_7, f_4: t_8, f_5: t_11, f_6: t_12, f_7: t_13, f_8: t_14, f_9: t_15, f_10: t_16, f_11: t_17, f_12: t_18, f_13: t_19, f_14: t_20, f_15: t_21, f_16: t_22, f_17: t_23, f_18: t_24, f_19: t_25, f_20: t_26, f_21: t_27, f_22: t_28, f_23: t_29, f_24: t_30 };
} else {
r_31 = a0;
}
r_32 = r_31;
}
_ => {
__nm_trap();
}
}
}
return r_32;
}

pub fn k_strata_kernel_schema_TenantSchema_invita_4d0bd579_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_InvitationId) -> Tstd_Option_03224bf2 {
let mut t_0: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut v_1: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>);
let mut r_3: Tstd_Option_03224bf2 = Tstd_Option_03224bf2::__nm_zero();
t_0 = a0.f_5.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_e14a480e::C0 => {
r_3 = Tstd_Option_03224bf2 { v: Arc::new(__nm_Tstd_Option_03224bf2::C0) };
}
__nm_Tstd_Option_e14a480e::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { k_strata_types_InvitationId_cmp_faf3d958(_a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>) };
r_3 = k_std_map_get_db957964_u(t_2, v_1, a1);
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_schema_TenantSchema_invita_d937a4e4_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_InvitationId) -> Tstd_Option_03224bf2 {
let mut t_0: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut v_1: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>);
let mut r_3: Tstd_Option_03224bf2 = Tstd_Option_03224bf2::__nm_zero();
t_0 = a0.f_5.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_e14a480e::C0 => {
r_3 = Tstd_Option_03224bf2 { v: Arc::new(__nm_Tstd_Option_03224bf2::C0) };
}
__nm_Tstd_Option_e14a480e::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { k_strata_types_InvitationId_cmp_faf3d958(_a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>) };
r_3 = k_std_map_get_db957964_u(t_2, v_1, a1);
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_schema_TenantSchema_put_in_01eba2b9_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_InvitationDef) -> Tstrata_types_TenantSchema {
let mut t_0: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut v_1: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut r_2: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut x_3: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut x_6: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut t_7: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_8: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_9: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_10: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_11: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_12: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_13: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_14: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_15: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_16: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_17: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_18: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_19: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_20: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_21: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_22: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_23: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_24: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_25: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_26: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_27: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_28: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_29: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_30: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_31: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
t_0 = a0.f_5.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_e14a480e::C0 => {
r_2 = k_std_map_empty_27ab29ea();
}
__nm_Tstd_Option_e14a480e::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = { (Arc::new(move |_a0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { k_strata_types_InvitationId_cmp_faf3d958(_a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>) };
t_5 = a1.f_0.clone();
x_6 = k_std_map_insert_b635af97_u(t_4, x_3, t_5, a1);
t_7 = a0.f_0.clone();
t_8 = a0.f_1.clone();
t_9 = a0.f_2.clone();
t_10 = a0.f_3.clone();
t_11 = a0.f_4.clone();
t_12 = Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C1(x_6)) };
t_13 = a0.f_6.clone();
t_14 = a0.f_7.clone();
t_15 = a0.f_8.clone();
t_16 = a0.f_9.clone();
t_17 = a0.f_10.clone();
t_18 = a0.f_11.clone();
t_19 = a0.f_12.clone();
t_20 = a0.f_13.clone();
t_21 = a0.f_14.clone();
t_22 = a0.f_15.clone();
t_23 = a0.f_16.clone();
t_24 = a0.f_17.clone();
t_25 = a0.f_18.clone();
t_26 = a0.f_19.clone();
t_27 = a0.f_20.clone();
t_28 = a0.f_21.clone();
t_29 = a0.f_22.clone();
t_30 = a0.f_23.clone();
t_31 = a0.f_24.clone();
return Tstrata_types_TenantSchema { f_0: t_7, f_1: t_8, f_2: t_9, f_3: t_10, f_4: t_11, f_5: t_12, f_6: t_13, f_7: t_14, f_8: t_15, f_9: t_16, f_10: t_17, f_11: t_18, f_12: t_19, f_13: t_20, f_14: t_21, f_15: t_22, f_16: t_23, f_17: t_24, f_18: t_25, f_19: t_26, f_20: t_27, f_21: t_28, f_22: t_29, f_23: t_30, f_24: t_31 };
}

pub fn k_strata_kernel_schema_TenantSchema_put_te_b4ec7810_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TeamDef) -> Tstrata_types_TenantSchema {
let mut t_0: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut v_1: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut r_2: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut x_3: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut x_6: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut t_7: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_8: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_9: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_10: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_11: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_12: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_13: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_14: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_15: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_16: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_17: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_18: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_19: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_20: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_21: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_22: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_23: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_24: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_25: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_26: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_27: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_28: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_29: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_30: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_31: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
t_0 = a0.f_4.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_c530722e::C0 => {
r_2 = k_std_map_empty_6e622362();
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { k_strata_types_TeamId_cmp_a2d988ce(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>) };
t_5 = a1.f_0.clone();
x_6 = k_std_map_insert_c089af85_u(t_4, x_3, t_5, a1);
t_7 = a0.f_0.clone();
t_8 = a0.f_1.clone();
t_9 = a0.f_2.clone();
t_10 = a0.f_3.clone();
t_11 = Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C1(x_6)) };
t_12 = a0.f_5.clone();
t_13 = a0.f_6.clone();
t_14 = a0.f_7.clone();
t_15 = a0.f_8.clone();
t_16 = a0.f_9.clone();
t_17 = a0.f_10.clone();
t_18 = a0.f_11.clone();
t_19 = a0.f_12.clone();
t_20 = a0.f_13.clone();
t_21 = a0.f_14.clone();
t_22 = a0.f_15.clone();
t_23 = a0.f_16.clone();
t_24 = a0.f_17.clone();
t_25 = a0.f_18.clone();
t_26 = a0.f_19.clone();
t_27 = a0.f_20.clone();
t_28 = a0.f_21.clone();
t_29 = a0.f_22.clone();
t_30 = a0.f_23.clone();
t_31 = a0.f_24.clone();
return Tstrata_types_TenantSchema { f_0: t_7, f_1: t_8, f_2: t_9, f_3: t_10, f_4: t_11, f_5: t_12, f_6: t_13, f_7: t_14, f_8: t_15, f_9: t_16, f_10: t_17, f_11: t_18, f_12: t_19, f_13: t_20, f_14: t_21, f_15: t_22, f_16: t_23, f_17: t_24, f_18: t_25, f_19: t_26, f_20: t_27, f_21: t_28, f_22: t_29, f_23: t_30, f_24: t_31 };
}

pub fn k_strata_kernel_schema_TenantSchema_team_03cda6cd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TeamId) -> Tstd_Option_f234e490 {
let mut t_0: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut v_1: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>);
let mut r_3: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
t_0 = a0.f_4.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_c530722e::C0 => {
r_3 = Tstd_Option_f234e490 { v: Arc::new(__nm_Tstd_Option_f234e490::C0) };
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { k_strata_types_TeamId_cmp_a2d988ce(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>) };
r_3 = k_std_map_get_16f7a146_u(t_2, v_1, a1);
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_schema_normalise_address_cdfb9eaa(mut a0: Arc<str>) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = k_std_str_trim_f3b21b62(a0);
return k_std_str_lower_ascii_e68674d5(t_0);
}

pub fn k_strata_kernel_scoped_without_4e02bb34_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_RoleId) -> Tstd_Tuple2_ed9b306f {
let mut t_0: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_1: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut v_2: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_11: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut x_12: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut r_16: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut r_21: Tstd_Tuple2_ed9b306f = Tstd_Tuple2_ed9b306f::__nm_zero();
t_0 = a0.f_21.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
t_1 = Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) };
r_21 = Tstd_Tuple2_ed9b306f { f_0: t_1, f_1: 0u8 };
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_2 = __f0.clone();
t_11 = { let __c0 = a1; let __c1 = a2; (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_scoped_without_4e02bb34_u_l_3(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
x_12 = k_std_array_filter_718768e5_u(t_11, v_2.clone());
t_13 = __nm_bofu((((x_12.len() as u64)) as u128));
t_14 = Big::S(0i64);
t_15 = __nm_beq(t_13, t_14);
if (t_15) != 0 {
r_16 = Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) };
} else {
r_16 = Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C1(x_12.clone())) };
}
t_17 = __nm_bofu((((x_12.len() as u64)) as u128));
t_18 = __nm_bofu((((v_2.len() as u64)) as u128));
t_19 = __nm_beq(t_17, t_18);
t_20 = ((t_19) ^ (1u8));
r_21 = Tstd_Tuple2_ed9b306f { f_0: r_16, f_1: t_20 };
}
_ => {
__nm_trap();
}
}
}
return r_21;
}

pub fn k_strata_kernel_scoped_without_4e02bb34_u_l_3(mut cp_5: Tstrata_types_PrincipalId, mut cp_8: Tstrata_types_RoleId, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
t_4 = a0.f_0.clone();
t_6 = k_strata_types_PrincipalId_eq_f32e258b_u(t_4, cp_5);
t_7 = a0.f_1.clone();
t_9 = k_strata_types_RoleId_eq_72a603d0_u(t_7, cp_8);
t_10 = ((t_6) & (t_9));
return ((t_10) ^ (1u8));
}

pub fn k_strata_kernel_scoped_without_one_97ca4600_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_RoleId, mut a3: Tstrata_types_ObjectTypeId) -> Tstd_Option_7beab53f {
let mut t_0: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_14: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut x_15: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_20: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_21: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_22: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_23: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_24: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_25: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_26: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_27: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_28: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_29: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_30: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_31: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_32: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_33: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_34: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_35: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_36: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_37: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_38: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_39: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: u8 = 0u8;
let mut r_43: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_44: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_45: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_46: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_47: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_48: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut r_49: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
t_0 = a0.f_21.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_49 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C0) };
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_1 = __f0.clone();
t_14 = { let __c0 = a1; let __c1 = a2; let __c2 = a3; (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_scoped_without_one_97ca4600_u_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
x_15 = k_std_array_filter_718768e5_u(t_14, v_1.clone());
t_16 = __nm_bofu((((x_15.len() as u64)) as u128));
t_17 = __nm_bofu((((v_1.len() as u64)) as u128));
t_18 = __nm_beq(t_16, t_17);
if (t_18) != 0 {
r_48 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C0) };
} else {
t_19 = a0.f_0.clone();
t_20 = a0.f_1.clone();
t_21 = a0.f_2.clone();
t_22 = a0.f_3.clone();
t_23 = a0.f_4.clone();
t_24 = a0.f_5.clone();
t_25 = a0.f_6.clone();
t_26 = a0.f_7.clone();
t_27 = a0.f_8.clone();
t_28 = a0.f_9.clone();
t_29 = a0.f_10.clone();
t_30 = a0.f_11.clone();
t_31 = a0.f_12.clone();
t_32 = a0.f_13.clone();
t_33 = a0.f_14.clone();
t_34 = a0.f_15.clone();
t_35 = a0.f_16.clone();
t_36 = a0.f_17.clone();
t_37 = a0.f_18.clone();
t_38 = a0.f_19.clone();
t_39 = a0.f_20.clone();
t_40 = __nm_bofu((((x_15.len() as u64)) as u128));
t_41 = Big::S(0i64);
t_42 = __nm_beq(t_40, t_41);
if (t_42) != 0 {
r_43 = Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) };
} else {
r_43 = Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C1(x_15)) };
}
t_44 = a0.f_22.clone();
t_45 = a0.f_23.clone();
t_46 = a0.f_24.clone();
t_47 = Tstrata_types_TenantSchema { f_0: t_19, f_1: t_20, f_2: t_21, f_3: t_22, f_4: t_23, f_5: t_24, f_6: t_25, f_7: t_26, f_8: t_27, f_9: t_28, f_10: t_29, f_11: t_30, f_12: t_31, f_13: t_32, f_14: t_33, f_15: t_34, f_16: t_35, f_17: t_36, f_18: t_37, f_19: t_38, f_20: t_39, f_21: r_43, f_22: t_44, f_23: t_45, f_24: t_46 };
r_48 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(t_47)) };
}
r_49 = r_48;
}
_ => {
__nm_trap();
}
}
}
return r_49;
}

pub fn k_strata_kernel_scoped_without_one_97ca4600_u_l_2(mut cp_4: Tstrata_types_PrincipalId, mut cp_7: Tstrata_types_RoleId, mut cp_10: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
t_3 = a0.f_0.clone();
t_5 = k_strata_types_PrincipalId_eq_f32e258b_u(t_3, cp_4);
t_6 = a0.f_1.clone();
t_8 = k_strata_types_RoleId_eq_72a603d0_u(t_6, cp_7);
t_9 = a0.f_2.clone();
t_11 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_9, cp_10);
t_12 = ((t_8) & (t_11));
t_13 = ((t_5) & (t_12));
return ((t_13) ^ (1u8));
}

pub fn k_strata_kernel_settings_apply_op_718af6f7_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_DeltaOp) -> Tstrata_types_TenantState {
let mut t_0: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_1: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut r_2: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut x_3: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_4: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_5: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut r_6: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut x_7: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_11: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_12: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_15: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut t_16: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_17: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_18: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut x_21: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut x_22: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut r_31: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_32: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_33: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut x_37: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut x_38: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: u8 = 0u8;
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: u8 = 0u8;
let mut t_45: u8 = 0u8;
let mut t_46: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut r_47: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_48: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_49: u64 = 0u64;
let mut x_50: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut x_52: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: u8 = 0u8;
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: u8 = 0u8;
let mut t_59: u8 = 0u8;
let mut t_60: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut r_61: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_62: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_63: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_64: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
t_0 = a0.f_8.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_2 = k_std_map_empty_e87ef72b();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1.f_0.clone();
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = a0.f_8.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_6 = k_std_map_empty_42b325fd();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_5 = __f0.clone();
r_6 = v_5.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_8 = __f0.clone();
r_64 = a0;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_9 = __f0.clone();
r_64 = a0;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_64 = a0;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_12 = __f0.clone();
r_64 = a0;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_64 = a0;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_15 = __f0.clone();
t_16 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_17 = v_15.f_0.clone();
t_18 = v_15.f_1.clone();
t_19 = v_15.f_2.clone();
t_20 = k_strata_kernel_settings_override_key_33b5d0f9_u(t_17, t_18, t_19);
x_21 = k_std_map_insert_6f4e044f_u(t_16, x_3, t_20, v_15);
x_22 = x_7;
t_23 = k_std_map_size_7f8d5389(x_21.clone());
t_24 = Big::S(0i64);
t_25 = __nm_beq(t_23, t_24);
t_26 = k_std_map_size_cfc933bd(x_22.clone());
t_27 = Big::S(0i64);
t_28 = __nm_beq(t_26, t_27);
t_29 = ((t_25) & (t_28));
if (t_29) != 0 {
r_31 = Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) };
} else {
t_30 = Tstrata_types_SettingValues { f_0: x_21, f_1: x_22 };
r_31 = Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C1(t_30)) };
}
r_64 = Tstrata_types_TenantState { f_8: r_31, ..a0 };
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
t_35 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_36 = k_strata_kernel_settings_override_key_33b5d0f9_u(v_32, v_33, v_34);
x_37 = k_std_map_remove_6ba76847_u(t_35, x_3, t_36);
x_38 = x_7;
t_39 = k_std_map_size_7f8d5389(x_37.clone());
t_40 = Big::S(0i64);
t_41 = __nm_beq(t_39, t_40);
t_42 = k_std_map_size_cfc933bd(x_38.clone());
t_43 = Big::S(0i64);
t_44 = __nm_beq(t_42, t_43);
t_45 = ((t_41) & (t_44));
if (t_45) != 0 {
r_47 = Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) };
} else {
t_46 = Tstrata_types_SettingValues { f_0: x_37, f_1: x_38 };
r_47 = Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C1(t_46)) };
}
r_64 = Tstrata_types_TenantState { f_8: r_47, ..a0 };
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
x_50 = x_3;
t_51 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
x_52 = k_std_map_insert_29616172_u(t_51, x_7, v_48, v_49);
t_53 = k_std_map_size_7f8d5389(x_50.clone());
t_54 = Big::S(0i64);
t_55 = __nm_beq(t_53, t_54);
t_56 = k_std_map_size_cfc933bd(x_52.clone());
t_57 = Big::S(0i64);
t_58 = __nm_beq(t_56, t_57);
t_59 = ((t_55) & (t_58));
if (t_59) != 0 {
r_61 = Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) };
} else {
t_60 = Tstrata_types_SettingValues { f_0: x_50, f_1: x_52 };
r_61 = Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C1(t_60)) };
}
r_64 = Tstrata_types_TenantState { f_8: r_61, ..a0 };
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_62 = __f0.clone();
r_64 = a0;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_63 = __f0.clone();
r_64 = a0;
}
_ => {
__nm_trap();
}
}
}
return r_64;
}

pub fn k_strata_kernel_settings_override_key_33b5d0f9_u(mut a0: Tstrata_types_SettingId, mut a1: Tstrata_types_SettingLevel, mut a2: Arc<str>) -> Arc<str> {
let mut x_0: Arc<str> = Arc::<str>::from("");
let mut r_1: Arc<str> = Arc::<str>::from("");
let mut x_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
x_0 = a0.f_0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_1 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_1 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_1 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_1 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = __nm_cat(&*(Arc::<str>::from("/")), &*(a2));
t_4 = __nm_cat(&*(x_2), &*(t_3));
t_5 = __nm_cat(&*(Arc::<str>::from("/")), &*(t_4));
return __nm_cat(&*(x_0), &*(t_5));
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

pub fn k_strata_kernel_summary_Acc_add_8375f4ba_u(mut a0: Tstrata_kernel_summary_Acc, mut a1: Tstrata_kernel_summary_Acc) -> Tstrata_kernel_summary_Acc {
let mut t_0: i128 = 0i128;
let mut t_1: i128 = 0i128;
let mut t_2: i128 = 0i128;
let mut t_3: i128 = 0i128;
let mut t_4: i128 = 0i128;
let mut t_5: i128 = 0i128;
let mut t_6: i128 = 0i128;
let mut t_7: i128 = 0i128;
let mut t_8: i128 = 0i128;
let mut t_9: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_10: Arc<Vec<Tstd_Tuple2_ce8b803a>> = Arc::new(Vec::new());
let mut t_11: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_12: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_13: Tstd_Tuple2_ce8b803a = Tstd_Tuple2_ce8b803a::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_17: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_18: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_19: Tstd_Option_187c1f22 = Tstd_Option_187c1f22::__nm_zero();
let mut t_20: Big = Big::default();
let mut v_21: i128 = 0i128;
let mut r_22: i128 = 0i128;
let mut x_23: i128 = 0i128;
let mut t_24: i128 = 0i128;
let mut t_25: i128 = 0i128;
let mut x_26: i128 = 0i128;
let mut t_27: Big = Big::default();
let mut t_28: i128 = 0i128;
let mut t_29: u8 = 0u8;
let mut t_30: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_31: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_32: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_33: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_34: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
t_2 = (t_0).wrapping_add(t_1);
if ((((((((t_0) ^ (t_2))) & (((t_1) ^ (t_2))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.Acc.add", &*(Arc::<str>::from("i128 overflow")));
} else {
}
t_3 = a0.f_1.clone();
t_4 = a1.f_1.clone();
t_5 = (t_3).wrapping_add(t_4);
if ((((((((t_3) ^ (t_5))) & (((t_4) ^ (t_5))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.Acc.add", &*(Arc::<str>::from("i128 overflow")));
} else {
}
t_6 = a0.f_2.clone();
t_7 = a1.f_2.clone();
t_8 = (t_6).wrapping_add(t_7);
if ((((((((t_6) ^ (t_8))) & (((t_7) ^ (t_8))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.Acc.add", &*(Arc::<str>::from("i128 overflow")));
} else {
}
t_9 = a1.f_3.clone();
t_10 = k_std_map_entries_3ef09933(t_9);
t_11 = a0.f_3.clone();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.summary.Acc.add");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
t_17 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_18 = t_13.f_0.clone();
t_19 = k_std_map_get_ad644dec_u(t_17, t_12.clone(), t_18);
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_187c1f22::C0 => {
t_20 = Big::S(0i64);
if (((__nm_blt(t_20.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_20.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.add", &*(Arc::<str>::from("i128 out of range")));
} else {
}
r_22 = ((__nm_btos(t_20)) as i128);
}
__nm_Tstd_Option_187c1f22::C1(__f0) => {
v_21 = __f0.clone();
r_22 = v_21;
}
_ => {
__nm_trap();
}
}
}
x_23 = r_22;
t_24 = t_13.f_1.clone();
t_25 = (x_23).wrapping_add(t_24);
if ((((((((x_23) ^ (t_25))) & (((t_24) ^ (t_25))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.Acc.add", &*(Arc::<str>::from("i128 overflow")));
} else {
}
x_26 = t_25;
t_27 = Big::S(0i64);
if (((__nm_blt(t_27.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_27.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.add", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_28 = ((__nm_btos(t_27)) as i128);
t_29 = (((x_26) == (t_28)) as u8);
if (t_29) != 0 {
t_30 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_31 = t_13.f_0.clone();
r_34 = k_std_map_remove_a2a9cecd_u(t_30, t_12, t_31);
} else {
t_32 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_33 = t_13.f_0.clone();
r_34 = k_std_map_insert_a1f5ebd0_u(t_32, t_12, t_33, x_26);
}
t_12 = r_34;
t_14 = (t_14).wrapping_add(1u64);
}
return Tstrata_kernel_summary_Acc { f_0: t_2, f_1: t_5, f_2: t_8, f_3: t_12 };
}

pub fn k_strata_kernel_summary_Acc_group_c45bc7f4_u(mut a0: Tstrata_kernel_summary_Acc, mut a1: Arc<Vec<Tstrata_types_Value>>) -> Tstrata_types_SummaryGroup {
let mut t_0: i128 = 0i128;
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut r_10: i64 = 0i64;
let mut r_11: i64 = 0i64;
let mut t_12: i128 = 0i128;
let mut x_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut r_22: i64 = 0i64;
let mut r_23: i64 = 0i64;
let mut t_24: i128 = 0i128;
let mut t_25: Big = Big::default();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_28: Arc<Vec<Tstd_Tuple2_ce8b803a>> = Arc::new(Vec::new());
let mut t_43: Arc<dyn Fn(Tstd_Tuple2_ce8b803a) -> Tstrata_types_SummaryCount> = (Arc::new(|_p0: Tstd_Tuple2_ce8b803a| -> Tstrata_types_SummaryCount { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ce8b803a) -> Tstrata_types_SummaryCount>);
let mut t_44: Arc<Vec<Tstrata_types_SummaryCount>> = Arc::new(Vec::new());
let mut t_45: u64 = 0u64;
let mut t_46: u64 = 0u64;
t_0 = a0.f_0.clone();
x_1 = __nm_bofs(((t_0) as i128));
t_2 = __nm_blit("9223372036854775808");
t_3 = __nm_bneg(t_2);
t_4 = __nm_blt(x_1.clone(), t_3);
if (t_4) != 0 {
t_5 = __nm_blit("9223372036854775808");
t_6 = __nm_bneg(t_5);
if (((__nm_blt(t_6.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_6.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.group", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_11 = ((__nm_btos(t_6)) as i64);
} else {
t_7 = Big::S(9223372036854775807i64);
t_8 = __nm_blt(t_7, x_1.clone());
if (t_8) != 0 {
t_9 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_9.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_9.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.group", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_10 = ((__nm_btos(t_9)) as i64);
} else {
if (((__nm_blt(x_1.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_1.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.group", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_10 = ((__nm_btos(x_1)) as i64);
}
r_11 = r_10;
}
t_12 = a0.f_1.clone();
x_13 = __nm_bofs(((t_12) as i128));
t_14 = __nm_blit("9223372036854775808");
t_15 = __nm_bneg(t_14);
t_16 = __nm_blt(x_13.clone(), t_15);
if (t_16) != 0 {
t_17 = __nm_blit("9223372036854775808");
t_18 = __nm_bneg(t_17);
if (((__nm_blt(t_18.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_18.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.group", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_23 = ((__nm_btos(t_18)) as i64);
} else {
t_19 = Big::S(9223372036854775807i64);
t_20 = __nm_blt(t_19, x_13.clone());
if (t_20) != 0 {
t_21 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_21.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_21.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.group", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_22 = ((__nm_btos(t_21)) as i64);
} else {
if (((__nm_blt(x_13.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_13.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.group", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_22 = ((__nm_btos(x_13)) as i64);
}
r_23 = r_22;
}
t_24 = a0.f_2.clone();
t_25 = __nm_bofs(((t_24) as i128));
t_26 = __nm_bdec(t_25);
t_27 = a0.f_3.clone();
t_28 = k_std_map_entries_3ef09933(t_27);
t_43 = { (Arc::new(move |_a0: Tstd_Tuple2_ce8b803a| -> Tstrata_types_SummaryCount { k_strata_kernel_summary_Acc_group_c45bc7f4_u_l_29(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_ce8b803a) -> Tstrata_types_SummaryCount>) };
t_44 = Arc::new(Vec::<Tstrata_types_SummaryCount>::new());
t_45 = 0u64;
t_46 = (t_28.len() as u64);
'l_L_47: loop {
__nm_tick("strata.kernel.summary.Acc.group");
if ((((t_45) >= (t_46)) as u8)) != 0 {
break 'l_L_47;
} else {
}
{ let __v = (&*(t_43.clone()))(t_28[__nm_ix(t_45)].clone()); __nm_push("strata.kernel.summary.Acc.group", &mut t_44, __v); }
t_45 = (t_45).wrapping_add(1u64);
}
return Tstrata_types_SummaryGroup { f_0: a1, f_1: r_11, f_2: r_23, f_3: t_26, f_4: t_44 };
}

pub fn k_strata_kernel_summary_Acc_group_c45bc7f4_u_l_29(mut a0: Tstd_Tuple2_ce8b803a) -> Tstrata_types_SummaryCount {
let mut t_30: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_31: i128 = 0i128;
let mut x_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: u8 = 0u8;
let mut t_40: Big = Big::default();
let mut r_41: i64 = 0i64;
let mut r_42: i64 = 0i64;
t_30 = a0.f_0.clone();
t_31 = a0.f_1.clone();
x_32 = __nm_bofs(((t_31) as i128));
t_33 = __nm_blit("9223372036854775808");
t_34 = __nm_bneg(t_33);
t_35 = __nm_blt(x_32.clone(), t_34);
if (t_35) != 0 {
t_36 = __nm_blit("9223372036854775808");
t_37 = __nm_bneg(t_36);
if (((__nm_blt(t_37.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_37.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.group", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_42 = ((__nm_btos(t_37)) as i64);
} else {
t_38 = Big::S(9223372036854775807i64);
t_39 = __nm_blt(t_38, x_32.clone());
if (t_39) != 0 {
t_40 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_40.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_40.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.group", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_41 = ((__nm_btos(t_40)) as i64);
} else {
if (((__nm_blt(x_32.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_32.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.group", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_41 = ((__nm_btos(x_32)) as i64);
}
r_42 = r_41;
}
return Tstrata_types_SummaryCount { f_0: t_30, f_1: r_42 };
}

pub fn k_strata_kernel_summary_Acc_is_zero_08d3e92c(mut a0: Tstrata_kernel_summary_Acc) -> u8 {
let mut t_0: i128 = 0i128;
let mut t_1: Big = Big::default();
let mut t_2: i128 = 0i128;
let mut t_3: u8 = 0u8;
let mut t_4: i128 = 0i128;
let mut t_5: Big = Big::default();
let mut t_6: i128 = 0i128;
let mut t_7: u8 = 0u8;
let mut t_8: i128 = 0i128;
let mut t_9: Big = Big::default();
let mut t_10: i128 = 0i128;
let mut t_11: u8 = 0u8;
let mut t_12: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
t_0 = a0.f_0.clone();
t_1 = Big::S(0i64);
if (((__nm_blt(t_1.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_1.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.is_zero", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_2 = ((__nm_btos(t_1)) as i128);
t_3 = (((t_0) == (t_2)) as u8);
t_4 = a0.f_1.clone();
t_5 = Big::S(0i64);
if (((__nm_blt(t_5.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_5.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.is_zero", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_6 = ((__nm_btos(t_5)) as i128);
t_7 = (((t_4) == (t_6)) as u8);
t_8 = a0.f_2.clone();
t_9 = Big::S(0i64);
if (((__nm_blt(t_9.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_9.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.is_zero", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_10 = ((__nm_btos(t_9)) as i128);
t_11 = (((t_8) == (t_10)) as u8);
t_12 = a0.f_3.clone();
t_13 = k_std_map_size_0c77bbd6(t_12);
t_14 = Big::S(0i64);
t_15 = __nm_beq(t_13, t_14);
t_16 = ((t_11) & (t_15));
t_17 = ((t_7) & (t_16));
return ((t_3) & (t_17));
}

pub fn k_strata_kernel_summary_apply_7b783b12_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SummaryDelta, mut a2: Tstrata_types_SchemaVersion) -> Tstrata_types_TenantState {
let mut t_0: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_1: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut r_2: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut x_3: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_4: Tstrata_types_SummaryChange = Tstrata_types_SummaryChange::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_SummaryGroup>> = Arc::new(Vec::new());
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstd_Option_987ee14d = Tstd_Option_987ee14d::__nm_zero();
let mut t_9: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_14: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_15: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_16: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_17: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_18: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_19: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_20: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_21: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut x_27: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut t_31: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut t_36: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_37: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_38: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_39: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_40: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_41: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_42: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_45: u64 = 0u64;
let mut t_46: u64 = 0u64;
let mut t_47: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_48: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_49: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_50: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_51: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_52: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut r_53: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_54: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut x_57: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: u8 = 0u8;
let mut t_61: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_64: u64 = 0u64;
let mut t_65: u64 = 0u64;
let mut t_66: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_67: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_68: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_69: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_70: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_71: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_72: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
let mut t_77: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_78: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_79: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_80: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_81: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_82: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut r_83: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_84: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_85: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_86: u8 = 0u8;
let mut t_87: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
let mut t_90: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut x_91: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_92: Big = Big::default();
let mut t_93: Big = Big::default();
let mut t_94: u8 = 0u8;
let mut t_95: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_98: u64 = 0u64;
let mut t_99: u64 = 0u64;
let mut t_100: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_101: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_102: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_103: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_104: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_105: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_106: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_109: u64 = 0u64;
let mut t_110: u64 = 0u64;
let mut t_111: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_112: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_113: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_114: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_115: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_116: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut r_117: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_118: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut x_120: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_121: Big = Big::default();
let mut t_122: Big = Big::default();
let mut t_123: u8 = 0u8;
let mut t_124: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_127: u64 = 0u64;
let mut t_128: u64 = 0u64;
let mut t_129: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_130: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_131: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_132: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_133: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_134: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_135: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_138: u64 = 0u64;
let mut t_139: u64 = 0u64;
let mut t_140: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_141: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_142: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_143: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_144: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_145: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut r_146: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_147: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_148: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_151: u8 = 0u8;
let mut t_152: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_153: u8 = 0u8;
let mut t_154: u8 = 0u8;
let mut t_155: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
let mut t_156: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut x_157: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_158: Big = Big::default();
let mut t_159: Big = Big::default();
let mut t_160: u8 = 0u8;
let mut t_161: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_164: u64 = 0u64;
let mut t_165: u64 = 0u64;
let mut t_166: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_167: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_168: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_169: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_170: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_171: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_172: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut t_174: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_175: u64 = 0u64;
let mut t_176: u64 = 0u64;
let mut t_177: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_178: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_179: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_180: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_181: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_182: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut r_183: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_184: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
t_0 = a0.f_10.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_ac97cff9::C0 => {
r_2 = k_std_map_empty_6e90bdda();
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = a1.f_2.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_SummaryChange::C0(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = a1.f_0.clone();
t_8 = k_std_map_get_38819e79_u(t_6, x_3.clone(), t_7);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_987ee14d::C0 => {
t_9 = a0.f_0.clone();
t_10 = a0.f_1.clone();
t_11 = a0.f_2.clone();
t_12 = a0.f_3.clone();
t_13 = a0.f_4.clone();
t_14 = a0.f_5.clone();
t_15 = a0.f_6.clone();
t_16 = a0.f_7.clone();
t_17 = a0.f_8.clone();
t_18 = a0.f_9.clone();
t_19 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C1(x_3)) };
r_85 = Tstrata_types_TenantState { f_0: t_9, f_1: t_10, f_2: t_11, f_3: t_12, f_4: t_13, f_5: t_14, f_6: t_15, f_7: t_16, f_8: t_17, f_9: t_18, f_10: t_19 };
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
v_20 = __f0.clone();
t_21 = a1.f_1.clone();
t_22 = k_strata_types_SchemaVersion_eq_e65f4111_u(t_21, a2);
t_23 = ((t_22) ^ (1u8));
if (t_23) != 0 {
t_24 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_25 = a1.f_0.clone();
t_26 = Tstrata_types_SummaryState { f_1: 0u8, ..v_20 };
x_27 = k_std_map_insert_cbc07ee3_u(t_24, x_3, t_25, t_26);
t_28 = k_std_map_size_8a98bbe4(x_27.clone());
t_29 = Big::S(0i64);
t_30 = __nm_beq(t_28, t_29);
if (t_30) != 0 {
t_31 = a0.f_0.clone();
t_32 = a0.f_1.clone();
t_33 = a0.f_2.clone();
t_34 = a0.f_3.clone();
t_35 = a0.f_4.clone();
t_36 = a0.f_5.clone();
t_37 = a0.f_6.clone();
t_38 = a0.f_7.clone();
t_39 = a0.f_8.clone();
t_40 = a0.f_9.clone();
t_41 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) };
r_53 = Tstrata_types_TenantState { f_0: t_31, f_1: t_32, f_2: t_33, f_3: t_34, f_4: t_35, f_5: t_36, f_6: t_37, f_7: t_38, f_8: t_39, f_9: t_40, f_10: t_41 };
} else {
t_42 = a0.f_0.clone();
t_43 = a0.f_1.clone();
t_44 = a0.f_2.clone();
t_45 = a0.f_3.clone();
t_46 = a0.f_4.clone();
t_47 = a0.f_5.clone();
t_48 = a0.f_6.clone();
t_49 = a0.f_7.clone();
t_50 = a0.f_8.clone();
t_51 = a0.f_9.clone();
t_52 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C1(x_27)) };
r_53 = Tstrata_types_TenantState { f_0: t_42, f_1: t_43, f_2: t_44, f_3: t_45, f_4: t_46, f_5: t_47, f_6: t_48, f_7: t_49, f_8: t_50, f_9: t_51, f_10: t_52 };
}
r_84 = r_53;
} else {
t_54 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_55 = a1.f_0.clone();
t_56 = k_strata_kernel_summary_merge_1d4f0ad0_u(v_20, v_5);
x_57 = k_std_map_insert_cbc07ee3_u(t_54, x_3, t_55, t_56);
t_58 = k_std_map_size_8a98bbe4(x_57.clone());
t_59 = Big::S(0i64);
t_60 = __nm_beq(t_58, t_59);
if (t_60) != 0 {
t_61 = a0.f_0.clone();
t_62 = a0.f_1.clone();
t_63 = a0.f_2.clone();
t_64 = a0.f_3.clone();
t_65 = a0.f_4.clone();
t_66 = a0.f_5.clone();
t_67 = a0.f_6.clone();
t_68 = a0.f_7.clone();
t_69 = a0.f_8.clone();
t_70 = a0.f_9.clone();
t_71 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) };
r_83 = Tstrata_types_TenantState { f_0: t_61, f_1: t_62, f_2: t_63, f_3: t_64, f_4: t_65, f_5: t_66, f_6: t_67, f_7: t_68, f_8: t_69, f_9: t_70, f_10: t_71 };
} else {
t_72 = a0.f_0.clone();
t_73 = a0.f_1.clone();
t_74 = a0.f_2.clone();
t_75 = a0.f_3.clone();
t_76 = a0.f_4.clone();
t_77 = a0.f_5.clone();
t_78 = a0.f_6.clone();
t_79 = a0.f_7.clone();
t_80 = a0.f_8.clone();
t_81 = a0.f_9.clone();
t_82 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C1(x_57)) };
r_83 = Tstrata_types_TenantState { f_0: t_72, f_1: t_73, f_2: t_74, f_3: t_75, f_4: t_76, f_5: t_77, f_6: t_78, f_7: t_79, f_8: t_80, f_9: t_81, f_10: t_82 };
}
r_84 = r_83;
}
r_85 = r_84;
}
_ => {
__nm_trap();
}
}
}
r_184 = r_85;
}
__nm_Tstrata_types_SummaryChange::C1(__f0) => {
v_86 = __f0.clone();
t_87 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_88 = a1.f_0.clone();
t_89 = k_std_map_empty_1055b310();
t_90 = Tstrata_types_SummaryState { f_0: a2, f_1: v_86, f_2: t_89 };
x_91 = k_std_map_insert_cbc07ee3_u(t_87, x_3, t_88, t_90);
t_92 = k_std_map_size_8a98bbe4(x_91.clone());
t_93 = Big::S(0i64);
t_94 = __nm_beq(t_92, t_93);
if (t_94) != 0 {
t_95 = a0.f_0.clone();
t_96 = a0.f_1.clone();
t_97 = a0.f_2.clone();
t_98 = a0.f_3.clone();
t_99 = a0.f_4.clone();
t_100 = a0.f_5.clone();
t_101 = a0.f_6.clone();
t_102 = a0.f_7.clone();
t_103 = a0.f_8.clone();
t_104 = a0.f_9.clone();
t_105 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) };
r_117 = Tstrata_types_TenantState { f_0: t_95, f_1: t_96, f_2: t_97, f_3: t_98, f_4: t_99, f_5: t_100, f_6: t_101, f_7: t_102, f_8: t_103, f_9: t_104, f_10: t_105 };
} else {
t_106 = a0.f_0.clone();
t_107 = a0.f_1.clone();
t_108 = a0.f_2.clone();
t_109 = a0.f_3.clone();
t_110 = a0.f_4.clone();
t_111 = a0.f_5.clone();
t_112 = a0.f_6.clone();
t_113 = a0.f_7.clone();
t_114 = a0.f_8.clone();
t_115 = a0.f_9.clone();
t_116 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C1(x_91)) };
r_117 = Tstrata_types_TenantState { f_0: t_106, f_1: t_107, f_2: t_108, f_3: t_109, f_4: t_110, f_5: t_111, f_6: t_112, f_7: t_113, f_8: t_114, f_9: t_115, f_10: t_116 };
}
r_184 = r_117;
}
__nm_Tstrata_types_SummaryChange::C2 => {
t_118 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_119 = a1.f_0.clone();
x_120 = k_std_map_remove_f6f7325e_u(t_118, x_3, t_119);
t_121 = k_std_map_size_8a98bbe4(x_120.clone());
t_122 = Big::S(0i64);
t_123 = __nm_beq(t_121, t_122);
if (t_123) != 0 {
t_124 = a0.f_0.clone();
t_125 = a0.f_1.clone();
t_126 = a0.f_2.clone();
t_127 = a0.f_3.clone();
t_128 = a0.f_4.clone();
t_129 = a0.f_5.clone();
t_130 = a0.f_6.clone();
t_131 = a0.f_7.clone();
t_132 = a0.f_8.clone();
t_133 = a0.f_9.clone();
t_134 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) };
r_146 = Tstrata_types_TenantState { f_0: t_124, f_1: t_125, f_2: t_126, f_3: t_127, f_4: t_128, f_5: t_129, f_6: t_130, f_7: t_131, f_8: t_132, f_9: t_133, f_10: t_134 };
} else {
t_135 = a0.f_0.clone();
t_136 = a0.f_1.clone();
t_137 = a0.f_2.clone();
t_138 = a0.f_3.clone();
t_139 = a0.f_4.clone();
t_140 = a0.f_5.clone();
t_141 = a0.f_6.clone();
t_142 = a0.f_7.clone();
t_143 = a0.f_8.clone();
t_144 = a0.f_9.clone();
t_145 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C1(x_120)) };
r_146 = Tstrata_types_TenantState { f_0: t_135, f_1: t_136, f_2: t_137, f_3: t_138, f_4: t_139, f_5: t_140, f_6: t_141, f_7: t_142, f_8: t_143, f_9: t_144, f_10: t_145 };
}
r_184 = r_146;
}
__nm_Tstrata_types_SummaryChange::C3(__f0) => {
v_147 = __f0.clone();
t_148 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_149 = a1.f_0.clone();
t_150 = v_147.f_0.clone();
t_151 = v_147.f_1.clone();
t_152 = v_147.f_0.clone();
t_153 = k_strata_types_SchemaVersion_eq_e65f4111_u(t_152, a2);
t_154 = ((t_151) & (t_153));
t_155 = v_147.f_2.clone();
t_156 = Tstrata_types_SummaryState { f_0: t_150, f_1: t_154, f_2: t_155 };
x_157 = k_std_map_insert_cbc07ee3_u(t_148, x_3, t_149, t_156);
t_158 = k_std_map_size_8a98bbe4(x_157.clone());
t_159 = Big::S(0i64);
t_160 = __nm_beq(t_158, t_159);
if (t_160) != 0 {
t_161 = a0.f_0.clone();
t_162 = a0.f_1.clone();
t_163 = a0.f_2.clone();
t_164 = a0.f_3.clone();
t_165 = a0.f_4.clone();
t_166 = a0.f_5.clone();
t_167 = a0.f_6.clone();
t_168 = a0.f_7.clone();
t_169 = a0.f_8.clone();
t_170 = a0.f_9.clone();
t_171 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) };
r_183 = Tstrata_types_TenantState { f_0: t_161, f_1: t_162, f_2: t_163, f_3: t_164, f_4: t_165, f_5: t_166, f_6: t_167, f_7: t_168, f_8: t_169, f_9: t_170, f_10: t_171 };
} else {
t_172 = a0.f_0.clone();
t_173 = a0.f_1.clone();
t_174 = a0.f_2.clone();
t_175 = a0.f_3.clone();
t_176 = a0.f_4.clone();
t_177 = a0.f_5.clone();
t_178 = a0.f_6.clone();
t_179 = a0.f_7.clone();
t_180 = a0.f_8.clone();
t_181 = a0.f_9.clone();
t_182 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C1(x_157)) };
r_183 = Tstrata_types_TenantState { f_0: t_172, f_1: t_173, f_2: t_174, f_3: t_175, f_4: t_176, f_5: t_177, f_6: t_178, f_7: t_179, f_8: t_180, f_9: t_181, f_10: t_182 };
}
r_184 = r_183;
}
_ => {
__nm_trap();
}
}
}
return r_184;
}

pub fn k_strata_kernel_summary_group_id_cddc7b72(mut a0: Arc<Vec<Tstrata_types_Value>>) -> Arc<str> {
let mut t_0: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>);
let mut t_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_1 = k_strata_kernel_json_array_36516a42_u(t_0, a0);
return k_strata_kernel_canon_canonical_json_57023ca2(t_1);
}

pub fn k_strata_kernel_summary_merge_1d4f0ad0_u(mut a0: Tstrata_types_SummaryState, mut a1: Arc<Vec<Tstrata_types_SummaryGroup>>) -> Tstrata_types_SummaryState {
let mut t_0: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
let mut t_1: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
let mut t_2: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_9: Tstd_Option_bf1896d2 = Tstd_Option_bf1896d2::__nm_zero();
let mut t_10: Big = Big::default();
let mut t_11: i128 = 0i128;
let mut t_12: Big = Big::default();
let mut t_13: i128 = 0i128;
let mut t_14: Big = Big::default();
let mut t_15: i128 = 0i128;
let mut t_16: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut v_17: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut r_18: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut x_19: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_20: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut x_21: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_22: u8 = 0u8;
let mut t_23: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_24: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_25: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_26: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut r_27: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
t_0 = a0.f_2.clone();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.summary.merge");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = t_2.f_0.clone();
x_7 = k_strata_kernel_summary_group_id_cddc7b72(t_6);
t_8 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_4d6dc625_u(t_8, t_1.clone(), x_7.clone());
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_bf1896d2::C0 => {
t_10 = Big::S(0i64);
if (((__nm_blt(t_10.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_10.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_11 = ((__nm_btos(t_10)) as i128);
t_12 = Big::S(0i64);
if (((__nm_blt(t_12.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_12.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_13 = ((__nm_btos(t_12)) as i128);
t_14 = Big::S(0i64);
if (((__nm_blt(t_14.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_14.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_15 = ((__nm_btos(t_14)) as i128);
t_16 = k_std_map_empty_7a2b7f79();
r_18 = Tstrata_kernel_summary_Acc { f_0: t_11, f_1: t_13, f_2: t_15, f_3: t_16 };
}
__nm_Tstd_Option_bf1896d2::C1(__f0) => {
v_17 = __f0.clone();
r_18 = k_strata_kernel_summary_Acc_of_e3839de6(v_17);
}
_ => {
__nm_trap();
}
}
}
x_19 = r_18;
t_20 = k_strata_kernel_summary_Acc_of_e3839de6(t_2.clone());
x_21 = k_strata_kernel_summary_Acc_add_8375f4ba_u(x_19, t_20);
t_22 = k_strata_kernel_summary_Acc_is_zero_08d3e92c(x_21.clone());
if (t_22) != 0 {
t_23 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_27 = k_std_map_remove_c2813d52_u(t_23, t_1, x_7);
} else {
t_24 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_25 = t_2.f_0.clone();
t_26 = k_strata_kernel_summary_Acc_group_c45bc7f4_u(x_21, t_25);
r_27 = k_std_map_insert_b3541b3d_u(t_24, t_1, x_7, t_26);
}
t_1 = r_27;
t_3 = (t_3).wrapping_add(1u64);
}
return Tstrata_types_SummaryState { f_2: t_1, ..a0 };
}

pub fn k_strata_kernel_transition_Draft_finish_0dd371bb_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_Output) -> Tstrata_types_TransitionResult {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_1: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_2: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut x_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_5: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_6: u64 = 0u64;
let mut x_7: u64 = 0u64;
let mut t_8: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_9: Big = Big::default();
let mut t_22: Arc<dyn Fn(Big) -> Tstrata_types_DomainEvent> = (Arc::new(|_p0: Big| -> Tstrata_types_DomainEvent { __nm_trap() }) as Arc<dyn Fn(Big) -> Tstrata_types_DomainEvent>);
let mut x_23: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_26: Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Effect> = (Arc::new(|_p0: Tstrata_types_DomainEvent| -> Tstrata_types_Effect { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Effect>);
let mut t_27: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut x_31: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut x_33: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_34: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_35: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_36: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_37: u64 = 0u64;
let mut t_38: u64 = 0u64;
let mut t_39: Big = Big::default();
let mut t_40: u64 = 0u64;
let mut t_41: u64 = 0u64;
let mut t_42: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_43: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_44: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = a0.f_0.clone();
t_1 = a0.f_1.clone();
t_2 = t_0.f_2.clone();
x_3 = t_2.f_0.clone();
t_4 = (x_3).wrapping_add(1u64);
x_5 = Tstrata_types_StateRevision { f_0: t_4 };
t_6 = t_0.f_4.clone();
x_7 = (t_6).wrapping_add(1u64);
t_8 = a0.f_4.clone();
t_9 = __nm_bofu((((t_8.len() as u64)) as u128));
t_22 = { let __c0 = t_0.f_0.clone(); let __c1 = x_7; let __c2 = x_5.clone(); let __c3 = t_1.f_3.clone(); let __c4 = t_1.f_1.clone(); let __c5 = t_1.f_4.clone(); let __c6 = a0.f_4.clone(); (Arc::new(move |_a0: Big| -> Tstrata_types_DomainEvent { k_strata_kernel_transition_Draft_finish_0dd371bb_u_l_10(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), _a0) }) as Arc<dyn Fn(Big) -> Tstrata_types_DomainEvent>) };
x_23 = k_std_array_tabulate_baa081a8_u(t_9, t_22);
t_26 = { (Arc::new(move |_a0: Tstrata_types_DomainEvent| -> Tstrata_types_Effect { k_strata_kernel_transition_Draft_finish_0dd371bb_u_l_24(_a0) }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Effect>) };
t_27 = Arc::new(Vec::<Tstrata_types_Effect>::new());
t_28 = 0u64;
t_29 = (x_23.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.transition.Draft.finish");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
{ let __v = (&*(t_26.clone()))(x_23[__nm_ix(t_28)].clone()); __nm_push("strata.kernel.transition.Draft.finish", &mut t_27, __v); }
t_28 = (t_28).wrapping_add(1u64);
}
x_31 = t_27;
t_32 = a0.f_5.clone();
x_33 = k_std_array_concat_2bf125dc_u(x_31, t_32);
t_34 = t_0.f_0.clone();
t_35 = t_0.f_2.clone();
t_36 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C1(t_35)) };
t_37 = a0.f_7.clone();
t_38 = t_0.f_4.clone();
t_39 = __nm_bofu((((x_23.len() as u64)) as u128));
if (((__nm_blt(t_39.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_39.clone())))) != 0 {
__nm_fail("strata.kernel.transition.Draft.finish", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_40 = ((__nm_btos(t_39)) as u64);
t_41 = (t_38).wrapping_add(t_40);
t_42 = a0.f_3.clone();
t_43 = Tstrata_types_StateDelta { f_0: t_34, f_1: t_36, f_2: x_5, f_3: t_37, f_4: t_41, f_5: t_42 };
t_44 = a0.f_6.clone();
return Tstrata_types_TransitionResult { f_0: t_43, f_1: x_23, f_2: x_33, f_3: t_44, f_4: a1 };
}

pub fn k_strata_kernel_transition_Draft_finish_0dd371bb_u_l_10(mut cp_11: Tstrata_types_TenantId, mut cp_12: u64, mut cp_15: Tstrata_types_StateRevision, mut cp_16: Tstrata_types_Timestamp, mut cp_17: Tstrata_types_Principal, mut cp_18: Arc<str>, mut cp_19: Arc<Vec<Tstrata_types_EventBody>>, mut a0: Big) -> Tstrata_types_DomainEvent {
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_20: Big = Big::default();
let mut t_21: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), a0.clone())))) != 0 {
__nm_fail("strata.kernel.transition.Draft.finish", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_13 = ((__nm_btos(a0.clone())) as u64);
t_14 = (cp_12).wrapping_add(t_13);
t_20 = __nm_bofu((((cp_19.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_20, a0.clone())))) != 0 {
__nm_fail("strata.kernel.transition.Draft.finish", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_21 = cp_19[__nm_ix(((__nm_btos(a0)) as u64))].clone();
return Tstrata_types_DomainEvent { f_0: cp_11, f_1: t_14, f_2: cp_15, f_3: cp_16, f_4: cp_17, f_5: cp_18, f_6: t_21 };
}

pub fn k_strata_kernel_transition_Draft_finish_0dd371bb_u_l_24(mut a0: Tstrata_types_DomainEvent) -> Tstrata_types_Effect {
let mut t_25: u64 = 0u64;
t_25 = a0.f_1.clone();
return Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C0(t_25)) };
}

pub fn k_strata_kernel_transition_INVITATION_LIFE_35a8c718(mut a0: u8) -> i64 {
return (1209600000u64 as i64);
}

pub fn k_strata_kernel_transition_apply_delta_42a1018f_u(mut a0: Tstd_Option_6085bea9, mut a1: Tstrata_types_StateDelta) -> Tstrata_types_Result_11ae3666 {
let mut t_0: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_11: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_12: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_15: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_16: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_17: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_20: u64 = 0u64;
let mut v_21: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_22: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut r_25: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_26: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_30: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_31: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_32: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_33: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_34: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_35: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_36: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_37: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_38: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_39: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_40: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_41: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_StateRevision| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>>);
let mut t_42: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_StateRevision| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>>);
let mut t_46: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_51: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_52: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_53: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_54: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_55: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_StateRevision| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>>);
let mut t_56: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_StateRevision| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>>);
let mut t_60: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_61: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_66: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_67: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_68: u8 = 0u8;
let mut t_69: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_70: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_71: u8 = 0u8;
let mut t_72: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_73: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_StateRevision| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>>);
let mut t_74: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_StateRevision| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>>);
let mut t_78: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_79: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_84: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut t_85: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_86: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_StateRevision| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>>);
let mut t_87: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_StateRevision| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>>);
let mut t_91: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_92: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_97: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut r_98: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut r_99: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_100: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_101: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_102: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_103: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_104: u64 = 0u64;
let mut t_105: u64 = 0u64;
let mut v_107: Arc<str> = Arc::<str>::from("");
let mut v_108: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_109: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_110: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_111: Big = Big::default();
let mut t_112: Big = Big::default();
let mut t_113: u8 = 0u8;
let mut t_114: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_115: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_116: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_117: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut r_118: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut v_119: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_120: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_121: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_122: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_123: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_124: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_125: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_126: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_127: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_128: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_129: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_130: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_131: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_132: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut v_133: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_134: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_135: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_136: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_137: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_138: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_139: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut x_140: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_141: Big = Big::default();
let mut t_142: Big = Big::default();
let mut t_143: u8 = 0u8;
let mut t_144: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_145: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_146: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_147: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut r_148: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut r_149: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut v_150: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_151: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_152: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_153: Arc<str> = Arc::<str>::from("");
let mut v_154: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_155: u64 = 0u64;
let mut v_156: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_157: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut t_158: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_159: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut r_160: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_161: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_162: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_165: u64 = 0u64;
let mut t_166: u64 = 0u64;
let mut t_167: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_168: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_169: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_170: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_171: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_172: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_173: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_174: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_175: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_0 = a1.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_41bef1c5::C0 => {
t_1 = a1.f_5.clone();
t_2 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.transition.apply_delta");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_8 = __f0.clone();
r_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_8)) };
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_9 = __f0.clone();
r_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_12 = __f0.clone();
r_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_15 = __f0.clone();
r_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
v_18 = __f2.clone();
r_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_21 = __f0.clone();
r_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_22 = __f0.clone();
r_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
_ => {
__nm_trap();
}
}
}
r_25 = r_23;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_24 = __f0.clone();
r_25 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_25;
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_26 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_27 = k_strata_kernel_intent_DomainError_new_996df661_u(t_26, Arc::<str>::from("delta creates no tenant"));
r_38 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(t_27)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_28 = __f0.clone();
t_29 = a1.f_0.clone();
t_30 = Tstrata_types_StateRevision { f_0: 0u64 };
t_31 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512(0u8);
t_32 = k_std_map_empty_de116854();
t_33 = k_std_map_empty_9d4dbf2a();
t_34 = Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) };
t_35 = Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) };
t_36 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) };
t_37 = Tstrata_types_TenantState { f_0: t_29, f_1: v_28, f_2: t_30, f_3: 1u64, f_4: 0u64, f_5: t_31, f_6: t_32, f_7: t_33, f_8: t_34, f_9: t_35, f_10: t_36 };
r_38 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C0(t_37)) };
}
_ => {
__nm_trap();
}
}
}
r_51 = r_38;
}
__nm_Tstd_Option_41bef1c5::C1(__f0) => {
v_39 = __f0.clone();
t_40 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C16) };
t_41 = { (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<str> { k_strata_kernel_debug_types_StateRevision_b86e51a4(_a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>>) };
t_42 = a1.f_1.clone();
t_43 = k_strata_kernel_debug_option_2ff81389_u(t_41, t_42);
t_44 = __nm_cat(&*(Arc::<str>::from("delta is based on ")), &*(t_43));
t_45 = { (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<str> { k_strata_kernel_debug_types_StateRevision_b86e51a4(_a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>>) };
t_46 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) };
t_47 = k_strata_kernel_debug_option_2ff81389_u(t_45, t_46);
t_48 = __nm_cat(&*(Arc::<str>::from(", state is at ")), &*(t_47));
t_49 = __nm_cat(&*(t_44), &*(t_48));
t_50 = k_strata_kernel_intent_DomainError_new_996df661_u(t_40, t_49);
r_51 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(t_50)) };
}
_ => {
__nm_trap();
}
}
}
r_99 = r_51;
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_52 = __f0.clone();
t_53 = a1.f_1.clone();
{ let __nm_s = t_53;
match &*__nm_s.v {
__nm_Tstd_Option_41bef1c5::C0 => {
t_54 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C16) };
t_55 = { (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<str> { k_strata_kernel_debug_types_StateRevision_b86e51a4(_a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>>) };
t_56 = a1.f_1.clone();
t_57 = k_strata_kernel_debug_option_2ff81389_u(t_55, t_56);
t_58 = __nm_cat(&*(Arc::<str>::from("delta is based on ")), &*(t_57));
t_59 = { (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<str> { k_strata_kernel_debug_types_StateRevision_b86e51a4(_a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>>) };
t_60 = v_52.f_2.clone();
t_61 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C1(t_60)) };
t_62 = k_strata_kernel_debug_option_2ff81389_u(t_59, t_61);
t_63 = __nm_cat(&*(Arc::<str>::from(", state is at ")), &*(t_62));
t_64 = __nm_cat(&*(t_58), &*(t_63));
t_65 = k_strata_kernel_intent_DomainError_new_996df661_u(t_54, t_64);
r_98 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(t_65)) };
}
__nm_Tstd_Option_41bef1c5::C1(__f0) => {
v_66 = __f0.clone();
t_67 = v_52.f_2.clone();
t_68 = k_strata_types_StateRevision_eq_1e628264_u(t_67, v_66);
if (t_68) != 0 {
t_69 = v_52.f_0.clone();
t_70 = a1.f_0.clone();
t_71 = k_strata_types_TenantId_eq_dc38ce95_u(t_69, t_70);
if (t_71) != 0 {
r_84 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C0(v_52)) };
} else {
t_72 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C16) };
t_73 = { (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<str> { k_strata_kernel_debug_types_StateRevision_b86e51a4(_a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>>) };
t_74 = a1.f_1.clone();
t_75 = k_strata_kernel_debug_option_2ff81389_u(t_73, t_74);
t_76 = __nm_cat(&*(Arc::<str>::from("delta is based on ")), &*(t_75));
t_77 = { (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<str> { k_strata_kernel_debug_types_StateRevision_b86e51a4(_a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>>) };
t_78 = v_52.f_2.clone();
t_79 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C1(t_78)) };
t_80 = k_strata_kernel_debug_option_2ff81389_u(t_77, t_79);
t_81 = __nm_cat(&*(Arc::<str>::from(", state is at ")), &*(t_80));
t_82 = __nm_cat(&*(t_76), &*(t_81));
t_83 = k_strata_kernel_intent_DomainError_new_996df661_u(t_72, t_82);
r_84 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(t_83)) };
}
r_97 = r_84;
} else {
t_85 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C16) };
t_86 = { (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<str> { k_strata_kernel_debug_types_StateRevision_b86e51a4(_a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>>) };
t_87 = a1.f_1.clone();
t_88 = k_strata_kernel_debug_option_2ff81389_u(t_86, t_87);
t_89 = __nm_cat(&*(Arc::<str>::from("delta is based on ")), &*(t_88));
t_90 = { (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<str> { k_strata_kernel_debug_types_StateRevision_b86e51a4(_a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<str>>) };
t_91 = v_52.f_2.clone();
t_92 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C1(t_91)) };
t_93 = k_strata_kernel_debug_option_2ff81389_u(t_90, t_92);
t_94 = __nm_cat(&*(Arc::<str>::from(", state is at ")), &*(t_93));
t_95 = __nm_cat(&*(t_89), &*(t_94));
t_96 = k_strata_kernel_intent_DomainError_new_996df661_u(t_85, t_95);
r_97 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(t_96)) };
}
r_98 = r_97;
}
_ => {
__nm_trap();
}
}
}
r_99 = r_98;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_99;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_100 = __f0.clone();
t_101 = a1.f_5.clone();
t_102 = v_100;
t_104 = 0u64;
t_105 = (t_101.len() as u64);
'l_L_106: loop {
__nm_tick("strata.kernel.transition.apply_delta");
if ((((t_104) >= (t_105)) as u8)) != 0 {
break 'l_L_106;
} else {
}
t_103 = t_101[__nm_ix(t_104)].clone();
{ let __nm_s = t_103.clone();
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_107 = __f0.clone();
r_160 = t_102;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_108 = __f0.clone();
r_160 = Tstrata_types_TenantState { f_5: v_108, ..t_102 };
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_109 = __f0.clone();
v_110 = __f1.clone();
t_111 = k_std_set_size_906a4d9b(v_110.clone());
t_112 = Big::S(0i64);
t_113 = __nm_beq(t_111, t_112);
if (t_113) != 0 {
t_114 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_115 = t_102.f_6.clone();
r_118 = k_std_map_remove_65b1cf9c_u(t_114, t_115, v_109);
} else {
t_116 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_117 = t_102.f_6.clone();
r_118 = k_std_map_insert_ab8055dc_u(t_116, t_117, v_109, v_110);
}
r_160 = Tstrata_types_TenantState { f_6: r_118, ..t_102 };
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_119 = __f0.clone();
t_120 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_121 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_122 = t_102.f_7.clone();
t_123 = v_119.f_1.clone();
t_124 = k_std_map_get_c0f25c9a_u(t_121, t_122, t_123);
{ let __nm_s = t_124;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_126 = k_std_map_empty_cca1c725();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_125 = __f0.clone();
r_126 = v_125;
}
_ => {
__nm_trap();
}
}
}
t_127 = v_119.f_0.clone();
x_128 = k_std_map_insert_7a9d6b06_u(t_120, r_126, t_127, v_119.clone());
t_129 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_130 = t_102.f_7.clone();
t_131 = v_119.f_1.clone();
t_132 = k_std_map_insert_f262bfb6_u(t_129, t_130, t_131, x_128);
r_160 = Tstrata_types_TenantState { f_7: t_132, ..t_102 };
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_133 = __f0.clone();
v_134 = __f1.clone();
t_135 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_136 = t_102.f_7.clone();
t_137 = k_std_map_get_c0f25c9a_u(t_135, t_136, v_133.clone());
{ let __nm_s = t_137;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_149 = t_102.f_7.clone();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_138 = __f0.clone();
t_139 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
x_140 = k_std_map_remove_de2b604d_u(t_139, v_138, v_134);
t_141 = k_std_map_size_83c467e1(x_140.clone());
t_142 = Big::S(0i64);
t_143 = __nm_beq(t_141, t_142);
if (t_143) != 0 {
t_144 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_145 = t_102.f_7.clone();
r_148 = k_std_map_remove_b207105e_u(t_144, t_145, v_133);
} else {
t_146 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_147 = t_102.f_7.clone();
r_148 = k_std_map_insert_f262bfb6_u(t_146, t_147, v_133, x_140);
}
r_149 = r_148;
}
_ => {
__nm_trap();
}
}
}
r_160 = Tstrata_types_TenantState { f_7: r_149, ..t_102 };
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_150 = __f0.clone();
r_160 = k_strata_kernel_settings_apply_op_718af6f7_u(t_102, t_103);
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_151 = __f0.clone();
v_152 = __f1.clone();
v_153 = __f2.clone();
r_160 = k_strata_kernel_settings_apply_op_718af6f7_u(t_102, t_103);
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_154 = __f0.clone();
v_155 = __f1.clone();
r_160 = k_strata_kernel_settings_apply_op_718af6f7_u(t_102, t_103);
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_156 = __f0.clone();
r_160 = k_strata_kernel_ledger_apply_6e91e61b_u(t_102, v_156);
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_157 = __f0.clone();
t_158 = t_102.f_5.clone();
t_159 = t_158.f_0.clone();
r_160 = k_strata_kernel_summary_apply_7b783b12_u(t_102, v_157, t_159);
}
_ => {
__nm_trap();
}
}
}
t_102 = r_160;
t_104 = (t_104).wrapping_add(1u64);
}
x_161 = t_102;
t_162 = x_161.f_0.clone();
t_163 = x_161.f_1.clone();
t_164 = a1.f_2.clone();
t_165 = a1.f_3.clone();
t_166 = a1.f_4.clone();
t_167 = x_161.f_5.clone();
t_168 = x_161.f_6.clone();
t_169 = x_161.f_7.clone();
t_170 = x_161.f_8.clone();
t_171 = x_161.f_9.clone();
t_172 = x_161.f_10.clone();
t_173 = Tstrata_types_TenantState { f_0: t_162, f_1: t_163, f_2: t_164, f_3: t_165, f_4: t_166, f_5: t_167, f_6: t_168, f_7: t_169, f_8: t_170, f_9: t_171, f_10: t_172 };
r_175 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C0(t_173)) };
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_174 = __f0.clone();
r_175 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(v_174)) };
}
_ => {
__nm_trap();
}
}
}
return r_175;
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

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_RoleId, mut a3: Tstrata_types_ObjectTypeId, mut a4: Tstrata_types_Expr) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_4: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_5: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_6: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_7: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_9: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_10: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_11: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_12: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_16: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_20: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_21: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_22: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_28: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_33: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_34: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: u8 = 0u8;
let mut t_37: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_38: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_43: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_44: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_45: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_46: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_47: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_48: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut v_49: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_50: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
let mut t_51: u8 = 0u8;
let mut t_52: Tstd_Tuple2_01560dd5 = Tstd_Tuple2_01560dd5::__nm_zero();
let mut t_53: u64 = 0u64;
let mut t_54: u64 = 0u64;
let mut t_56: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_57: Tstrata_types_HoldTarget = Tstrata_types_HoldTarget::__nm_zero();
let mut v_58: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_59: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_60: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_61: u8 = 0u8;
let mut r_62: u8 = 0u8;
let mut t_63: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_64: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_69: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_70: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_71: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_72: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_73: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_74: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_75: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_76: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_77: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_78: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_79: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_80: u8 = 0u8;
let mut t_81: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_82: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_83: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_84: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_85: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_86: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_87: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_88: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_89: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_90: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_91: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_92: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_93: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_94: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_95: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_96: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_97: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut v_98: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut r_99: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_100: Tstrata_types_ScopedRole = Tstrata_types_ScopedRole::__nm_zero();
let mut t_101: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_102: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut x_103: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_104: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_105: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_106: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_107: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_108: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_109: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_110: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_111: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_112: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut v_113: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut r_114: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_115: Tstrata_types_ScopedRole = Tstrata_types_ScopedRole::__nm_zero();
let mut t_116: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_117: Big = Big::default();
let mut t_118: Big = Big::default();
let mut t_119: u8 = 0u8;
let mut t_120: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_121: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_122: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_123: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_124: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_125: u8 = 0u8;
let mut t_126: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_127: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_128: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_129: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_130: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_131: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_132: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_133: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_134: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_135: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_136: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_137: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_138: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_139: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_140: Big = Big::default();
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_145: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_146: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_147: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_148: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_149: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_150: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_151: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_152: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_153: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_154: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_155: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_158: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_159: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_160: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_163: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_164: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_165: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_166: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_167: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_168: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_169: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_170: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_171: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_172: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
t_1 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
t_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_3 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_4 = Tstrata_kernel_rules_Subject { f_0: t_2, f_1: t_3 };
t_5 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_4);
t_6 = t_5.f_0.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_7 = __f0.clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_9 = t_5.f_1.clone();
t_10 = t_9.f_0.clone();
t_11 = t_10.f_5.clone();
t_12 = t_11.f_2.clone();
t_13 = k_std_map_has_17017063_u(t_8, t_12, a2.clone());
t_14 = ((t_13) ^ (1u8));
if (t_14) != 0 {
t_15 = t_5.f_1.clone();
t_16 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C7) };
t_17 = a2.f_0.clone();
t_18 = __nm_cat(&*(Arc::<str>::from("no role ")), &*(t_17));
t_19 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_15, t_16, t_18);
t_20 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_19)) };
t_21 = t_5.f_1.clone();
r_168 = Tstd_Tuple2_a1f209cb { f_0: t_20, f_1: t_21 };
} else {
t_22 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_23 = k_strata_types_RoleId_eq_72a603d0_u(a2.clone(), t_22);
t_24 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_25 = k_strata_types_RoleId_eq_72a603d0_u(a2.clone(), t_24);
t_26 = ((t_23) | (t_25));
if (t_26) != 0 {
t_27 = t_5.f_1.clone();
t_28 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_29 = a2.f_0.clone();
t_30 = __nm_cat(&*(t_29), &*(Arc::<str>::from(" is not narrowed by a scope")));
t_31 = __nm_cat(&*(Arc::<str>::from("the role ")), &*(t_30));
t_32 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_27, t_28, t_31);
t_33 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_32)) };
t_34 = t_5.f_1.clone();
r_167 = Tstd_Tuple2_a1f209cb { f_0: t_33, f_1: t_34 };
} else {
t_35 = a2.f_0.clone();
t_36 = k_strata_kernel_products_is_staging_role_7ec0bfc5(t_35);
if (t_36) != 0 {
t_37 = t_5.f_1.clone();
t_38 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_39 = a2.f_0.clone();
t_40 = __nm_cat(&*(t_39), &*(Arc::<str>::from(" is reserved for a staged upgrade and is not assigned")));
t_41 = __nm_cat(&*(Arc::<str>::from("the role ")), &*(t_40));
t_42 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_37, t_38, t_41);
t_43 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_42)) };
t_44 = t_5.f_1.clone();
r_166 = Tstd_Tuple2_a1f209cb { f_0: t_43, f_1: t_44 };
} else {
t_45 = t_5.f_1.clone();
t_46 = t_45.f_0.clone();
t_47 = t_46.f_5.clone();
t_48 = t_47.f_22.clone();
{ let __nm_s = t_48;
match &*__nm_s.v {
__nm_Tstd_Option_ad3387a8::C0 => {
r_62 = 0u8;
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
v_49 = __f0.clone();
t_50 = k_std_map_entries_2fe3e1f8(v_49);
t_51 = 0u8;
t_53 = 0u64;
t_54 = (t_50.len() as u64);
'l_L_55: loop {
__nm_tick("strata.kernel.transition.assign_scoped_role");
if ((((t_53) >= (t_54)) as u8)) != 0 {
break 'l_L_55;
} else {
}
t_52 = t_50[__nm_ix(t_53)].clone();
t_56 = t_52.f_1.clone();
t_57 = t_56.f_2.clone();
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstrata_types_HoldTarget::C0(__f0) => {
v_58 = __f0.clone();
r_61 = 0u8;
}
__nm_Tstrata_types_HoldTarget::C1(__f0) => {
v_59 = __f0.clone();
r_61 = k_strata_types_RoleId_eq_72a603d0_u(v_59, a2.clone());
}
__nm_Tstrata_types_HoldTarget::C2(__f0) => {
v_60 = __f0.clone();
r_61 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_51 = ((t_51) | (r_61));
t_53 = (t_53).wrapping_add(1u64);
}
r_62 = t_51;
}
_ => {
__nm_trap();
}
}
}
if (r_62) != 0 {
t_63 = t_5.f_1.clone();
t_64 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_65 = a2.f_0.clone();
t_66 = __nm_cat(&*(t_65), &*(Arc::<str>::from(" is named by a hold rule, which a scoped assignment does not go through")));
t_67 = __nm_cat(&*(Arc::<str>::from("the role ")), &*(t_66));
t_68 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_63, t_64, t_67);
t_69 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_68)) };
t_70 = t_5.f_1.clone();
r_165 = Tstd_Tuple2_a1f209cb { f_0: t_69, f_1: t_70 };
} else {
t_71 = t_5.f_1.clone();
t_72 = t_71.f_0.clone();
t_73 = t_72.f_5.clone();
t_74 = k_strata_kernel_scoped_predicate_problem_cb79191d_u(t_73, a3.clone(), a4.clone());
{ let __nm_s = t_74;
match &*__nm_s.v {
__nm_Tstd_Option_01f6520e::C0 => {
t_75 = t_5.f_1.clone();
t_76 = Arc::new(Vec::<Tstrata_types_RoleId>::new());
t_77 = { let mut __t = t_76; let __v = a2.clone(); __nm_push("strata.kernel.transition.assign_scoped_role", &mut __t, __v); __t };
t_78 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_75, t_77);
t_79 = t_78.f_0.clone();
{ let __nm_s = t_79;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_80 = __f0.clone();
t_81 = t_78.f_1.clone();
t_82 = t_81.f_0.clone();
t_83 = t_82.f_5.clone();
t_84 = k_strata_kernel_scoped_without_one_97ca4600_u(t_83, a1.clone(), a2.clone(), a3.clone());
{ let __nm_s = t_84;
match &*__nm_s.v {
__nm_Tstd_Option_7beab53f::C0 => {
t_85 = t_78.f_1.clone();
t_86 = t_85.f_0.clone();
r_88 = t_86.f_5.clone();
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
v_87 = __f0.clone();
r_88 = v_87;
}
_ => {
__nm_trap();
}
}
}
t_89 = t_78.f_1.clone();
t_90 = t_89.f_0.clone();
t_91 = t_90.f_5.clone();
t_92 = k_strata_kernel_scoped_without_one_97ca4600_u(t_91, a1.clone(), a2.clone(), a3.clone());
{ let __nm_s = t_92;
match &*__nm_s.v {
__nm_Tstd_Option_7beab53f::C0 => {
t_93 = t_78.f_1.clone();
t_94 = t_93.f_0.clone();
r_96 = t_94.f_5.clone();
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
v_95 = __f0.clone();
r_96 = v_95;
}
_ => {
__nm_trap();
}
}
}
t_97 = r_96.f_21.clone();
{ let __nm_s = t_97;
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_99 = Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_98 = __f0.clone();
r_99 = v_98;
}
_ => {
__nm_trap();
}
}
}
t_100 = Tstrata_types_ScopedRole { f_0: a1.clone(), f_1: a2.clone(), f_2: a3.clone(), f_3: a4.clone() };
t_101 = { let mut __t = r_99; let __v = t_100; __nm_push("strata.kernel.transition.assign_scoped_role", &mut __t, __v); __t };
t_102 = Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C1(t_101)) };
x_103 = Tstrata_types_TenantSchema { f_21: t_102, ..r_88 };
t_104 = t_78.f_1.clone();
t_105 = t_104.f_0.clone();
t_106 = t_105.f_5.clone();
t_107 = k_strata_kernel_scoped_without_one_97ca4600_u(t_106, a1.clone(), a2.clone(), a3.clone());
{ let __nm_s = t_107;
match &*__nm_s.v {
__nm_Tstd_Option_7beab53f::C0 => {
t_108 = t_78.f_1.clone();
t_109 = t_108.f_0.clone();
r_111 = t_109.f_5.clone();
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
v_110 = __f0.clone();
r_111 = v_110;
}
_ => {
__nm_trap();
}
}
}
t_112 = r_111.f_21.clone();
{ let __nm_s = t_112;
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_114 = Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_113 = __f0.clone();
r_114 = v_113;
}
_ => {
__nm_trap();
}
}
}
t_115 = Tstrata_types_ScopedRole { f_0: a1, f_1: a2, f_2: a3, f_3: a4 };
t_116 = { let mut __t = r_114; let __v = t_115; __nm_push("strata.kernel.transition.assign_scoped_role", &mut __t, __v); __t };
t_117 = __nm_bofu((((t_116.len() as u64)) as u128));
t_118 = k_strata_kernel_scoped_MAX_SCOPED_ROLES_7f55dc31(0u8);
t_119 = __nm_ble(t_117, t_118);
if (t_119) != 0 {
t_120 = t_78.f_1.clone();
t_121 = t_78.f_1.clone();
t_122 = t_121.f_0.clone();
t_123 = t_122.f_6.clone();
t_124 = k_strata_kernel_transition_require_duties__361bdafa_u(t_120, t_123, x_103.clone());
{ let __nm_s = t_124;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_125 = __f0.clone();
t_126 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
t_127 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_126)) };
t_128 = t_78.f_1.clone();
t_129 = t_78.f_1.clone();
t_130 = t_129.f_3.clone();
t_131 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(x_103)) };
t_132 = { let mut __t = t_130; let __v = t_131; __nm_push("strata.kernel.transition.assign_scoped_role", &mut __t, __v); __t };
t_133 = Tstrata_kernel_transition_Draft { f_3: t_132, ..t_128 };
r_137 = Tstd_Tuple2_a1f209cb { f_0: t_127, f_1: t_133 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_134 = __f0.clone();
t_135 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_134)) };
t_136 = t_78.f_1.clone();
r_137 = Tstd_Tuple2_a1f209cb { f_0: t_135, f_1: t_136 };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_137;
} else {
t_138 = t_78.f_1.clone();
t_139 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_140 = k_strata_kernel_scoped_MAX_SCOPED_ROLES_7f55dc31(0u8);
t_141 = __nm_bdec(t_140);
t_142 = __nm_cat(&*(t_141), &*(Arc::<str>::from(" scoped role assignments")));
t_143 = __nm_cat(&*(Arc::<str>::from("more than ")), &*(t_142));
t_144 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_138, t_139, t_143);
t_145 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_144)) };
t_146 = t_78.f_1.clone();
r_147 = Tstd_Tuple2_a1f209cb { f_0: t_145, f_1: t_146 };
}
r_151 = r_147;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_148 = __f0.clone();
t_149 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_148)) };
t_150 = t_78.f_1.clone();
r_151 = Tstd_Tuple2_a1f209cb { f_0: t_149, f_1: t_150 };
}
_ => {
__nm_trap();
}
}
}
r_164 = r_151;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
v_152 = __f0.clone();
t_153 = t_5.f_1.clone();
t_154 = t_5.f_1.clone();
t_155 = t_154.f_6.clone();
t_156 = v_152.f_1.clone();
t_157 = Tstrata_types_Check { f_0: Arc::<str>::from("scope:predicate"), f_1: 0u8, f_2: t_156 };
t_158 = { let mut __t = t_155; let __v = t_157; __nm_push("strata.kernel.transition.assign_scoped_role", &mut __t, __v); __t };
x_159 = Tstrata_kernel_transition_Draft { f_6: t_158, ..t_153 };
t_160 = v_152.f_0.clone();
t_161 = v_152.f_1.clone();
t_162 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_159.clone(), t_160, t_161);
t_163 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_162)) };
r_164 = Tstd_Tuple2_a1f209cb { f_0: t_163, f_1: x_159 };
}
_ => {
__nm_trap();
}
}
}
r_165 = r_164;
}
r_166 = r_165;
}
r_167 = r_166;
}
r_168 = r_167;
}
r_172 = r_168;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_169 = __f0.clone();
t_170 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_169)) };
t_171 = t_5.f_1.clone();
r_172 = Tstd_Tuple2_a1f209cb { f_0: t_170, f_1: t_171 };
}
_ => {
__nm_trap();
}
}
}
return r_172;
}

pub fn k_strata_kernel_transition_change_member_0a3a873d_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_RoleId, mut a3: u8) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_4: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_5: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_6: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_7: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_9: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_10: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_11: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_12: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_16: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_20: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_21: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_22: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_25: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_26: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_27: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_28: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut t_32: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_33: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_38: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_39: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_40: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_43: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_44: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_45: u8 = 0u8;
let mut t_46: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_47: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_48: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_49: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_50: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_51: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_52: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_53: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_54: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_55: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_56: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_57: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_58: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_59: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_60: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_61: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_62: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_63: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_64: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_65: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_66: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_67: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut x_68: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_69: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_70: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_71: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_72: Tstd_Tuple2_ed9b306f = Tstd_Tuple2_ed9b306f::__nm_zero();
let mut t_73: u8 = 0u8;
let mut t_74: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_75: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_76: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_77: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_78: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_79: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut r_80: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut x_81: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_82: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_83: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_84: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_85: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_86: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_87: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_88: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_89: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_90: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_91: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_92: u8 = 0u8;
let mut t_93: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_94: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_95: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_96: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_97: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_98: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut v_99: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_100: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_101: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_102: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_103: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_104: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut r_105: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_106: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_107: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_108: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_109: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_110: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_111: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_112: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_113: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_114: Big = Big::default();
let mut t_115: Big = Big::default();
let mut t_116: u8 = 0u8;
let mut t_117: Big = Big::default();
let mut t_118: Big = Big::default();
let mut t_119: u8 = 0u8;
let mut t_120: u8 = 0u8;
let mut t_121: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_122: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_123: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_124: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_125: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_126: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_127: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_128: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_129: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_130: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_131: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_132: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_133: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_134: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_135: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_136: u8 = 0u8;
let mut t_137: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_138: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_139: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_140: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_141: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_142: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut v_143: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_144: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_145: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_146: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_147: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_148: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut r_149: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_150: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_151: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_152: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_153: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_154: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_155: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_156: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_157: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_158: Big = Big::default();
let mut t_159: Big = Big::default();
let mut t_160: u8 = 0u8;
let mut t_161: Big = Big::default();
let mut t_162: Big = Big::default();
let mut t_163: u8 = 0u8;
let mut t_164: u8 = 0u8;
let mut t_165: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_166: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_167: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_168: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_169: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_170: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_171: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_172: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_173: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_174: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_175: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_176: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_177: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_178: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_179: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_180: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_181: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_182: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_183: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_184: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_185: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_186: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
t_1 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
t_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_3 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_4 = Tstrata_kernel_rules_Subject { f_0: t_2, f_1: t_3 };
t_5 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_4);
t_6 = t_5.f_0.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_7 = __f0.clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_9 = t_5.f_1.clone();
t_10 = t_9.f_0.clone();
t_11 = t_10.f_5.clone();
t_12 = t_11.f_2.clone();
t_13 = k_std_map_has_17017063_u(t_8, t_12, a2.clone());
t_14 = ((t_13) ^ (1u8));
if (t_14) != 0 {
t_15 = t_5.f_1.clone();
t_16 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C7) };
t_17 = a2.f_0.clone();
t_18 = __nm_cat(&*(Arc::<str>::from("no role ")), &*(t_17));
t_19 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_15, t_16, t_18);
t_20 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_19)) };
t_21 = t_5.f_1.clone();
r_182 = Tstd_Tuple2_a1f209cb { f_0: t_20, f_1: t_21 };
} else {
t_22 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_23 = k_strata_types_RoleId_eq_72a603d0_u(a2.clone(), t_22);
if (t_23) != 0 {
t_24 = t_5.f_1.clone();
t_25 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_26 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_24, t_25, Arc::<str>::from("everyone already holds public"));
t_27 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_26)) };
t_28 = t_5.f_1.clone();
r_181 = Tstd_Tuple2_a1f209cb { f_0: t_27, f_1: t_28 };
} else {
t_29 = a2.f_0.clone();
t_30 = k_strata_kernel_products_is_staging_role_7ec0bfc5(t_29);
t_31 = ((a3) & (t_30));
if (t_31) != 0 {
t_32 = t_5.f_1.clone();
t_33 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_34 = a2.f_0.clone();
t_35 = __nm_cat(&*(t_34), &*(Arc::<str>::from(" is reserved for a product's staged upgrade and is not assigned")));
t_36 = __nm_cat(&*(Arc::<str>::from("the role ")), &*(t_35));
t_37 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_32, t_33, t_36);
t_38 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_37)) };
t_39 = t_5.f_1.clone();
r_180 = Tstd_Tuple2_a1f209cb { f_0: t_38, f_1: t_39 };
} else {
t_40 = t_5.f_1.clone();
t_41 = Arc::new(Vec::<Tstrata_types_RoleId>::new());
t_42 = { let mut __t = t_41; let __v = a2.clone(); __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
t_43 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_40, t_42);
t_44 = t_43.f_0.clone();
{ let __nm_s = t_44;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_45 = __f0.clone();
if (a3) != 0 {
t_46 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_47 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_48 = t_43.f_1.clone();
t_49 = t_48.f_0.clone();
t_50 = t_49.f_6.clone();
t_51 = k_std_map_get_30473c54_u(t_47, t_50, a1.clone());
{ let __nm_s = t_51;
match &*__nm_s.v {
__nm_Tstd_Option_c3522f9c::C0 => {
r_53 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_52 = __f0.clone();
r_53 = v_52;
}
_ => {
__nm_trap();
}
}
}
r_62 = k_std_set_insert_d807bca6_u(t_46, r_53, a2.clone());
} else {
t_54 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_55 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_56 = t_43.f_1.clone();
t_57 = t_56.f_0.clone();
t_58 = t_57.f_6.clone();
t_59 = k_std_map_get_30473c54_u(t_55, t_58, a1.clone());
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstd_Option_c3522f9c::C0 => {
r_61 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_60 = __f0.clone();
r_61 = v_60;
}
_ => {
__nm_trap();
}
}
}
r_62 = k_std_set_remove_4e204902_u(t_54, r_61, a2.clone());
}
x_63 = r_62;
t_64 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_65 = t_43.f_1.clone();
t_66 = t_65.f_0.clone();
t_67 = t_66.f_6.clone();
x_68 = k_std_map_insert_ab8055dc_u(t_64, t_67, a1.clone(), x_63.clone());
if (a3) != 0 {
r_80 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C0) };
} else {
t_69 = t_43.f_1.clone();
t_70 = t_69.f_0.clone();
t_71 = t_70.f_5.clone();
t_72 = k_strata_kernel_scoped_without_4e02bb34_u(t_71, a1.clone(), a2);
t_73 = t_72.f_1.clone();
if (t_73) != 0 {
t_74 = t_43.f_1.clone();
t_75 = t_74.f_0.clone();
t_76 = t_75.f_5.clone();
t_77 = t_72.f_0.clone();
t_78 = Tstrata_types_TenantSchema { f_21: t_77, ..t_76 };
r_79 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(t_78)) };
} else {
r_79 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C0) };
}
r_80 = r_79;
}
x_81 = r_80;
t_82 = k_std_map_empty_de116854();
t_83 = t_43.f_1.clone();
t_84 = t_83.f_0.clone();
t_85 = t_84.f_5.clone();
x_86 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(t_82, t_85, a1.clone());
if (a3) != 0 {
t_87 = t_43.f_1.clone();
t_88 = t_43.f_1.clone();
t_89 = t_88.f_0.clone();
t_90 = t_89.f_5.clone();
t_91 = k_strata_kernel_transition_require_duties__361bdafa_u(t_87, x_68, t_90);
{ let __nm_s = t_91;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_92 = __f0.clone();
t_93 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
t_94 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_93)) };
t_95 = t_43.f_1.clone();
{ let __nm_s = x_81;
match &*__nm_s.v {
__nm_Tstd_Option_7beab53f::C0 => {
t_96 = t_43.f_1.clone();
t_97 = t_96.f_3.clone();
t_98 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C2(a1.clone(), x_63.clone())) };
r_105 = { let mut __t = t_97; let __v = t_98; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
v_99 = __f0.clone();
t_100 = t_43.f_1.clone();
t_101 = t_100.f_3.clone();
t_102 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C2(a1.clone(), x_63.clone())) };
t_103 = { let mut __t = t_101; let __v = t_102; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
t_104 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_99)) };
r_105 = { let mut __t = t_103; let __v = t_104; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_106 = Tstrata_kernel_transition_Draft { f_3: r_105, ..t_95 };
t_107 = t_43.f_1.clone();
t_108 = t_107.f_4.clone();
t_109 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_110 = k_std_set_union_8cc807ba_u(t_109, x_63.clone(), x_86.clone());
t_111 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(a1.clone(), t_110)) };
t_112 = { let mut __t = t_108; let __v = t_111; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
t_113 = Tstrata_kernel_transition_Draft { f_4: t_112, ..t_106 };
t_114 = k_std_set_size_906a4d9b(x_63);
t_115 = Big::S(0i64);
t_116 = __nm_beq(t_114, t_115);
t_117 = k_std_set_size_906a4d9b(x_86);
t_118 = Big::S(0i64);
t_119 = __nm_beq(t_117, t_118);
t_120 = ((t_116) & (t_119));
if (t_120) != 0 {
t_121 = t_43.f_1.clone();
t_122 = t_121.f_5.clone();
t_123 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C1(a1)) };
r_125 = { let mut __t = t_122; let __v = t_123; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
} else {
t_124 = t_43.f_1.clone();
r_125 = t_124.f_5.clone();
}
t_126 = Tstrata_kernel_transition_Draft { f_5: r_125, ..t_113 };
r_130 = Tstd_Tuple2_a1f209cb { f_0: t_94, f_1: t_126 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_127 = __f0.clone();
t_128 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_127)) };
t_129 = t_43.f_1.clone();
r_130 = Tstd_Tuple2_a1f209cb { f_0: t_128, f_1: t_129 };
}
_ => {
__nm_trap();
}
}
}
r_175 = r_130;
} else {
t_131 = t_43.f_1.clone();
t_132 = t_43.f_1.clone();
t_133 = t_132.f_0.clone();
t_134 = t_133.f_5.clone();
t_135 = k_strata_kernel_transition_require_an_owne_0cfe2d36_u(t_131, x_68, t_134);
{ let __nm_s = t_135;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_136 = __f0.clone();
t_137 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
t_138 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_137)) };
t_139 = t_43.f_1.clone();
{ let __nm_s = x_81;
match &*__nm_s.v {
__nm_Tstd_Option_7beab53f::C0 => {
t_140 = t_43.f_1.clone();
t_141 = t_140.f_3.clone();
t_142 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C2(a1.clone(), x_63.clone())) };
r_149 = { let mut __t = t_141; let __v = t_142; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
v_143 = __f0.clone();
t_144 = t_43.f_1.clone();
t_145 = t_144.f_3.clone();
t_146 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C2(a1.clone(), x_63.clone())) };
t_147 = { let mut __t = t_145; let __v = t_146; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
t_148 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_143)) };
r_149 = { let mut __t = t_147; let __v = t_148; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_150 = Tstrata_kernel_transition_Draft { f_3: r_149, ..t_139 };
t_151 = t_43.f_1.clone();
t_152 = t_151.f_4.clone();
t_153 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_154 = k_std_set_union_8cc807ba_u(t_153, x_63.clone(), x_86.clone());
t_155 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(a1.clone(), t_154)) };
t_156 = { let mut __t = t_152; let __v = t_155; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
t_157 = Tstrata_kernel_transition_Draft { f_4: t_156, ..t_150 };
t_158 = k_std_set_size_906a4d9b(x_63);
t_159 = Big::S(0i64);
t_160 = __nm_beq(t_158, t_159);
t_161 = k_std_set_size_906a4d9b(x_86);
t_162 = Big::S(0i64);
t_163 = __nm_beq(t_161, t_162);
t_164 = ((t_160) & (t_163));
if (t_164) != 0 {
t_165 = t_43.f_1.clone();
t_166 = t_165.f_5.clone();
t_167 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C1(a1)) };
r_169 = { let mut __t = t_166; let __v = t_167; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
} else {
t_168 = t_43.f_1.clone();
r_169 = t_168.f_5.clone();
}
t_170 = Tstrata_kernel_transition_Draft { f_5: r_169, ..t_157 };
r_174 = Tstd_Tuple2_a1f209cb { f_0: t_138, f_1: t_170 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_171 = __f0.clone();
t_172 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_171)) };
t_173 = t_43.f_1.clone();
r_174 = Tstd_Tuple2_a1f209cb { f_0: t_172, f_1: t_173 };
}
_ => {
__nm_trap();
}
}
}
r_175 = r_174;
}
r_179 = r_175;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_176 = __f0.clone();
t_177 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_176)) };
t_178 = t_43.f_1.clone();
r_179 = Tstd_Tuple2_a1f209cb { f_0: t_177, f_1: t_178 };
}
_ => {
__nm_trap();
}
}
}
r_180 = r_179;
}
r_181 = r_180;
}
r_182 = r_181;
}
r_186 = r_182;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_183 = __f0.clone();
t_184 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_183)) };
t_185 = t_5.f_1.clone();
r_186 = Tstd_Tuple2_a1f209cb { f_0: t_184, f_1: t_185 };
}
_ => {
__nm_trap();
}
}
}
return r_186;
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Arc<Vec<Tstrata_types_SchemaChange>>, mut a3: Tstd_Option_5fb31810, mut a4: Tstrata_types_ExistingData, mut a5: Tstrata_kernel_evolution_PinBook) -> Tstd_Tuple3_181949d9 {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_4: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_5: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_6: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_7: u8 = 0u8;
let mut t_8: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_9: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_10: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_11: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_12: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_13: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_14: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_15: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: u64 = 0u64;
let mut t_19: Big = Big::default();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: u64 = 0u64;
let mut t_22: Big = Big::default();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut r_27: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_28: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_29: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_34: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_35: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_36: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_37: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_38: Big = Big::default();
let mut t_39: i64 = 0i64;
let mut t_40: Big = Big::default();
let mut t_41: i64 = 0i64;
let mut t_42: u8 = 0u8;
let mut t_43: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_44: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_45: Big = Big::default();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Big = Big::default();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_52: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_53: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_54: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_55: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_56: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_57: u8 = 0u8;
let mut t_58: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_59: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_60: u8 = 0u8;
let mut t_61: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_62: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_63: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_64: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_65: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_66: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_67: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_68: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_69: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_70: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_71: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_72: u8 = 0u8;
let mut t_73: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut t_76: u8 = 0u8;
let mut t_77: u8 = 0u8;
let mut t_78: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_79: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_80: Tstd_Tuple3_4d7ab815 = Tstd_Tuple3_4d7ab815::__nm_zero();
let mut t_81: Tstrata_types_Result_5b590681 = Tstrata_types_Result_5b590681::__nm_zero();
let mut t_82: Tstrata_types_Result_5b590681 = Tstrata_types_Result_5b590681::__nm_zero();
let mut t_83: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_84: u64 = 0u64;
let mut t_85: u64 = 0u64;
let mut v_87: Tstd_Tuple3_4d7ab815 = Tstd_Tuple3_4d7ab815::__nm_zero();
let mut t_88: u8 = 0u8;
let mut t_89: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_90: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut t_91: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut t_92: u8 = 0u8;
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
let mut v_168: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_169: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_170: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_171: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_172: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_173: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_174: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_175: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_176: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_177: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_178: Arc<str> = Arc::<str>::from("");
let mut v_179: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_180: Arc<str> = Arc::<str>::from("");
let mut v_181: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_182: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_183: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_184: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_185: u8 = 0u8;
let mut t_186: u8 = 0u8;
let mut t_189: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_190: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_191: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_192: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_193: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_195: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>);
let mut t_196: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_197: u64 = 0u64;
let mut t_198: u64 = 0u64;
let mut t_200: Big = Big::default();
let mut t_201: Big = Big::default();
let mut t_202: u8 = 0u8;
let mut t_203: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_204: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_205: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_206: Arc<str> = Arc::<str>::from("");
let mut v_207: Arc<str> = Arc::<str>::from("");
let mut r_208: Arc<str> = Arc::<str>::from("");
let mut t_211: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_212: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_213: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_214: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_215: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_217: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>);
let mut t_218: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_219: u64 = 0u64;
let mut t_220: u64 = 0u64;
let mut t_222: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_223: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: u64 = 0u64;
let mut t_226: u64 = 0u64;
let mut v_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut r_231: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_232: Arc<str> = Arc::<str>::from("");
let mut r_233: Arc<str> = Arc::<str>::from("");
let mut t_234: Arc<str> = Arc::<str>::from("");
let mut t_235: Arc<str> = Arc::<str>::from("");
let mut t_236: Arc<str> = Arc::<str>::from("");
let mut r_237: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_238: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_239: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_240: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_241: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_242: Arc<str> = Arc::<str>::from("");
let mut v_243: Arc<str> = Arc::<str>::from("");
let mut r_244: u8 = 0u8;
let mut t_245: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_246: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_247: Tstd_Tuple3_4d7ab815 = Tstd_Tuple3_4d7ab815::__nm_zero();
let mut v_248: Arc<str> = Arc::<str>::from("");
let mut t_249: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_250: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_251: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_252: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_253: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_254: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_255: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_256: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_257: Tstrata_types_Result_5b590681 = Tstrata_types_Result_5b590681::__nm_zero();
let mut r_258: Tstrata_types_Result_5b590681 = Tstrata_types_Result_5b590681::__nm_zero();
let mut v_259: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_260: Tstrata_types_Result_5b590681 = Tstrata_types_Result_5b590681::__nm_zero();
let mut t_261: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_262: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_263: Tstd_Tuple3_4d7ab815 = Tstd_Tuple3_4d7ab815::__nm_zero();
let mut r_264: Tstrata_types_Result_5b590681 = Tstrata_types_Result_5b590681::__nm_zero();
let mut x_265: Tstrata_types_Result_5b590681 = Tstrata_types_Result_5b590681::__nm_zero();
let mut v_266: Tstd_Tuple3_4d7ab815 = Tstd_Tuple3_4d7ab815::__nm_zero();
let mut t_267: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_268: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_269: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_270: Tstrata_types_Result_7bb33e90 = Tstrata_types_Result_7bb33e90::__nm_zero();
let mut v_271: Tstrata_kernel_transition_Migration = Tstrata_kernel_transition_Migration::__nm_zero();
let mut t_272: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_273: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_274: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_275: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_276: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut t_277: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_278: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_279: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_280: u64 = 0u64;
let mut t_281: u64 = 0u64;
let mut t_283: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_284: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_285: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_287: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>);
let mut t_288: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_289: u64 = 0u64;
let mut t_290: u64 = 0u64;
let mut t_292: Big = Big::default();
let mut t_293: Big = Big::default();
let mut t_294: u8 = 0u8;
let mut t_295: Arc<str> = Arc::<str>::from("");
let mut t_296: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut t_297: Arc<str> = Arc::<str>::from("");
let mut t_298: Arc<str> = Arc::<str>::from("");
let mut t_299: Arc<str> = Arc::<str>::from("");
let mut t_300: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut t_301: Arc<str> = Arc::<str>::from("");
let mut t_302: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_303: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_305: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>);
let mut t_306: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_307: u64 = 0u64;
let mut t_308: u64 = 0u64;
let mut t_310: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_311: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: u64 = 0u64;
let mut t_314: u64 = 0u64;
let mut v_316: Arc<str> = Arc::<str>::from("");
let mut t_317: Arc<str> = Arc::<str>::from("");
let mut t_318: Arc<str> = Arc::<str>::from("");
let mut r_319: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_320: Arc<str> = Arc::<str>::from("");
let mut r_321: Arc<str> = Arc::<str>::from("");
let mut t_322: Arc<str> = Arc::<str>::from("");
let mut t_323: Arc<str> = Arc::<str>::from("");
let mut t_324: Arc<str> = Arc::<str>::from("");
let mut r_325: Arc<str> = Arc::<str>::from("");
let mut t_326: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_327: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_328: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_329: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_330: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_331: u64 = 0u64;
let mut t_332: u64 = 0u64;
let mut t_334: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_335: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_336: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_337: u64 = 0u64;
let mut t_338: u64 = 0u64;
let mut t_340: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_341: Arc<str> = Arc::<str>::from("");
let mut t_342: Arc<str> = Arc::<str>::from("");
let mut t_343: Arc<str> = Arc::<str>::from("");
let mut t_344: Arc<str> = Arc::<str>::from("");
let mut t_345: Arc<str> = Arc::<str>::from("");
let mut t_346: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_347: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_348: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_349: Big = Big::default();
let mut x_350: Big = Big::default();
let mut x_351: Big = Big::default();
let mut t_352: i64 = 0i64;
let mut t_353: i64 = 0i64;
let mut t_354: u8 = 0u8;
let mut r_355: Big = Big::default();
let mut t_356: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_357: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_358: Tstd_Tuple2_676a67dc = Tstd_Tuple2_676a67dc::__nm_zero();
let mut t_359: Tstd_Tuple2_676a67dc = Tstd_Tuple2_676a67dc::__nm_zero();
let mut t_360: Big = Big::default();
let mut t_361: u64 = 0u64;
let mut t_362: u64 = 0u64;
let mut t_364: Big = Big::default();
let mut t_365: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_366: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut t_367: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut t_368: u8 = 0u8;
let mut t_369: Big = Big::default();
let mut t_370: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_371: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_372: Big = Big::default();
let mut t_373: Big = Big::default();
let mut t_374: u8 = 0u8;
let mut t_375: u8 = 0u8;
let mut t_376: u8 = 0u8;
let mut t_377: Big = Big::default();
let mut t_378: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_379: Big = Big::default();
let mut t_380: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_381: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_382: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_383: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_384: Tstrata_kernel_evolution_Verdict = Tstrata_kernel_evolution_Verdict::__nm_zero();
let mut t_385: Big = Big::default();
let mut t_386: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_387: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_388: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_389: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_390: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_391: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_392: u64 = 0u64;
let mut t_393: u64 = 0u64;
let mut t_395: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_396: Big = Big::default();
let mut t_397: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_398: Arc<str> = Arc::<str>::from("");
let mut t_399: Arc<str> = Arc::<str>::from("");
let mut t_400: Arc<str> = Arc::<str>::from("");
let mut t_401: Arc<str> = Arc::<str>::from("");
let mut t_402: Arc<str> = Arc::<str>::from("");
let mut t_403: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_404: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_405: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_406: Arc<str> = Arc::<str>::from("");
let mut t_407: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut t_408: Big = Big::default();
let mut t_409: Big = Big::default();
let mut t_410: u8 = 0u8;
let mut t_411: u8 = 0u8;
let mut t_412: Big = Big::default();
let mut t_413: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_414: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_415: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_416: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_417: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_418: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_419: u64 = 0u64;
let mut t_420: u64 = 0u64;
let mut t_422: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_423: Big = Big::default();
let mut t_424: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_425: Arc<str> = Arc::<str>::from("");
let mut t_426: Arc<str> = Arc::<str>::from("");
let mut t_427: Arc<str> = Arc::<str>::from("");
let mut t_428: Arc<str> = Arc::<str>::from("");
let mut t_429: Arc<str> = Arc::<str>::from("");
let mut t_430: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_431: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_432: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_433: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_434: Big = Big::default();
let mut t_435: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_436: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_437: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_438: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_439: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_440: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_441: u64 = 0u64;
let mut t_442: u64 = 0u64;
let mut t_444: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_445: Big = Big::default();
let mut t_446: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_447: Arc<str> = Arc::<str>::from("");
let mut t_448: Arc<str> = Arc::<str>::from("");
let mut t_449: Arc<str> = Arc::<str>::from("");
let mut t_450: Arc<str> = Arc::<str>::from("");
let mut t_451: Arc<str> = Arc::<str>::from("");
let mut t_452: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_453: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_454: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_455: Big = Big::default();
let mut t_456: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_457: Arc<str> = Arc::<str>::from("");
let mut t_458: Big = Big::default();
let mut t_459: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_460: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_461: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_463: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>);
let mut t_464: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_465: u64 = 0u64;
let mut t_466: u64 = 0u64;
let mut t_468: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_469: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_470: Arc<str> = Arc::<str>::from("");
let mut t_471: u64 = 0u64;
let mut t_472: u64 = 0u64;
let mut v_474: Arc<str> = Arc::<str>::from("");
let mut t_475: Arc<str> = Arc::<str>::from("");
let mut t_476: Arc<str> = Arc::<str>::from("");
let mut r_477: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_478: Arc<str> = Arc::<str>::from("");
let mut r_479: Arc<str> = Arc::<str>::from("");
let mut t_480: Arc<str> = Arc::<str>::from("");
let mut t_481: Arc<str> = Arc::<str>::from("");
let mut t_482: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_483: Tstd_Tuple2_676a67dc = Tstd_Tuple2_676a67dc::__nm_zero();
let mut r_484: Tstd_Tuple2_676a67dc = Tstd_Tuple2_676a67dc::__nm_zero();
let mut t_485: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_486: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_487: Tstd_Tuple2_676a67dc = Tstd_Tuple2_676a67dc::__nm_zero();
let mut t_488: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_489: Big = Big::default();
let mut t_490: Big = Big::default();
let mut t_491: u8 = 0u8;
let mut t_492: u8 = 0u8;
let mut t_493: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_494: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_495: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_496: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_497: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_498: Arc<str> = Arc::<str>::from("");
let mut t_499: u64 = 0u64;
let mut t_500: u64 = 0u64;
let mut v_502: Arc<str> = Arc::<str>::from("");
let mut t_503: Arc<str> = Arc::<str>::from("");
let mut t_504: Arc<str> = Arc::<str>::from("");
let mut r_505: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_506: Arc<str> = Arc::<str>::from("");
let mut r_507: Arc<str> = Arc::<str>::from("");
let mut t_508: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_509: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_510: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_511: Big = Big::default();
let mut x_512: Big = Big::default();
let mut x_513: Big = Big::default();
let mut t_514: i64 = 0i64;
let mut t_515: i64 = 0i64;
let mut t_516: u8 = 0u8;
let mut r_517: Big = Big::default();
let mut t_518: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_519: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_520: Tstrata_types_Result_d1342142 = Tstrata_types_Result_d1342142::__nm_zero();
let mut t_521: Tstrata_types_Result_d1342142 = Tstrata_types_Result_d1342142::__nm_zero();
let mut t_522: Big = Big::default();
let mut t_523: u64 = 0u64;
let mut t_524: u64 = 0u64;
let mut v_526: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_527: Big = Big::default();
let mut t_528: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_529: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_530: Arc<str> = Arc::<str>::from("");
let mut v_531: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_532: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_533: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_534: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_535: Arc<str> = Arc::<str>::from("");
let mut v_536: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_537: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_538: u8 = 0u8;
let mut v_539: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_540: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_541: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_542: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_543: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_544: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_545: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_546: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_547: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_548: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_549: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_550: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_551: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_552: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_553: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_554: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_555: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_556: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_557: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_558: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_559: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_560: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_561: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_562: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_563: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_564: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_565: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_566: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_567: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_568: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_569: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_570: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_571: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_572: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_573: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_574: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_575: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_576: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_577: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_578: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_579: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_580: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_581: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_582: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_583: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_584: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_585: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_586: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_587: u8 = 0u8;
let mut v_588: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_589: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_590: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_591: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_592: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_593: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_594: Arc<str> = Arc::<str>::from("");
let mut v_595: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_596: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_597: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_598: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_599: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_600: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_601: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_602: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_603: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_604: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_605: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_606: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_607: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_608: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_609: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_610: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_611: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_612: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_613: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_614: Big = Big::default();
let mut t_615: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_616: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut t_617: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut t_618: u8 = 0u8;
let mut t_619: Big = Big::default();
let mut t_620: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_621: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_622: Big = Big::default();
let mut t_623: Big = Big::default();
let mut t_624: u8 = 0u8;
let mut t_625: u8 = 0u8;
let mut t_626: u8 = 0u8;
let mut t_627: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_628: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_631: Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Value> = (Arc::new(|_p0: Tstrata_types_Record| -> Tstrata_types_Value { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Value>);
let mut t_632: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_633: u64 = 0u64;
let mut t_634: u64 = 0u64;
let mut t_636: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_637: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_638: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_639: u8 = 0u8;
let mut t_640: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_641: Big = Big::default();
let mut t_642: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_643: Arc<str> = Arc::<str>::from("");
let mut t_644: Arc<str> = Arc::<str>::from("");
let mut t_645: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_646: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_647: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_648: Arc<str> = Arc::<str>::from("");
let mut t_649: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_650: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_651: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_652: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_653: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_654: Big = Big::default();
let mut t_655: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_656: Arc<str> = Arc::<str>::from("");
let mut t_657: Arc<str> = Arc::<str>::from("");
let mut t_658: Arc<str> = Arc::<str>::from("");
let mut t_659: Arc<str> = Arc::<str>::from("");
let mut t_660: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_661: Tstrata_types_Result_d1342142 = Tstrata_types_Result_d1342142::__nm_zero();
let mut v_662: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_663: Tstrata_types_Result_d1342142 = Tstrata_types_Result_d1342142::__nm_zero();
let mut r_664: Tstrata_types_Result_d1342142 = Tstrata_types_Result_d1342142::__nm_zero();
let mut v_665: Arc<str> = Arc::<str>::from("");
let mut v_666: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_667: Arc<str> = Arc::<str>::from("");
let mut v_668: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_669: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_670: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_671: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_672: Tstrata_types_Result_d1342142 = Tstrata_types_Result_d1342142::__nm_zero();
let mut v_673: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_674: Tstrata_types_Result_d1342142 = Tstrata_types_Result_d1342142::__nm_zero();
let mut v_675: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_676: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut t_677: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_678: Tstrata_types_Result_7e8a13cb = Tstrata_types_Result_7e8a13cb::__nm_zero();
let mut v_679: Tstrata_kernel_settings_SchemaEffects = Tstrata_kernel_settings_SchemaEffects::__nm_zero();
let mut t_680: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_681: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_683: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Check> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Check { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Check>);
let mut t_684: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_685: u64 = 0u64;
let mut t_686: u64 = 0u64;
let mut t_688: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_689: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_690: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_691: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_692: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_693: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_694: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_695: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_696: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_697: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_698: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_699: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_700: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_701: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_705: Arc<dyn Fn(Tstrata_kernel_transition_Violation) -> Tstd_Tuple2_da862ef4> = (Arc::new(|_p0: Tstrata_kernel_transition_Violation| -> Tstd_Tuple2_da862ef4 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_transition_Violation) -> Tstd_Tuple2_da862ef4>);
let mut t_706: Arc<Vec<Tstd_Tuple2_da862ef4>> = Arc::new(Vec::new());
let mut t_707: u64 = 0u64;
let mut t_708: u64 = 0u64;
let mut x_710: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut x_711: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut t_712: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_713: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_714: Tstrata_kernel_transition_Violation = Tstrata_kernel_transition_Violation::__nm_zero();
let mut t_715: u64 = 0u64;
let mut t_716: u64 = 0u64;
let mut t_718: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_719: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_720: Arc<str> = Arc::<str>::from("");
let mut t_721: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_722: u64 = 0u64;
let mut t_723: Big = Big::default();
let mut t_724: Arc<str> = Arc::<str>::from("");
let mut t_725: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_726: Arc<str> = Arc::<str>::from("");
let mut t_727: Arc<str> = Arc::<str>::from("");
let mut t_728: Arc<str> = Arc::<str>::from("");
let mut t_729: Arc<str> = Arc::<str>::from("");
let mut t_730: Arc<str> = Arc::<str>::from("");
let mut t_731: Arc<str> = Arc::<str>::from("");
let mut t_732: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_733: Arc<str> = Arc::<str>::from("");
let mut t_734: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_735: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_736: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_737: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut t_738: u8 = 0u8;
let mut t_739: Big = Big::default();
let mut t_740: Big = Big::default();
let mut t_741: u8 = 0u8;
let mut t_742: u8 = 0u8;
let mut t_743: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_744: Big = Big::default();
let mut t_745: Arc<str> = Arc::<str>::from("");
let mut t_746: Arc<str> = Arc::<str>::from("");
let mut t_747: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_748: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_749: Tstrata_types_Result_761ff79a = Tstrata_types_Result_761ff79a::__nm_zero();
let mut v_750: Tstrata_types_Result_05666df5 = Tstrata_types_Result_05666df5::__nm_zero();
let mut v_751: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_752: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_753: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_754: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_755: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_756: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_757: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_758: u8 = 0u8;
let mut t_759: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_760: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_761: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_762: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_763: u8 = 0u8;
let mut t_764: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_765: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_766: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_767: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_768: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_769: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_770: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_771: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_772: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_773: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_774: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_775: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_776: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_777: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_778: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_779: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_780: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_781: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_782: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_783: Big = Big::default();
let mut t_784: u64 = 0u64;
let mut t_785: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_786: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_787: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_788: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_789: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_790: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_791: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_792: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_793: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_794: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_795: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_796: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_797: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_798: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_799: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_800: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_801: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_802: Big = Big::default();
let mut t_803: u64 = 0u64;
let mut t_804: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_805: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_806: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_807: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_808: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_809: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_810: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_811: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_812: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_813: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_814: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_815: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_816: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_817: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_818: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_819: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_820: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_821: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_822: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_823: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_824: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_825: Big = Big::default();
let mut t_826: u64 = 0u64;
let mut t_827: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_828: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_829: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_830: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_831: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_832: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_833: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_834: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_835: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_836: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_837: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_838: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_839: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_840: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_841: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_842: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_843: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_844: Big = Big::default();
let mut t_845: u64 = 0u64;
let mut t_846: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_847: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_848: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_849: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_850: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_851: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_852: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_853: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_854: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_855: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_856: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_857: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_858: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_859: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_860: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_861: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_862: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_863: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_864: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_865: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_866: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_867: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_868: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_869: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_870: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_871: Big = Big::default();
let mut t_872: u64 = 0u64;
let mut t_873: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_874: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_875: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_876: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_877: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_878: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_879: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_880: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_881: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_882: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_883: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_884: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_885: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_886: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_887: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_888: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_889: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_890: Big = Big::default();
let mut t_891: u64 = 0u64;
let mut t_892: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_893: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_894: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_895: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_896: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_897: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_898: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_899: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_900: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_901: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_902: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_903: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_904: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_905: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_906: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_907: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_908: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_909: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_910: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_911: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_912: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_913: Big = Big::default();
let mut t_914: u64 = 0u64;
let mut t_915: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_916: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_917: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_918: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_919: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_920: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_921: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_922: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_923: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_924: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_925: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_926: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_927: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_928: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_929: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_930: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_931: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_932: Big = Big::default();
let mut t_933: u64 = 0u64;
let mut t_934: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_935: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_936: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_937: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_938: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_939: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_940: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_941: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_942: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_943: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_944: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_945: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_946: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_947: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_948: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_949: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_950: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut t_951: u64 = 0u64;
let mut t_952: u64 = 0u64;
let mut t_954: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_955: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_956: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_957: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_958: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_959: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_960: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_961: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_962: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_963: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_964: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_965: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_966: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_967: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut t_968: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_969: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_970: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_971: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_972: u64 = 0u64;
let mut t_973: u64 = 0u64;
let mut t_975: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_976: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_977: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_978: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_979: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_980: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_981: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_982: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_983: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_984: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_985: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_986: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_987: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_988: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_989: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut v_990: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_991: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_992: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_993: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_994: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_995: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_996: Arc<str> = Arc::<str>::from("");
let mut t_997: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_998: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_999: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_1000: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_1001: Arc<str> = Arc::<str>::from("");
let mut t_1002: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1003: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1004: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_1005: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_1006: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1007: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_1008: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut r_1009: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_1010: Arc<str> = Arc::<str>::from("");
let mut t_1011: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1012: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1013: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_1014: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_1015: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1016: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_1017: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_1018: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut r_1019: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_1020: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1021: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_1022: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_1023: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_1024: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_1025: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1026: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_1027: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_1028: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_1029: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1030: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_1031: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_1032: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1033: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_1034: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_1035: Arc<str> = Arc::<str>::from("");
let mut t_1036: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_1037: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1038: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1039: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_1040: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_1041: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_1042: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1043: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_1044: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_1045: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_1046: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1047: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_1048: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_1049: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut r_1050: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut r_1051: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_1052: Arc<str> = Arc::<str>::from("");
let mut t_1053: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_1054: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1055: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1056: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_1057: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_1058: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_1059: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1060: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_1061: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_1062: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
t_1 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C2) };
t_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_3 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_4 = Tstrata_kernel_rules_Subject { f_0: t_2, f_1: t_3 };
t_5 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_4);
t_6 = t_5.f_0.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_7 = __f0.clone();
t_8 = t_5.f_1.clone();
t_9 = t_8.f_1.clone();
x_10 = k_strata_kernel_triggers_stamp_definitions_4124b3b0_u(a2, t_9);
t_11 = t_5.f_1.clone();
t_12 = t_11.f_0.clone();
t_13 = t_12.f_5.clone();
x_14 = t_13.f_0.clone();
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstd_Option_5fb31810::C0 => {
r_28 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_5fb31810::C1(__f0) => {
v_15 = __f0.clone();
t_16 = k_strata_types_SchemaVersion_eq_e65f4111_u(v_15.clone(), x_14.clone());
t_17 = ((t_16) ^ (1u8));
if (t_17) != 0 {
t_18 = x_14.f_0.clone();
t_19 = __nm_bofu(((t_18) as u128));
t_20 = __nm_bdec(t_19);
t_21 = v_15.f_0.clone();
t_22 = __nm_bofu(((t_21) as u128));
t_23 = __nm_bdec(t_22);
t_24 = __nm_cat(&*(Arc::<str>::from(", expected ")), &*(t_23));
t_25 = __nm_cat(&*(t_20), &*(t_24));
t_26 = __nm_cat(&*(Arc::<str>::from("schema is at version ")), &*(t_25));
r_27 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_26)) };
} else {
r_27 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_28 = r_27;
}
_ => {
__nm_trap();
}
}
}
x_29 = r_28;
{ let __nm_s = x_29;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_30 = __nm_bofu((((x_10.len() as u64)) as u128));
t_31 = Big::S(0i64);
t_32 = k_std_eq_int_724c01e3_u(t_30, t_31);
if (t_32) != 0 {
t_33 = t_5.f_1.clone();
t_34 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_35 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_33, t_34, Arc::<str>::from("no changes given"));
t_36 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_35)) };
t_37 = t_5.f_1.clone();
r_1051 = Tstd_Tuple3_181949d9 { f_0: t_36, f_1: t_37, f_2: a5 };
} else {
t_38 = __nm_bofu((((x_10.len() as u64)) as u128));
if (((__nm_blt(t_38.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_38.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_39 = ((__nm_btos(t_38)) as i64);
t_40 = k_strata_kernel_limits_MAX_SCHEMA_CHANGES_7b96acc7(0u8);
if (((__nm_blt(t_40.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_40.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_41 = ((__nm_btos(t_40)) as i64);
t_42 = (((t_39) > (t_41)) as u8);
if (t_42) != 0 {
t_43 = t_5.f_1.clone();
t_44 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_45 = __nm_bofu((((x_10.len() as u64)) as u128));
t_46 = __nm_bdec(t_45);
t_47 = k_strata_kernel_limits_MAX_SCHEMA_CHANGES_7b96acc7(0u8);
t_48 = __nm_bdec(t_47);
t_49 = __nm_cat(&*(Arc::<str>::from(" changes in one schema change is more than the maximum of ")), &*(t_48));
t_50 = __nm_cat(&*(t_46), &*(t_49));
t_51 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_43, t_44, t_50);
t_52 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_51)) };
t_53 = t_5.f_1.clone();
r_1050 = Tstd_Tuple3_181949d9 { f_0: t_52, f_1: t_53, f_2: a5 };
} else {
t_54 = t_5.f_1.clone();
t_55 = k_strata_kernel_transition_require_definit_0f9684e2_u(t_54, x_10.clone());
t_56 = t_55.f_0.clone();
{ let __nm_s = t_56;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_57 = __f0.clone();
t_58 = t_55.f_1.clone();
t_59 = k_strata_kernel_transition_require_owner_r_6df2385b_u(t_58, x_10.clone());
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_60 = __f0.clone();
t_61 = t_55.f_1.clone();
t_62 = t_61.f_0.clone();
t_63 = t_62.f_5.clone();
t_64 = k_strata_kernel_products_foreign_change_01e81e35_u(t_63, x_10.clone());
{ let __nm_s = t_64;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_65 = t_55.f_1.clone();
t_66 = t_65.f_6.clone();
t_67 = k_strata_kernel_ledger_check_removals_83422f78_u(a1.clone(), x_10.clone(), t_66);
t_68 = t_55.f_1.clone();
t_69 = t_67.f_1.clone();
x_70 = Tstrata_kernel_transition_Draft { f_6: t_69, ..t_68 };
t_71 = t_67.f_0.clone();
{ let __nm_s = t_71;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_72 = __f0.clone();
t_73 = a5.f_1.clone();
t_74 = k_std_map_size_4fa37540(t_73);
t_75 = Big::S(0i64);
t_76 = k_std_eq_int_724c01e3_u(t_74, t_75);
t_77 = ((t_76) ^ (1u8));
if (t_77) != 0 {
t_78 = x_70.f_0.clone();
t_79 = t_78.f_5.clone();
t_80 = Tstd_Tuple3_4d7ab815 { f_0: 0u8, f_1: t_79, f_2: x_70.clone() };
t_81 = Tstrata_types_Result_5b590681 { v: Arc::new(__nm_Tstrata_types_Result_5b590681::C0(t_80)) };
t_82 = t_81;
t_84 = 0u64;
t_85 = (x_10.len() as u64);
'l_L_86: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_84) >= (t_85)) as u8)) != 0 {
break 'l_L_86;
} else {
}
t_83 = x_10[__nm_ix(t_84)].clone();
{ let __nm_s = t_82.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_5b590681::C0(__f0) => {
v_87 = __f0.clone();
t_88 = v_87.f_0.clone();
if (t_88) != 0 {
r_258 = t_82;
} else {
t_89 = v_87.f_1.clone();
t_90 = k_strata_kernel_dependencies_classify_e5e4b57f_u(t_83.clone(), t_89);
t_91 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
t_92 = k_strata_kernel_dependencies_ChangeClass_e_2838fd95_u(t_90, t_91);
{ let __nm_s = t_83.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_93 = __f0.clone();
v_94 = __f1.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
v_99 = __f2.clone();
v_100 = __f3.clone();
v_101 = __f4.clone();
v_102 = __f5.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_105 = __f0.clone();
v_106 = __f1.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_107 = __f0.clone();
v_108 = __f1.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_109 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_110 = __f0.clone();
v_111 = __f1.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_112 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_113 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_114 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_115 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_116 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_117 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_118 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_119 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_120 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_121 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_122 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_123 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_124 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_125 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_126 = __f0.clone();
v_127 = __f1.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_128 = __f0.clone();
v_129 = __f1.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_130 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_131 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_132 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_133 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_134 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_135 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_136 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_137 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_138 = __f0.clone();
v_139 = __f1.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_140 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_143 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_144 = __f0.clone();
v_145 = __f1.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_146 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_147 = __f0.clone();
v_148 = __f1.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_149 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_150 = __f0.clone();
v_151 = __f1.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_152 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_153 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_154 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_155 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_156 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_157 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_158 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_159 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_160 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_161 = __f0.clone();
v_162 = __f1.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_163 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_164 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_165 = __f0.clone();
v_166 = __f1.clone();
v_167 = __f2.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_168 = __f0.clone();
v_169 = __f1.clone();
v_170 = __f2.clone();
v_171 = __f3.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_172 = __f0.clone();
v_173 = __f1.clone();
v_174 = __f2.clone();
v_175 = __f3.clone();
v_176 = __f4.clone();
v_177 = __f5.clone();
r_185 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_178 = __f0.clone();
v_179 = __f1.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_180 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_181 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_182 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_183 = __f0.clone();
r_185 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_184 = __f0.clone();
r_185 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_186 = ((t_92) & (r_185));
if (t_186) != 0 {
t_189 = { let __c0 = a5.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_transition_change_schema_546d09e2_u_l_187(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_190 = v_87.f_1.clone();
t_191 = k_strata_kernel_dependencies_impact_d8f7b008_u(t_83.clone(), t_190);
t_192 = k_std_set_elements_1e0e2f82(t_191);
t_193 = k_std_array_filter_c2822460_u(t_189, t_192);
t_195 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { k_strata_kernel_transition_change_schema_546d09e2_u_l_194(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>) };
t_196 = Arc::new(Vec::<Arc<str>>::new());
t_197 = 0u64;
t_198 = (t_193.len() as u64);
'l_L_199: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_197) >= (t_198)) as u8)) != 0 {
break 'l_L_199;
} else {
}
{ let __v = (&*(t_195.clone()))(t_193[__nm_ix(t_197)].clone()); __nm_push("strata.kernel.transition.change_schema", &mut t_196, __v); }
t_197 = (t_197).wrapping_add(1u64);
}
t_200 = __nm_bofu((((t_196.len() as u64)) as u128));
t_201 = Big::S(0i64);
t_202 = k_std_eq_int_724c01e3_u(t_200, t_201);
if (t_202) != 0 {
r_237 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
} else {
t_203 = v_87.f_1.clone();
t_204 = k_strata_kernel_transition_apply_change_fec3a354_u(t_203, t_83.clone());
t_205 = t_204.f_0.clone();
{ let __nm_s = t_205;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_206 = __f0.clone();
r_208 = v_206;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_207 = __f0.clone();
r_208 = Arc::<str>::from("");
}
_ => {
__nm_trap();
}
}
}
t_211 = { let __c0 = a5.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_transition_change_schema_546d09e2_u_l_209(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_212 = v_87.f_1.clone();
t_213 = k_strata_kernel_dependencies_impact_d8f7b008_u(t_83.clone(), t_212);
t_214 = k_std_set_elements_1e0e2f82(t_213);
t_215 = k_std_array_filter_c2822460_u(t_211, t_214);
t_217 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { k_strata_kernel_transition_change_schema_546d09e2_u_l_216(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>) };
t_218 = Arc::new(Vec::<Arc<str>>::new());
t_219 = 0u64;
t_220 = (t_215.len() as u64);
'l_L_221: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_219) >= (t_220)) as u8)) != 0 {
break 'l_L_221;
} else {
}
{ let __v = (&*(t_217.clone()))(t_215[__nm_ix(t_219)].clone()); __nm_push("strata.kernel.transition.change_schema", &mut t_218, __v); }
t_219 = (t_219).wrapping_add(1u64);
}
t_222 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_223 = t_222;
t_225 = 0u64;
t_226 = (t_218.len() as u64);
'l_L_227: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_225) >= (t_226)) as u8)) != 0 {
break 'l_L_227;
} else {
}
t_224 = t_218[__nm_ix(t_225)].clone();
{ let __nm_s = t_223;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_231 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_224)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_228 = __f0.clone();
t_229 = __nm_cat(&*(Arc::<str>::from(", ")), &*(t_224));
t_230 = __nm_cat(&*(v_228), &*(t_229));
r_231 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_230)) };
}
_ => {
__nm_trap();
}
}
}
t_223 = r_231;
t_225 = (t_225).wrapping_add(1u64);
}
{ let __nm_s = t_223;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_233 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_232 = __f0.clone();
r_233 = v_232;
}
_ => {
__nm_trap();
}
}
}
t_234 = __nm_cat(&*(r_233), &*(Arc::<str>::from(" end (MIG-599)")));
t_235 = __nm_cat(&*(Arc::<str>::from(" has no left inverse (MIG-557), so it is not projected and waits until the pins of ")), &*(t_234));
t_236 = __nm_cat(&*(r_208), &*(t_235));
r_237 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_236)) };
}
r_238 = r_237;
} else {
r_238 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
{ let __nm_s = r_238;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_239 = v_87.f_1.clone();
t_240 = k_strata_kernel_transition_apply_change_fec3a354_u(t_239, t_83);
t_241 = t_240.f_0.clone();
{ let __nm_s = t_241;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_242 = __f0.clone();
r_244 = 0u8;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_243 = __f0.clone();
r_244 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_245 = t_240.f_1.clone();
t_246 = v_87.f_2.clone();
t_247 = Tstd_Tuple3_4d7ab815 { f_0: r_244, f_1: t_245, f_2: t_246 };
r_257 = Tstrata_types_Result_5b590681 { v: Arc::new(__nm_Tstrata_types_Result_5b590681::C0(t_247)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_248 = __f0.clone();
t_249 = v_87.f_2.clone();
t_250 = v_87.f_2.clone();
t_251 = t_250.f_6.clone();
t_252 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("schema:pin"), v_248.clone());
t_253 = { let mut __t = t_251; let __v = t_252; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_254 = Tstrata_kernel_transition_Draft { f_6: t_253, ..t_249 };
t_255 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
t_256 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_254, t_255, v_248);
r_257 = Tstrata_types_Result_5b590681 { v: Arc::new(__nm_Tstrata_types_Result_5b590681::C1(t_256)) };
}
_ => {
__nm_trap();
}
}
}
r_258 = r_257;
}
r_260 = r_258;
}
__nm_Tstrata_types_Result_5b590681::C1(__f0) => {
v_259 = __f0.clone();
r_260 = Tstrata_types_Result_5b590681 { v: Arc::new(__nm_Tstrata_types_Result_5b590681::C1(v_259)) };
}
_ => {
__nm_trap();
}
}
}
t_82 = r_260;
t_84 = (t_84).wrapping_add(1u64);
}
r_264 = t_82;
} else {
t_261 = x_70.f_0.clone();
t_262 = t_261.f_5.clone();
t_263 = Tstd_Tuple3_4d7ab815 { f_0: 0u8, f_1: t_262, f_2: x_70.clone() };
r_264 = Tstrata_types_Result_5b590681 { v: Arc::new(__nm_Tstrata_types_Result_5b590681::C0(t_263)) };
}
x_265 = r_264;
{ let __nm_s = x_265;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5b590681::C0(__f0) => {
v_266 = __f0.clone();
t_267 = v_266.f_2.clone();
t_268 = t_267.f_1.clone();
t_269 = t_268.f_3.clone();
t_270 = k_strata_kernel_transition_plan_migration_8c767184_u(a1.clone(), x_10.clone(), t_269);
{ let __nm_s = t_270;
match &*__nm_s.v {
__nm_Tstrata_types_Result_7bb33e90::C0(__f0) => {
v_271 = __f0.clone();
t_272 = v_266.f_2.clone();
t_273 = t_272.f_0.clone();
t_274 = t_273.f_5.clone();
t_275 = v_271.f_0.clone();
x_276 = k_strata_kernel_transition_assess_changes_d7975aed_u(t_274, x_10.clone(), t_275);
t_277 = v_266.f_2.clone();
t_278 = t_277;
t_280 = 0u64;
t_281 = (x_276.len() as u64);
'l_L_282: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_280) >= (t_281)) as u8)) != 0 {
break 'l_L_282;
} else {
}
t_279 = x_276[__nm_ix(t_280)].clone();
t_283 = t_278.f_6.clone();
t_284 = t_279.f_4.clone();
t_285 = k_std_set_elements_1e0e2f82(t_284);
t_287 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { k_strata_kernel_transition_change_schema_546d09e2_u_l_286(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>) };
t_288 = Arc::new(Vec::<Arc<str>>::new());
t_289 = 0u64;
t_290 = (t_285.len() as u64);
'l_L_291: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_289) >= (t_290)) as u8)) != 0 {
break 'l_L_291;
} else {
}
{ let __v = (&*(t_287.clone()))(t_285[__nm_ix(t_289)].clone()); __nm_push("strata.kernel.transition.change_schema", &mut t_288, __v); }
t_289 = (t_289).wrapping_add(1u64);
}
t_292 = __nm_bofu((((t_288.len() as u64)) as u128));
t_293 = Big::S(0i64);
t_294 = k_std_eq_int_724c01e3_u(t_292, t_293);
if (t_294) != 0 {
t_295 = t_279.f_2.clone();
t_296 = t_279.f_3.clone();
t_297 = k_strata_kernel_dependencies_ChangeClass_n_6e857d2e(t_296);
t_298 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_297));
r_325 = __nm_cat(&*(t_295), &*(t_298));
} else {
t_299 = t_279.f_2.clone();
t_300 = t_279.f_3.clone();
t_301 = k_strata_kernel_dependencies_ChangeClass_n_6e857d2e(t_300);
t_302 = t_279.f_4.clone();
t_303 = k_std_set_elements_1e0e2f82(t_302);
t_305 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { k_strata_kernel_transition_change_schema_546d09e2_u_l_304(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>) };
t_306 = Arc::new(Vec::<Arc<str>>::new());
t_307 = 0u64;
t_308 = (t_303.len() as u64);
'l_L_309: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_307) >= (t_308)) as u8)) != 0 {
break 'l_L_309;
} else {
}
{ let __v = (&*(t_305.clone()))(t_303[__nm_ix(t_307)].clone()); __nm_push("strata.kernel.transition.change_schema", &mut t_306, __v); }
t_307 = (t_307).wrapping_add(1u64);
}
t_310 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_311 = t_310;
t_313 = 0u64;
t_314 = (t_306.len() as u64);
'l_L_315: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_313) >= (t_314)) as u8)) != 0 {
break 'l_L_315;
} else {
}
t_312 = t_306[__nm_ix(t_313)].clone();
{ let __nm_s = t_311;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_319 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_312)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_316 = __f0.clone();
t_317 = __nm_cat(&*(Arc::<str>::from(", ")), &*(t_312));
t_318 = __nm_cat(&*(v_316), &*(t_317));
r_319 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_318)) };
}
_ => {
__nm_trap();
}
}
}
t_311 = r_319;
t_313 = (t_313).wrapping_add(1u64);
}
{ let __nm_s = t_311;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_321 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_320 = __f0.clone();
r_321 = v_320;
}
_ => {
__nm_trap();
}
}
}
t_322 = __nm_cat(&*(Arc::<str>::from(", reaches ")), &*(r_321));
t_323 = __nm_cat(&*(t_301), &*(t_322));
t_324 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_323));
r_325 = __nm_cat(&*(t_299), &*(t_324));
}
t_326 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("schema:class"), r_325);
t_327 = { let mut __t = t_283; let __v = t_326; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_278 = Tstrata_kernel_transition_Draft { f_6: t_327, ..t_278 };
t_280 = (t_280).wrapping_add(1u64);
}
x_328 = t_278;
t_329 = x_328;
t_331 = 0u64;
t_332 = (x_276.len() as u64);
'l_L_333: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_331) >= (t_332)) as u8)) != 0 {
break 'l_L_333;
} else {
}
t_330 = x_276[__nm_ix(t_331)].clone();
t_334 = t_330.f_1.clone();
t_335 = t_329;
t_337 = 0u64;
t_338 = (t_334.len() as u64);
'l_L_339: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_337) >= (t_338)) as u8)) != 0 {
break 'l_L_339;
} else {
}
t_336 = t_334[__nm_ix(t_337)].clone();
t_340 = t_335.f_6.clone();
t_341 = t_330.f_2.clone();
t_342 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_336);
t_343 = __nm_cat(&*(t_342), &*(Arc::<str>::from(" rewritten")));
t_344 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_343));
t_345 = __nm_cat(&*(t_341), &*(t_344));
t_346 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("schema:rewrite"), t_345);
t_347 = { let mut __t = t_340; let __v = t_346; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_335 = Tstrata_kernel_transition_Draft { f_6: t_347, ..t_335 };
t_337 = (t_337).wrapping_add(1u64);
}
t_329 = t_335;
t_331 = (t_331).wrapping_add(1u64);
}
x_348 = t_329;
t_349 = Big::S(0i64);
x_350 = __nm_bofu((((x_10.len() as u64)) as u128));
x_351 = __nm_bofu((((x_276.len() as u64)) as u128));
if (((__nm_blt(x_350.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_350.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_352 = ((__nm_btos(x_350.clone())) as i64);
if (((__nm_blt(x_351.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_351.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_353 = ((__nm_btos(x_351.clone())) as i64);
t_354 = (((t_352) < (t_353)) as u8);
if (t_354) != 0 {
r_355 = x_350;
} else {
r_355 = x_351;
}
t_356 = k_std_array_range_b5e8a0dd_u(t_349, r_355);
t_357 = Arc::new(Vec::<Arc<str>>::new());
t_358 = Tstd_Tuple2_676a67dc { f_0: x_348, f_1: t_357 };
t_359 = t_358;
t_361 = 0u64;
t_362 = (t_356.len() as u64);
'l_L_363: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_361) >= (t_362)) as u8)) != 0 {
break 'l_L_363;
} else {
}
t_360 = t_356[__nm_ix(t_361)].clone();
t_364 = __nm_bofu((((x_276.len() as u64)) as u128));
if (((__nm_blt(t_360.clone(), Big::S(0i64))) | (__nm_ble(t_364, t_360.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_365 = x_276[__nm_ix(((__nm_btos(t_360.clone())) as u64))].clone();
t_366 = t_365.f_3.clone();
t_367 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
t_368 = k_strata_kernel_dependencies_ChangeClass_e_2838fd95_u(t_366, t_367);
t_369 = __nm_bofu((((x_276.len() as u64)) as u128));
if (((__nm_blt(t_360.clone(), Big::S(0i64))) | (__nm_ble(t_369, t_360.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_370 = x_276[__nm_ix(((__nm_btos(t_360.clone())) as u64))].clone();
t_371 = t_370.f_4.clone();
t_372 = k_std_set_size_103f45ab(t_371);
t_373 = Big::S(0i64);
t_374 = k_std_eq_int_724c01e3_u(t_372, t_373);
t_375 = ((t_374) ^ (1u8));
t_376 = ((t_368) & (t_375));
if (t_376) != 0 {
t_377 = __nm_bofu((((x_10.len() as u64)) as u128));
if (((__nm_blt(t_360.clone(), Big::S(0i64))) | (__nm_ble(t_377, t_360.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_378 = x_10[__nm_ix(((__nm_btos(t_360.clone())) as u64))].clone();
t_379 = __nm_bofu((((x_276.len() as u64)) as u128));
if (((__nm_blt(t_360.clone(), Big::S(0i64))) | (__nm_ble(t_379, t_360.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_380 = x_276[__nm_ix(((__nm_btos(t_360.clone())) as u64))].clone();
t_381 = t_359.f_0.clone();
t_382 = t_381.f_1.clone();
t_383 = t_382.f_3.clone();
t_384 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u(t_378, t_380, a5.clone(), t_383);
{ let __nm_s = t_384;
match &*__nm_s.v {
__nm_Tstrata_kernel_evolution_Verdict::C0 => {
t_385 = __nm_bofu((((x_276.len() as u64)) as u128));
if (((__nm_blt(t_360.clone(), Big::S(0i64))) | (__nm_ble(t_385, t_360.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_386 = x_276[__nm_ix(((__nm_btos(t_360.clone())) as u64))].clone();
t_387 = t_386.f_4.clone();
t_388 = k_std_set_elements_1e0e2f82(t_387);
t_389 = t_359.f_0.clone();
t_390 = t_389;
t_392 = 0u64;
t_393 = (t_388.len() as u64);
'l_L_394: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_392) >= (t_393)) as u8)) != 0 {
break 'l_L_394;
} else {
}
t_391 = t_388[__nm_ix(t_392)].clone();
t_395 = t_390.f_6.clone();
t_396 = __nm_bofu((((x_276.len() as u64)) as u128));
if (((__nm_blt(t_360.clone(), Big::S(0i64))) | (__nm_ble(t_396, t_360.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_397 = x_276[__nm_ix(((__nm_btos(t_360.clone())) as u64))].clone();
t_398 = t_397.f_2.clone();
t_399 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_391);
t_400 = __nm_cat(&*(t_399), &*(Arc::<str>::from(" is pinned and reads through the projection")));
t_401 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_400));
t_402 = __nm_cat(&*(t_398), &*(t_401));
t_403 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("schema:pin"), t_402);
t_404 = { let mut __t = t_395; let __v = t_403; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_390 = Tstrata_kernel_transition_Draft { f_6: t_404, ..t_390 };
t_392 = (t_392).wrapping_add(1u64);
}
t_405 = t_359.f_1.clone();
r_484 = Tstd_Tuple2_676a67dc { f_0: t_390, f_1: t_405 };
}
__nm_Tstrata_kernel_evolution_Verdict::C1(__f0) => {
v_406 = __f0.clone();
t_407 = a5.f_1.clone();
t_408 = k_std_map_size_4fa37540(t_407);
t_409 = Big::S(0i64);
t_410 = k_std_eq_int_724c01e3_u(t_408, t_409);
t_411 = ((t_410) ^ (1u8));
if (t_411) != 0 {
t_412 = __nm_bofu((((x_276.len() as u64)) as u128));
if (((__nm_blt(t_360.clone(), Big::S(0i64))) | (__nm_ble(t_412, t_360.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_413 = x_276[__nm_ix(((__nm_btos(t_360.clone())) as u64))].clone();
t_414 = t_413.f_4.clone();
t_415 = k_std_set_elements_1e0e2f82(t_414);
t_416 = t_359.f_0.clone();
t_417 = t_416;
t_419 = 0u64;
t_420 = (t_415.len() as u64);
'l_L_421: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_419) >= (t_420)) as u8)) != 0 {
break 'l_L_421;
} else {
}
t_418 = t_415[__nm_ix(t_419)].clone();
t_422 = t_417.f_6.clone();
t_423 = __nm_bofu((((x_276.len() as u64)) as u128));
if (((__nm_blt(t_360.clone(), Big::S(0i64))) | (__nm_ble(t_423, t_360.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_424 = x_276[__nm_ix(((__nm_btos(t_360.clone())) as u64))].clone();
t_425 = t_424.f_2.clone();
t_426 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_418);
t_427 = __nm_cat(&*(t_426), &*(Arc::<str>::from(" is still bound to what the change removes or replaces")));
t_428 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_427));
t_429 = __nm_cat(&*(t_425), &*(t_428));
t_430 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("schema:impact"), t_429);
t_431 = { let mut __t = t_422; let __v = t_430; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_417 = Tstrata_kernel_transition_Draft { f_6: t_431, ..t_417 };
t_419 = (t_419).wrapping_add(1u64);
}
t_432 = t_359.f_1.clone();
t_433 = { let mut __t = t_432; let __v = v_406; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
r_483 = Tstd_Tuple2_676a67dc { f_0: t_417, f_1: t_433 };
} else {
t_434 = __nm_bofu((((x_276.len() as u64)) as u128));
if (((__nm_blt(t_360.clone(), Big::S(0i64))) | (__nm_ble(t_434, t_360.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_435 = x_276[__nm_ix(((__nm_btos(t_360.clone())) as u64))].clone();
t_436 = t_435.f_4.clone();
t_437 = k_std_set_elements_1e0e2f82(t_436);
t_438 = t_359.f_0.clone();
t_439 = t_438;
t_441 = 0u64;
t_442 = (t_437.len() as u64);
'l_L_443: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_441) >= (t_442)) as u8)) != 0 {
break 'l_L_443;
} else {
}
t_440 = t_437[__nm_ix(t_441)].clone();
t_444 = t_439.f_6.clone();
t_445 = __nm_bofu((((x_276.len() as u64)) as u128));
if (((__nm_blt(t_360.clone(), Big::S(0i64))) | (__nm_ble(t_445, t_360.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_446 = x_276[__nm_ix(((__nm_btos(t_360.clone())) as u64))].clone();
t_447 = t_446.f_2.clone();
t_448 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_440);
t_449 = __nm_cat(&*(t_448), &*(Arc::<str>::from(" is still bound to what the change removes or replaces")));
t_450 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_449));
t_451 = __nm_cat(&*(t_447), &*(t_450));
t_452 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("schema:impact"), t_451);
t_453 = { let mut __t = t_444; let __v = t_452; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_439 = Tstrata_kernel_transition_Draft { f_6: t_453, ..t_439 };
t_441 = (t_441).wrapping_add(1u64);
}
t_454 = t_359.f_1.clone();
t_455 = __nm_bofu((((x_276.len() as u64)) as u128));
if (((__nm_blt(t_360.clone(), Big::S(0i64))) | (__nm_ble(t_455, t_360.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_456 = x_276[__nm_ix(((__nm_btos(t_360.clone())) as u64))].clone();
t_457 = t_456.f_2.clone();
t_458 = __nm_bofu((((x_276.len() as u64)) as u128));
if (((__nm_blt(t_360.clone(), Big::S(0i64))) | (__nm_ble(t_458, t_360.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_459 = x_276[__nm_ix(((__nm_btos(t_360)) as u64))].clone();
t_460 = t_459.f_4.clone();
t_461 = k_std_set_elements_1e0e2f82(t_460);
t_463 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { k_strata_kernel_transition_change_schema_546d09e2_u_l_462(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>) };
t_464 = Arc::new(Vec::<Arc<str>>::new());
t_465 = 0u64;
t_466 = (t_461.len() as u64);
'l_L_467: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_465) >= (t_466)) as u8)) != 0 {
break 'l_L_467;
} else {
}
{ let __v = (&*(t_463.clone()))(t_461[__nm_ix(t_465)].clone()); __nm_push("strata.kernel.transition.change_schema", &mut t_464, __v); }
t_465 = (t_465).wrapping_add(1u64);
}
t_468 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_469 = t_468;
t_471 = 0u64;
t_472 = (t_464.len() as u64);
'l_L_473: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_471) >= (t_472)) as u8)) != 0 {
break 'l_L_473;
} else {
}
t_470 = t_464[__nm_ix(t_471)].clone();
{ let __nm_s = t_469;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_477 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_470)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_474 = __f0.clone();
t_475 = __nm_cat(&*(Arc::<str>::from(", ")), &*(t_470));
t_476 = __nm_cat(&*(v_474), &*(t_475));
r_477 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_476)) };
}
_ => {
__nm_trap();
}
}
}
t_469 = r_477;
t_471 = (t_471).wrapping_add(1u64);
}
{ let __nm_s = t_469;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_479 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_478 = __f0.clone();
r_479 = v_478;
}
_ => {
__nm_trap();
}
}
}
t_480 = __nm_cat(&*(Arc::<str>::from(" is a breaking change that reaches ")), &*(r_479));
t_481 = __nm_cat(&*(t_457), &*(t_480));
t_482 = { let mut __t = t_454; let __v = t_481; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
r_483 = Tstd_Tuple2_676a67dc { f_0: t_439, f_1: t_482 };
}
r_484 = r_483;
}
_ => {
__nm_trap();
}
}
}
r_487 = r_484;
} else {
t_485 = t_359.f_0.clone();
t_486 = t_359.f_1.clone();
r_487 = Tstd_Tuple2_676a67dc { f_0: t_485, f_1: t_486 };
}
t_359 = r_487;
t_361 = (t_361).wrapping_add(1u64);
}
t_488 = t_359.f_1.clone();
t_489 = __nm_bofu((((t_488.len() as u64)) as u128));
t_490 = Big::S(0i64);
t_491 = k_std_eq_int_724c01e3_u(t_489, t_490);
t_492 = ((t_491) ^ (1u8));
if (t_492) != 0 {
t_493 = t_359.f_0.clone();
t_494 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
t_495 = t_359.f_1.clone();
t_496 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_497 = t_496;
t_499 = 0u64;
t_500 = (t_495.len() as u64);
'l_L_501: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_499) >= (t_500)) as u8)) != 0 {
break 'l_L_501;
} else {
}
t_498 = t_495[__nm_ix(t_499)].clone();
{ let __nm_s = t_497;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_505 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_498)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_502 = __f0.clone();
t_503 = __nm_cat(&*(Arc::<str>::from("; ")), &*(t_498));
t_504 = __nm_cat(&*(v_502), &*(t_503));
r_505 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_504)) };
}
_ => {
__nm_trap();
}
}
}
t_497 = r_505;
t_499 = (t_499).wrapping_add(1u64);
}
{ let __nm_s = t_497;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_507 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_506 = __f0.clone();
r_507 = v_506;
}
_ => {
__nm_trap();
}
}
}
t_508 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_493, t_494, r_507);
t_509 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_508)) };
t_510 = t_359.f_0.clone();
r_1019 = Tstd_Tuple3_181949d9 { f_0: t_509, f_1: t_510, f_2: a5 };
} else {
t_511 = Big::S(0i64);
x_512 = __nm_bofu((((x_10.len() as u64)) as u128));
x_513 = __nm_bofu((((x_276.len() as u64)) as u128));
if (((__nm_blt(x_512.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_512.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_514 = ((__nm_btos(x_512.clone())) as i64);
if (((__nm_blt(x_513.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_513.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_515 = ((__nm_btos(x_513.clone())) as i64);
t_516 = (((t_514) < (t_515)) as u8);
if (t_516) != 0 {
r_517 = x_512;
} else {
r_517 = x_513;
}
t_518 = k_std_array_range_b5e8a0dd_u(t_511, r_517);
t_519 = t_359.f_0.clone();
t_520 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(t_519)) };
t_521 = t_520;
t_523 = 0u64;
t_524 = (t_518.len() as u64);
'l_L_525: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_523) >= (t_524)) as u8)) != 0 {
break 'l_L_525;
} else {
}
t_522 = t_518[__nm_ix(t_523)].clone();
{ let __nm_s = t_521;
match &*__nm_s.v {
__nm_Tstrata_types_Result_d1342142::C0(__f0) => {
v_526 = __f0.clone();
t_527 = __nm_bofu((((x_10.len() as u64)) as u128));
if (((__nm_blt(t_522.clone(), Big::S(0i64))) | (__nm_ble(t_527, t_522.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_528 = x_10[__nm_ix(((__nm_btos(t_522.clone())) as u64))].clone();
{ let __nm_s = t_528;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_529 = __f0.clone();
v_530 = __f1.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_531 = __f0.clone();
v_532 = __f1.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_533 = __f0.clone();
v_534 = __f1.clone();
v_535 = __f2.clone();
v_536 = __f3.clone();
v_537 = __f4.clone();
v_538 = __f5.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_539 = __f0.clone();
v_540 = __f1.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_541 = __f0.clone();
v_542 = __f1.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_543 = __f0.clone();
v_544 = __f1.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_545 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_546 = __f0.clone();
v_547 = __f1.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_548 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_549 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_550 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_551 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_552 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_553 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_554 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_555 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_556 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_557 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_558 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_559 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_560 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_561 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_562 = __f0.clone();
v_563 = __f1.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_564 = __f0.clone();
v_565 = __f1.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_566 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_567 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_568 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_569 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_570 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_571 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_572 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_573 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_574 = __f0.clone();
v_575 = __f1.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_576 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_577 = __f0.clone();
v_578 = __f1.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_579 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_580 = __f0.clone();
v_581 = __f1.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_582 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_583 = __f0.clone();
v_584 = __f1.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_585 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_586 = __f0.clone();
v_587 = __f1.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_588 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_589 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_590 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_591 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_592 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_593 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_594 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_595 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_596 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_597 = __f0.clone();
v_598 = __f1.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_599 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_600 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_601 = __f0.clone();
v_602 = __f1.clone();
v_603 = __f2.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_604 = __f0.clone();
v_605 = __f1.clone();
v_606 = __f2.clone();
v_607 = __f3.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_608 = __f0.clone();
v_609 = __f1.clone();
v_610 = __f2.clone();
v_611 = __f3.clone();
v_612 = __f4.clone();
v_613 = __f5.clone();
t_614 = __nm_bofu((((x_276.len() as u64)) as u128));
if (((__nm_blt(t_522.clone(), Big::S(0i64))) | (__nm_ble(t_614, t_522.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_615 = x_276[__nm_ix(((__nm_btos(t_522.clone())) as u64))].clone();
t_616 = t_615.f_3.clone();
t_617 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
t_618 = k_strata_kernel_dependencies_ChangeClass_e_2838fd95_u(t_616, t_617);
t_619 = __nm_bofu((((x_276.len() as u64)) as u128));
if (((__nm_blt(t_522.clone(), Big::S(0i64))) | (__nm_ble(t_619, t_522.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_620 = x_276[__nm_ix(((__nm_btos(t_522.clone())) as u64))].clone();
t_621 = t_620.f_4.clone();
t_622 = k_std_set_size_103f45ab(t_621);
t_623 = Big::S(0i64);
t_624 = k_std_eq_int_724c01e3_u(t_622, t_623);
t_625 = ((t_624) ^ (1u8));
t_626 = ((t_618) & (t_625));
if (t_626) != 0 {
t_627 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(a1.clone(), v_608);
{ let __nm_s = t_627;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_628 = __f0.clone();
t_631 = { let __c0 = v_609; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstrata_types_Value { k_strata_kernel_transition_change_schema_546d09e2_u_l_629(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Value>) };
t_632 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_633 = 0u64;
t_634 = (v_628.len() as u64);
'l_L_635: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_633) >= (t_634)) as u8)) != 0 {
break 'l_L_635;
} else {
}
{ let __v = (&*(t_631.clone()))(v_628[__nm_ix(t_633)].clone()); __nm_push("strata.kernel.transition.change_schema", &mut t_632, __v); }
t_633 = (t_633).wrapping_add(1u64);
}
t_636 = v_526.f_1.clone();
t_637 = t_636.f_3.clone();
t_638 = k_strata_kernel_evolution_check_left_inver_db68cab7_u(v_611, v_612, t_632, t_637);
{ let __nm_s = t_638;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_639 = __f0.clone();
t_640 = v_526.f_6.clone();
t_641 = __nm_bofu((((x_276.len() as u64)) as u128));
if (((__nm_blt(t_522.clone(), Big::S(0i64))) | (__nm_ble(t_641, t_522.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_642 = x_276[__nm_ix(((__nm_btos(t_522)) as u64))].clone();
t_643 = t_642.f_2.clone();
t_644 = __nm_cat(&*(t_643), &*(Arc::<str>::from(": decode undoes encode on the stored values")));
t_645 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("schema:projection"), t_644);
t_646 = { let mut __t = t_640; let __v = t_645; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_647 = Tstrata_kernel_transition_Draft { f_6: t_646, ..v_526 };
r_661 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(t_647)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_648 = __f0.clone();
t_649 = v_526.f_6.clone();
t_650 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("schema:projection"), v_648.clone());
t_651 = { let mut __t = t_649; let __v = t_650; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_652 = Tstrata_kernel_transition_Draft { f_6: t_651, ..v_526 };
t_653 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
t_654 = __nm_bofu((((x_276.len() as u64)) as u128));
if (((__nm_blt(t_522.clone(), Big::S(0i64))) | (__nm_ble(t_654, t_522.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_655 = x_276[__nm_ix(((__nm_btos(t_522)) as u64))].clone();
t_656 = t_655.f_2.clone();
t_657 = __nm_cat(&*(v_648), &*(Arc::<str>::from(" (MIG-597)")));
t_658 = __nm_cat(&*(Arc::<str>::from(": no projection: ")), &*(t_657));
t_659 = __nm_cat(&*(t_656), &*(t_658));
t_660 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_652, t_653, t_659);
r_661 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C1(t_660)) };
}
_ => {
__nm_trap();
}
}
}
r_663 = r_661;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_662 = __f0.clone();
r_663 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C1(v_662)) };
}
_ => {
__nm_trap();
}
}
}
r_664 = r_663;
} else {
r_664 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
r_672 = r_664;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_665 = __f0.clone();
v_666 = __f1.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_667 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_668 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_669 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_670 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_671 = __f0.clone();
r_672 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_526)) };
}
_ => {
__nm_trap();
}
}
}
r_674 = r_672;
}
__nm_Tstrata_types_Result_d1342142::C1(__f0) => {
v_673 = __f0.clone();
r_674 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C1(v_673)) };
}
_ => {
__nm_trap();
}
}
}
t_521 = r_674;
t_523 = (t_523).wrapping_add(1u64);
}
{ let __nm_s = t_521;
match &*__nm_s.v {
__nm_Tstrata_types_Result_d1342142::C0(__f0) => {
v_675 = __f0.clone();
x_676 = k_strata_kernel_evolution_advance_82b40373_u(a5, x_10.clone(), x_276);
t_677 = v_675.f_0.clone();
t_678 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u(t_677, x_10.clone());
{ let __nm_s = t_678;
match &*__nm_s.v {
__nm_Tstrata_types_Result_7e8a13cb::C0(__f0) => {
v_679 = __f0.clone();
t_680 = v_675.f_6.clone();
t_681 = v_271.f_1.clone();
t_683 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Check { k_strata_kernel_transition_change_schema_546d09e2_u_l_682(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Check>) };
t_684 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_685 = 0u64;
t_686 = (t_681.len() as u64);
'l_L_687: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_685) >= (t_686)) as u8)) != 0 {
break 'l_L_687;
} else {
}
{ let __v = (&*(t_683.clone()))(t_681[__nm_ix(t_685)].clone()); __nm_push("strata.kernel.transition.change_schema", &mut t_684, __v); }
t_685 = (t_685).wrapping_add(1u64);
}
t_688 = k_std_array_concat_a022c4f7_u(t_680, t_684);
x_689 = Tstrata_kernel_transition_Draft { f_6: t_688, ..v_675 };
t_690 = x_689.f_6.clone();
t_691 = x_689.f_0.clone();
t_692 = t_691.f_5.clone();
t_693 = v_271.f_0.clone();
t_694 = k_strata_kernel_query_plan_scan_warnings_468c5c83_u(t_692, t_693, x_10.clone());
t_695 = k_std_array_concat_a022c4f7_u(t_690, t_694);
x_696 = Tstrata_kernel_transition_Draft { f_6: t_695, ..x_689 };
t_697 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_698 = k_std_Tuple2_cmp_5f72b2af(t_697);
t_699 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_700 = (&*(t_698))(t_699);
t_701 = v_271.f_3.clone();
t_705 = { (Arc::new(move |_a0: Tstrata_kernel_transition_Violation| -> Tstd_Tuple2_da862ef4 { k_strata_kernel_transition_change_schema_546d09e2_u_l_702(_a0) }) as Arc<dyn Fn(Tstrata_kernel_transition_Violation) -> Tstd_Tuple2_da862ef4>) };
t_706 = Arc::new(Vec::<Tstd_Tuple2_da862ef4>::new());
t_707 = 0u64;
t_708 = (t_701.len() as u64);
'l_L_709: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_707) >= (t_708)) as u8)) != 0 {
break 'l_L_709;
} else {
}
{ let __v = (&*(t_705.clone()))(t_701[__nm_ix(t_707)].clone()); __nm_push("strata.kernel.transition.change_schema", &mut t_706, __v); }
t_707 = (t_707).wrapping_add(1u64);
}
x_710 = k_std_set_of_array_467b88e3_u(t_700, t_706);
x_711 = x_710;
t_712 = v_271.f_3.clone();
t_713 = x_696;
t_715 = 0u64;
t_716 = (t_712.len() as u64);
'l_L_717: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_715) >= (t_716)) as u8)) != 0 {
break 'l_L_717;
} else {
}
t_714 = t_712[__nm_ix(t_715)].clone();
t_718 = t_713.f_6.clone();
t_719 = t_714.f_0.clone();
t_720 = t_719.f_0.clone();
t_721 = t_714.f_1.clone();
t_722 = t_721.f_0.clone();
t_723 = __nm_bofu(((t_722) as u128));
t_724 = __nm_bdec(t_723);
t_725 = t_714.f_2.clone();
t_726 = t_725.f_0.clone();
t_727 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_726));
t_728 = __nm_cat(&*(t_724), &*(t_727));
t_729 = __nm_cat(&*(Arc::<str>::from("/")), &*(t_728));
t_730 = __nm_cat(&*(t_720), &*(t_729));
t_731 = __nm_cat(&*(Arc::<str>::from("existing:")), &*(t_730));
t_732 = t_714.f_2.clone();
t_733 = t_732.f_2.clone();
t_734 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_731, t_733);
t_735 = { let mut __t = t_718; let __v = t_734; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_713 = Tstrata_kernel_transition_Draft { f_6: t_735, ..t_713 };
t_715 = (t_715).wrapping_add(1u64);
}
x_736 = t_713;
t_737 = Tstrata_types_ExistingData { v: Arc::new(__nm_Tstrata_types_ExistingData::C0) };
t_738 = k_strata_types_ExistingData_eq_006b77ca_u(a4, t_737);
t_739 = Big::S(0i64);
t_740 = k_std_set_size_2cbcf477(x_711.clone());
t_741 = __nm_blt(t_739, t_740);
t_742 = ((t_738) & (t_741));
if (t_742) != 0 {
t_743 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_744 = k_std_set_size_2cbcf477(x_711);
t_745 = __nm_bdec(t_744);
t_746 = __nm_cat(&*(t_745), &*(Arc::<str>::from(" existing record(s) would not conform to the new schema")));
t_747 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_736.clone(), t_743, t_746);
t_748 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_747)) };
r_1009 = Tstd_Tuple3_181949d9 { f_0: t_748, f_1: x_736, f_2: x_676 };
} else {
t_749 = k_strata_kernel_object_meta_deleted_record_32b54736_u(a1.clone(), x_10.clone());
{ let __nm_s = t_749;
match &*__nm_s.v {
__nm_Tstrata_types_Result_761ff79a::C0(__f0) => {
v_750 = __f0.clone();
{ let __nm_s = v_750;
match &*__nm_s.v {
__nm_Tstrata_types_Result_05666df5::C0(__f0) => {
v_751 = __f0.clone();
t_752 = a1.f_0.clone();
t_753 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u(t_752, x_10.clone());
{ let __nm_s = t_753;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_754 = x_736.f_0.clone();
t_755 = t_754.f_6.clone();
t_756 = v_271.f_0.clone();
t_757 = k_strata_kernel_transition_require_an_owne_0cfe2d36_u(x_736.clone(), t_755, t_756);
{ let __nm_s = t_757;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_758 = __f0.clone();
t_759 = x_736.f_0.clone();
t_760 = t_759.f_6.clone();
t_761 = v_271.f_0.clone();
t_762 = k_strata_kernel_transition_require_duties__361bdafa_u(x_736.clone(), t_760, t_761);
{ let __nm_s = t_762;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_763 = __f0.clone();
t_764 = v_271.f_0.clone();
t_765 = t_764.f_0.clone();
t_766 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C1(t_765)) };
t_767 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_766)) };
t_768 = v_271.f_2.clone();
t_769 = x_736.f_3.clone();
t_770 = v_271.f_0.clone();
t_771 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_770)) };
t_772 = { let mut __t = t_769; let __v = t_771; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_773 = Tstrata_kernel_transition_Draft { f_3: t_772, ..x_736.clone() };
t_774 = x_736.f_3.clone();
t_775 = v_271.f_0.clone();
t_776 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_775)) };
t_777 = { let mut __t = t_774; let __v = t_776; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_778 = Tstrata_kernel_transition_Draft { f_3: t_777, ..x_736.clone() };
t_779 = t_778.f_4.clone();
t_780 = v_271.f_0.clone();
t_781 = t_780.f_0.clone();
t_782 = v_271.f_1.clone();
t_783 = k_std_set_size_2cbcf477(x_711.clone());
if (((__nm_blt(t_783.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_783.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_784 = ((__nm_btos(t_783)) as u64);
t_785 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C1(t_781, t_782, t_784)) };
t_786 = { let mut __t = t_779; let __v = t_785; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_787 = Tstrata_kernel_transition_Draft { f_4: t_786, ..t_773 };
t_788 = x_736.f_3.clone();
t_789 = v_271.f_0.clone();
t_790 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_789)) };
t_791 = { let mut __t = t_788; let __v = t_790; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_792 = Tstrata_kernel_transition_Draft { f_3: t_791, ..x_736.clone() };
t_793 = x_736.f_3.clone();
t_794 = v_271.f_0.clone();
t_795 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_794)) };
t_796 = { let mut __t = t_793; let __v = t_795; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_797 = Tstrata_kernel_transition_Draft { f_3: t_796, ..x_736.clone() };
t_798 = t_797.f_4.clone();
t_799 = v_271.f_0.clone();
t_800 = t_799.f_0.clone();
t_801 = v_271.f_1.clone();
t_802 = k_std_set_size_2cbcf477(x_711.clone());
if (((__nm_blt(t_802.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_802.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_803 = ((__nm_btos(t_802)) as u64);
t_804 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C1(t_800, t_801, t_803)) };
t_805 = { let mut __t = t_798; let __v = t_804; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_806 = Tstrata_kernel_transition_Draft { f_4: t_805, ..t_792 };
t_807 = t_806.f_3.clone();
t_808 = v_679.f_0.clone();
t_809 = k_std_array_concat_a6e108f0_u(t_807, t_808);
t_810 = Tstrata_kernel_transition_Draft { f_3: t_809, ..t_787 };
t_811 = x_736.f_3.clone();
t_812 = v_271.f_0.clone();
t_813 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_812)) };
t_814 = { let mut __t = t_811; let __v = t_813; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_815 = Tstrata_kernel_transition_Draft { f_3: t_814, ..x_736.clone() };
t_816 = x_736.f_3.clone();
t_817 = v_271.f_0.clone();
t_818 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_817)) };
t_819 = { let mut __t = t_816; let __v = t_818; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_820 = Tstrata_kernel_transition_Draft { f_3: t_819, ..x_736.clone() };
t_821 = t_820.f_4.clone();
t_822 = v_271.f_0.clone();
t_823 = t_822.f_0.clone();
t_824 = v_271.f_1.clone();
t_825 = k_std_set_size_2cbcf477(x_711.clone());
if (((__nm_blt(t_825.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_825.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_826 = ((__nm_btos(t_825)) as u64);
t_827 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C1(t_823, t_824, t_826)) };
t_828 = { let mut __t = t_821; let __v = t_827; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_829 = Tstrata_kernel_transition_Draft { f_4: t_828, ..t_815 };
t_830 = x_736.f_3.clone();
t_831 = v_271.f_0.clone();
t_832 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_831)) };
t_833 = { let mut __t = t_830; let __v = t_832; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_834 = Tstrata_kernel_transition_Draft { f_3: t_833, ..x_736.clone() };
t_835 = x_736.f_3.clone();
t_836 = v_271.f_0.clone();
t_837 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_836)) };
t_838 = { let mut __t = t_835; let __v = t_837; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_839 = Tstrata_kernel_transition_Draft { f_3: t_838, ..x_736.clone() };
t_840 = t_839.f_4.clone();
t_841 = v_271.f_0.clone();
t_842 = t_841.f_0.clone();
t_843 = v_271.f_1.clone();
t_844 = k_std_set_size_2cbcf477(x_711.clone());
if (((__nm_blt(t_844.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_844.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_845 = ((__nm_btos(t_844)) as u64);
t_846 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C1(t_842, t_843, t_845)) };
t_847 = { let mut __t = t_840; let __v = t_846; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_848 = Tstrata_kernel_transition_Draft { f_4: t_847, ..t_834 };
t_849 = t_848.f_3.clone();
t_850 = v_679.f_0.clone();
t_851 = k_std_array_concat_a6e108f0_u(t_849, t_850);
t_852 = Tstrata_kernel_transition_Draft { f_3: t_851, ..t_829 };
t_853 = t_852.f_4.clone();
t_854 = v_679.f_1.clone();
t_855 = k_std_array_concat_9aadabf5_u(t_853, t_854);
t_856 = Tstrata_kernel_transition_Draft { f_4: t_855, ..t_810 };
t_857 = x_736.f_3.clone();
t_858 = v_271.f_0.clone();
t_859 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_858)) };
t_860 = { let mut __t = t_857; let __v = t_859; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_861 = Tstrata_kernel_transition_Draft { f_3: t_860, ..x_736.clone() };
t_862 = x_736.f_3.clone();
t_863 = v_271.f_0.clone();
t_864 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_863)) };
t_865 = { let mut __t = t_862; let __v = t_864; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_866 = Tstrata_kernel_transition_Draft { f_3: t_865, ..x_736.clone() };
t_867 = t_866.f_4.clone();
t_868 = v_271.f_0.clone();
t_869 = t_868.f_0.clone();
t_870 = v_271.f_1.clone();
t_871 = k_std_set_size_2cbcf477(x_711.clone());
if (((__nm_blt(t_871.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_871.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_872 = ((__nm_btos(t_871)) as u64);
t_873 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C1(t_869, t_870, t_872)) };
t_874 = { let mut __t = t_867; let __v = t_873; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_875 = Tstrata_kernel_transition_Draft { f_4: t_874, ..t_861 };
t_876 = x_736.f_3.clone();
t_877 = v_271.f_0.clone();
t_878 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_877)) };
t_879 = { let mut __t = t_876; let __v = t_878; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_880 = Tstrata_kernel_transition_Draft { f_3: t_879, ..x_736.clone() };
t_881 = x_736.f_3.clone();
t_882 = v_271.f_0.clone();
t_883 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_882)) };
t_884 = { let mut __t = t_881; let __v = t_883; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_885 = Tstrata_kernel_transition_Draft { f_3: t_884, ..x_736.clone() };
t_886 = t_885.f_4.clone();
t_887 = v_271.f_0.clone();
t_888 = t_887.f_0.clone();
t_889 = v_271.f_1.clone();
t_890 = k_std_set_size_2cbcf477(x_711.clone());
if (((__nm_blt(t_890.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_890.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_891 = ((__nm_btos(t_890)) as u64);
t_892 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C1(t_888, t_889, t_891)) };
t_893 = { let mut __t = t_886; let __v = t_892; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_894 = Tstrata_kernel_transition_Draft { f_4: t_893, ..t_880 };
t_895 = t_894.f_3.clone();
t_896 = v_679.f_0.clone();
t_897 = k_std_array_concat_a6e108f0_u(t_895, t_896);
t_898 = Tstrata_kernel_transition_Draft { f_3: t_897, ..t_875 };
t_899 = x_736.f_3.clone();
t_900 = v_271.f_0.clone();
t_901 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_900)) };
t_902 = { let mut __t = t_899; let __v = t_901; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_903 = Tstrata_kernel_transition_Draft { f_3: t_902, ..x_736.clone() };
t_904 = x_736.f_3.clone();
t_905 = v_271.f_0.clone();
t_906 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_905)) };
t_907 = { let mut __t = t_904; let __v = t_906; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_908 = Tstrata_kernel_transition_Draft { f_3: t_907, ..x_736.clone() };
t_909 = t_908.f_4.clone();
t_910 = v_271.f_0.clone();
t_911 = t_910.f_0.clone();
t_912 = v_271.f_1.clone();
t_913 = k_std_set_size_2cbcf477(x_711.clone());
if (((__nm_blt(t_913.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_913.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_914 = ((__nm_btos(t_913)) as u64);
t_915 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C1(t_911, t_912, t_914)) };
t_916 = { let mut __t = t_909; let __v = t_915; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_917 = Tstrata_kernel_transition_Draft { f_4: t_916, ..t_903 };
t_918 = x_736.f_3.clone();
t_919 = v_271.f_0.clone();
t_920 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_919)) };
t_921 = { let mut __t = t_918; let __v = t_920; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_922 = Tstrata_kernel_transition_Draft { f_3: t_921, ..x_736.clone() };
t_923 = x_736.f_3.clone();
t_924 = v_271.f_0.clone();
t_925 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_924)) };
t_926 = { let mut __t = t_923; let __v = t_925; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_927 = Tstrata_kernel_transition_Draft { f_3: t_926, ..x_736 };
t_928 = t_927.f_4.clone();
t_929 = v_271.f_0.clone();
t_930 = t_929.f_0.clone();
t_931 = v_271.f_1.clone();
t_932 = k_std_set_size_2cbcf477(x_711);
if (((__nm_blt(t_932.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_932.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_933 = ((__nm_btos(t_932)) as u64);
t_934 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C1(t_930, t_931, t_933)) };
t_935 = { let mut __t = t_928; let __v = t_934; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_936 = Tstrata_kernel_transition_Draft { f_4: t_935, ..t_922 };
t_937 = t_936.f_3.clone();
t_938 = v_679.f_0.clone();
t_939 = k_std_array_concat_a6e108f0_u(t_937, t_938);
t_940 = Tstrata_kernel_transition_Draft { f_3: t_939, ..t_917 };
t_941 = t_940.f_4.clone();
t_942 = v_679.f_1.clone();
t_943 = k_std_array_concat_9aadabf5_u(t_941, t_942);
t_944 = Tstrata_kernel_transition_Draft { f_4: t_943, ..t_898 };
t_945 = t_944.f_3.clone();
t_946 = k_strata_kernel_ledger_limit_ops_1111b436(x_10);
t_947 = k_std_array_concat_a6e108f0_u(t_945, t_946);
t_948 = Tstrata_kernel_transition_Draft { f_3: t_947, ..t_856 };
t_949 = t_948;
t_951 = 0u64;
t_952 = (t_768.len() as u64);
'l_L_953: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_951) >= (t_952)) as u8)) != 0 {
break 'l_L_953;
} else {
}
t_950 = t_768[__nm_ix(t_951)].clone();
t_954 = t_949.f_3.clone();
t_955 = t_950.f_1.clone();
t_956 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(t_955)) };
t_957 = { let mut __t = t_954; let __v = t_956; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_958 = Tstrata_kernel_transition_Draft { f_3: t_957, ..t_949.clone() };
t_959 = t_949.f_3.clone();
t_960 = t_950.f_1.clone();
t_961 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(t_960)) };
t_962 = { let mut __t = t_959; let __v = t_961; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_963 = Tstrata_kernel_transition_Draft { f_3: t_962, ..t_949 };
t_964 = t_963.f_4.clone();
t_965 = t_950.f_0.clone();
t_966 = t_950.f_1.clone();
t_967 = Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) };
t_968 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(t_965, t_966, t_967)) };
t_969 = { let mut __t = t_964; let __v = t_968; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_949 = Tstrata_kernel_transition_Draft { f_4: t_969, ..t_958 };
t_951 = (t_951).wrapping_add(1u64);
}
t_970 = t_949;
t_972 = 0u64;
t_973 = (v_751.len() as u64);
'l_L_974: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_972) >= (t_973)) as u8)) != 0 {
break 'l_L_974;
} else {
}
t_971 = v_751[__nm_ix(t_972)].clone();
t_975 = t_970.f_3.clone();
t_976 = t_971.f_1.clone();
t_977 = t_971.f_0.clone();
t_978 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C4(t_976, t_977)) };
t_979 = { let mut __t = t_975; let __v = t_978; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_980 = Tstrata_kernel_transition_Draft { f_3: t_979, ..t_970.clone() };
t_981 = t_970.f_3.clone();
t_982 = t_971.f_1.clone();
t_983 = t_971.f_0.clone();
t_984 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C4(t_982, t_983)) };
t_985 = { let mut __t = t_981; let __v = t_984; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_986 = Tstrata_kernel_transition_Draft { f_3: t_985, ..t_970 };
t_987 = t_986.f_4.clone();
t_988 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C5(t_971)) };
t_989 = { let mut __t = t_987; let __v = t_988; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_970 = Tstrata_kernel_transition_Draft { f_4: t_989, ..t_980 };
t_972 = (t_972).wrapping_add(1u64);
}
r_992 = Tstd_Tuple3_181949d9 { f_0: t_767, f_1: t_970, f_2: x_676 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_990 = __f0.clone();
t_991 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_990)) };
r_992 = Tstd_Tuple3_181949d9 { f_0: t_991, f_1: x_736, f_2: x_676 };
}
_ => {
__nm_trap();
}
}
}
r_995 = r_992;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_993 = __f0.clone();
t_994 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_993)) };
r_995 = Tstd_Tuple3_181949d9 { f_0: t_994, f_1: x_736, f_2: x_676 };
}
_ => {
__nm_trap();
}
}
}
r_1000 = r_995;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_996 = __f0.clone();
t_997 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
t_998 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_736.clone(), t_997, v_996);
t_999 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_998)) };
r_1000 = Tstd_Tuple3_181949d9 { f_0: t_999, f_1: x_736, f_2: x_676 };
}
_ => {
__nm_trap();
}
}
}
r_1005 = r_1000;
}
__nm_Tstrata_types_Result_05666df5::C1(__f0) => {
v_1001 = __f0.clone();
t_1002 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_1003 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_736.clone(), t_1002, v_1001);
t_1004 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_1003)) };
r_1005 = Tstd_Tuple3_181949d9 { f_0: t_1004, f_1: x_736, f_2: x_676 };
}
_ => {
__nm_trap();
}
}
}
r_1008 = r_1005;
}
__nm_Tstrata_types_Result_761ff79a::C1(__f0) => {
v_1006 = __f0.clone();
t_1007 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_1006)) };
r_1008 = Tstd_Tuple3_181949d9 { f_0: t_1007, f_1: x_736, f_2: x_676 };
}
_ => {
__nm_trap();
}
}
}
r_1009 = r_1008;
}
r_1014 = r_1009;
}
__nm_Tstrata_types_Result_7e8a13cb::C1(__f0) => {
v_1010 = __f0.clone();
t_1011 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
t_1012 = k_strata_kernel_transition_Draft_reject_11a534ca_u(v_675.clone(), t_1011, v_1010);
t_1013 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_1012)) };
r_1014 = Tstd_Tuple3_181949d9 { f_0: t_1013, f_1: v_675, f_2: x_676 };
}
_ => {
__nm_trap();
}
}
}
r_1018 = r_1014;
}
__nm_Tstrata_types_Result_d1342142::C1(__f0) => {
v_1015 = __f0.clone();
t_1016 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_1015)) };
t_1017 = t_359.f_0.clone();
r_1018 = Tstd_Tuple3_181949d9 { f_0: t_1016, f_1: t_1017, f_2: a5 };
}
_ => {
__nm_trap();
}
}
}
r_1019 = r_1018;
}
r_1028 = r_1019;
}
__nm_Tstrata_types_Result_7bb33e90::C1(__f0) => {
v_1020 = __f0.clone();
t_1021 = v_266.f_2.clone();
t_1022 = t_1021.f_6.clone();
t_1023 = v_1020.f_2.clone();
t_1024 = k_std_array_concat_a022c4f7_u(t_1022, t_1023);
t_1025 = Tstrata_types_DomainError { f_2: t_1024, ..v_1020 };
t_1026 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_1025)) };
t_1027 = v_266.f_2.clone();
r_1028 = Tstd_Tuple3_181949d9 { f_0: t_1026, f_1: t_1027, f_2: a5 };
}
_ => {
__nm_trap();
}
}
}
r_1031 = r_1028;
}
__nm_Tstrata_types_Result_5b590681::C1(__f0) => {
v_1029 = __f0.clone();
t_1030 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_1029)) };
r_1031 = Tstd_Tuple3_181949d9 { f_0: t_1030, f_1: x_70, f_2: a5 };
}
_ => {
__nm_trap();
}
}
}
r_1034 = r_1031;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_1032 = __f0.clone();
t_1033 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_1032)) };
r_1034 = Tstd_Tuple3_181949d9 { f_0: t_1033, f_1: x_70, f_2: a5 };
}
_ => {
__nm_trap();
}
}
}
r_1041 = r_1034;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1035 = __f0.clone();
t_1036 = t_55.f_1.clone();
t_1037 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
t_1038 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_1036, t_1037, v_1035);
t_1039 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_1038)) };
t_1040 = t_55.f_1.clone();
r_1041 = Tstd_Tuple3_181949d9 { f_0: t_1039, f_1: t_1040, f_2: a5 };
}
_ => {
__nm_trap();
}
}
}
r_1045 = r_1041;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_1042 = __f0.clone();
t_1043 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_1042)) };
t_1044 = t_55.f_1.clone();
r_1045 = Tstd_Tuple3_181949d9 { f_0: t_1043, f_1: t_1044, f_2: a5 };
}
_ => {
__nm_trap();
}
}
}
r_1049 = r_1045;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_1046 = __f0.clone();
t_1047 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_1046)) };
t_1048 = t_55.f_1.clone();
r_1049 = Tstd_Tuple3_181949d9 { f_0: t_1047, f_1: t_1048, f_2: a5 };
}
_ => {
__nm_trap();
}
}
}
r_1050 = r_1049;
}
r_1051 = r_1050;
}
r_1058 = r_1051;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1052 = __f0.clone();
t_1053 = t_5.f_1.clone();
t_1054 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C17) };
t_1055 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_1053, t_1054, v_1052);
t_1056 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_1055)) };
t_1057 = t_5.f_1.clone();
r_1058 = Tstd_Tuple3_181949d9 { f_0: t_1056, f_1: t_1057, f_2: a5 };
}
_ => {
__nm_trap();
}
}
}
r_1062 = r_1058;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_1059 = __f0.clone();
t_1060 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_1059)) };
t_1061 = t_5.f_1.clone();
r_1062 = Tstd_Tuple3_181949d9 { f_0: t_1060, f_1: t_1061, f_2: a5 };
}
_ => {
__nm_trap();
}
}
}
return r_1062;
}

pub fn k_strata_kernel_transition_create_invitati_32d39bbc_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_InvitationId, mut a2: Arc<str>, mut a3: Tstd_Set_a4e5261e) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_4: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_5: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_6: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_7: u8 = 0u8;
let mut t_8: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_9: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_10: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_11: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_12: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_13: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_14: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_15: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_16: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_17: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_18: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_19: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_20: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_21: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_22: Arc<str> = Arc::<str>::from("");
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_26: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_28: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_29: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_34: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_35: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_36: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_37: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_38: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_39: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_40: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_41: Tstd_Option_03224bf2 = Tstd_Option_03224bf2::__nm_zero();
let mut v_42: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut r_43: u8 = 0u8;
let mut t_44: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_45: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_50: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_51: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_52: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_53: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_54: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_55: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_56: u64 = 0u64;
let mut t_57: u64 = 0u64;
let mut v_59: u8 = 0u8;
let mut t_60: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_61: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_62: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_63: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_64: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_65: u8 = 0u8;
let mut t_66: u8 = 0u8;
let mut t_67: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_68: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_72: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_73: u8 = 0u8;
let mut t_74: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_75: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_76: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_77: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_78: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_79: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_80: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_81: u8 = 0u8;
let mut t_82: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_83: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_84: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_85: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_86: u8 = 0u8;
let mut t_87: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_88: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_89: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_90: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_91: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_92: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_93: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_94: i64 = 0i64;
let mut t_95: Big = Big::default();
let mut t_96: i64 = 0i64;
let mut t_97: Big = Big::default();
let mut t_98: Big = Big::default();
let mut t_99: Big = Big::default();
let mut t_100: Big = Big::default();
let mut t_101: Big = Big::default();
let mut t_102: i64 = 0i64;
let mut t_103: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_104: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_105: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_106: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut x_107: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_108: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_109: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_110: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_111: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_112: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_113: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_114: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_115: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_116: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_117: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_118: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_119: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_120: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_121: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_122: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_123: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_124: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_125: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_126: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_127: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_128: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_129: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_130: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
t_1 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
t_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_3 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_4 = Tstrata_kernel_rules_Subject { f_0: t_2, f_1: t_3 };
t_5 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_4);
t_6 = t_5.f_0.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_7 = __f0.clone();
t_8 = t_5.f_1.clone();
t_9 = t_8.f_1.clone();
t_10 = t_9.f_1.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_11 = t_5.f_1.clone();
t_12 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_13 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_11, t_12, Arc::<str>::from("a person issues an invitation"));
t_14 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_13)) };
t_15 = t_5.f_1.clone();
r_126 = Tstd_Tuple2_a1f209cb { f_0: t_14, f_1: t_15 };
}
__nm_Tstrata_types_Principal::C1 => {
t_16 = t_5.f_1.clone();
t_17 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_18 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_16, t_17, Arc::<str>::from("a person issues an invitation"));
t_19 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_18)) };
t_20 = t_5.f_1.clone();
r_126 = Tstd_Tuple2_a1f209cb { f_0: t_19, f_1: t_20 };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_21 = __f0.clone();
x_22 = k_strata_kernel_schema_normalise_address_cdfb9eaa(a2);
t_23 = k_std_str_contains_d3ca5232_u(x_22.clone(), Arc::<str>::from("@"));
t_24 = ((t_23) ^ (1u8));
if (t_24) != 0 {
t_25 = t_5.f_1.clone();
t_26 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_27 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_25, t_26, Arc::<str>::from("an invitation names an address"));
t_28 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_27)) };
t_29 = t_5.f_1.clone();
r_125 = Tstd_Tuple2_a1f209cb { f_0: t_28, f_1: t_29 };
} else {
t_30 = k_std_set_size_906a4d9b(a3.clone());
t_31 = Big::S(0i64);
t_32 = __nm_beq(t_30, t_31);
if (t_32) != 0 {
t_33 = t_5.f_1.clone();
t_34 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_35 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_33, t_34, Arc::<str>::from("an invitation grants a role"));
t_36 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_35)) };
t_37 = t_5.f_1.clone();
r_124 = Tstd_Tuple2_a1f209cb { f_0: t_36, f_1: t_37 };
} else {
t_38 = t_5.f_1.clone();
t_39 = t_38.f_0.clone();
t_40 = t_39.f_5.clone();
t_41 = k_strata_kernel_schema_TenantSchema_invita_4d0bd579_u(t_40, a1.clone());
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstd_Option_03224bf2::C0 => {
r_43 = 0u8;
}
__nm_Tstd_Option_03224bf2::C1(__f0) => {
v_42 = __f0.clone();
r_43 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_43) != 0 {
t_44 = t_5.f_1.clone();
t_45 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_46 = a1.f_0.clone();
t_47 = __nm_cat(&*(Arc::<str>::from("invitation ")), &*(t_46));
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(" already exists")));
t_49 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_44, t_45, t_48);
t_50 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_49)) };
t_51 = t_5.f_1.clone();
r_123 = Tstd_Tuple2_a1f209cb { f_0: t_50, f_1: t_51 };
} else {
t_52 = k_std_set_elements_7ed4fff1(a3.clone());
t_53 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_54 = t_53;
t_56 = 0u64;
t_57 = (t_52.len() as u64);
'l_L_58: loop {
__nm_tick("strata.kernel.transition.create_invitation");
if ((((t_56) >= (t_57)) as u8)) != 0 {
break 'l_L_58;
} else {
}
t_55 = t_52[__nm_ix(t_56)].clone();
{ let __nm_s = t_54.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_59 = __f0.clone();
t_60 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_61 = t_5.f_1.clone();
t_62 = t_61.f_0.clone();
t_63 = t_62.f_5.clone();
t_64 = t_63.f_2.clone();
t_65 = k_std_map_has_17017063_u(t_60, t_64, t_55.clone());
t_66 = ((t_65) ^ (1u8));
if (t_66) != 0 {
t_67 = t_5.f_1.clone();
t_68 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C7) };
t_69 = t_55.f_0.clone();
t_70 = __nm_cat(&*(Arc::<str>::from("no role ")), &*(t_69));
t_71 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_67, t_68, t_70);
r_78 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_71)) };
} else {
t_72 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_73 = k_strata_types_RoleId_eq_72a603d0_u(t_55, t_72);
if (t_73) != 0 {
t_74 = t_5.f_1.clone();
t_75 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_76 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_74, t_75, Arc::<str>::from("everyone already holds public"));
r_77 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_76)) };
} else {
r_77 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}
r_78 = r_77;
}
r_80 = r_78;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_79 = __f0.clone();
r_80 = t_54;
}
_ => {
__nm_trap();
}
}
}
t_54 = r_80;
t_56 = (t_56).wrapping_add(1u64);
}
{ let __nm_s = t_54;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_81 = __f0.clone();
t_82 = t_5.f_1.clone();
t_83 = k_std_set_elements_7ed4fff1(a3.clone());
t_84 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_82, t_83);
t_85 = t_84.f_0.clone();
{ let __nm_s = t_85;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_86 = __f0.clone();
t_87 = t_84.f_1.clone();
t_88 = t_87.f_0.clone();
t_89 = t_88.f_5.clone();
t_90 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
t_91 = t_84.f_1.clone();
t_92 = t_91.f_1.clone();
t_93 = t_92.f_3.clone();
t_94 = t_93.f_0.clone();
t_95 = __nm_bofs(((t_94) as i128));
t_96 = k_strata_kernel_transition_INVITATION_LIFE_35a8c718(0u8);
t_97 = __nm_bofs(((t_96) as i128));
t_98 = __nm_badd(t_95, t_97);
t_99 = Big::S(-9223372036854775808i64);
t_100 = Big::S(9223372036854775807i64);
t_101 = k_std_int_clamp_4947f762_u(t_98, t_99, t_100);
if (((__nm_blt(t_101.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_101.clone())))) != 0 {
__nm_fail("strata.kernel.transition.create_invitation", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_102 = ((__nm_btos(t_101)) as i64);
t_103 = Tstrata_types_Timestamp { f_0: t_102 };
t_104 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(t_103)) };
t_105 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
t_106 = Tstrata_types_InvitationDef { f_0: a1, f_1: x_22, f_2: a3, f_3: v_21, f_4: t_90, f_5: t_104, f_6: t_105 };
x_107 = k_strata_kernel_schema_TenantSchema_put_in_01eba2b9_u(t_89, t_106);
t_108 = t_84.f_1.clone();
t_109 = t_108.f_3.clone();
t_110 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(x_107)) };
t_111 = { let mut __t = t_109; let __v = t_110; __nm_push("strata.kernel.transition.create_invitation", &mut __t, __v); __t };
x_112 = Tstrata_kernel_transition_Draft { f_3: t_111, ..t_108 };
t_113 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
t_114 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_113)) };
r_118 = Tstd_Tuple2_a1f209cb { f_0: t_114, f_1: x_112 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_115 = __f0.clone();
t_116 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_115)) };
t_117 = t_84.f_1.clone();
r_118 = Tstd_Tuple2_a1f209cb { f_0: t_116, f_1: t_117 };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_118;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_119 = __f0.clone();
t_120 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_119)) };
t_121 = t_5.f_1.clone();
r_122 = Tstd_Tuple2_a1f209cb { f_0: t_120, f_1: t_121 };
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
r_125 = r_124;
}
r_126 = r_125;
}
_ => {
__nm_trap();
}
}
}
r_130 = r_126;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_127 = __f0.clone();
t_128 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_127)) };
t_129 = t_5.f_1.clone();
r_130 = Tstd_Tuple2_a1f209cb { f_0: t_128, f_1: t_129 };
}
_ => {
__nm_trap();
}
}
}
return r_130;
}

pub fn k_strata_kernel_transition_define_team_7857f300_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_TeamId, mut a2: Arc<str>) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_4: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_5: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_6: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_7: u8 = 0u8;
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_13: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_15: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_16: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_17: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_18: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_19: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_20: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_21: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_22: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_23: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut t_24: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_25: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_26: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut r_27: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut x_28: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_29: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_30: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_31: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_32: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_33: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_34: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_35: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_36: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_37: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
t_1 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
t_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_3 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_4 = Tstrata_kernel_rules_Subject { f_0: t_2, f_1: t_3 };
t_5 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_4);
t_6 = t_5.f_0.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_7 = __f0.clone();
t_8 = k_std_str_trim_f3b21b62(a2.clone());
t_9 = __nm_bofu(((__nm_sblen(&*(t_8))) as u128));
t_10 = Big::S(0i64);
t_11 = __nm_beq(t_9, t_10);
if (t_11) != 0 {
t_12 = t_5.f_1.clone();
t_13 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_14 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_12, t_13, Arc::<str>::from("a team needs a label"));
t_15 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_14)) };
t_16 = t_5.f_1.clone();
r_33 = Tstd_Tuple2_a1f209cb { f_0: t_15, f_1: t_16 };
} else {
t_17 = t_5.f_1.clone();
t_18 = t_17.f_0.clone();
x_19 = t_18.f_5.clone();
t_20 = t_5.f_1.clone();
t_21 = t_20.f_0.clone();
t_22 = t_21.f_5.clone();
t_23 = k_strata_kernel_schema_TenantSchema_team_03cda6cd_u(t_22, a1.clone());
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstd_Option_f234e490::C0 => {
t_24 = k_std_set_empty_f826041f();
t_25 = k_std_set_empty_1c7e9b02();
r_27 = Tstrata_types_TeamDef { f_0: a1, f_1: a2, f_2: t_24, f_3: t_25 };
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
v_26 = __f0.clone();
r_27 = Tstrata_types_TeamDef { f_1: a2, ..v_26 };
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
t_29 = t_5.f_1.clone();
x_30 = k_strata_kernel_transition_put_team_8d487d2d_u(t_29, x_19, x_28);
t_31 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
t_32 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_31)) };
r_33 = Tstd_Tuple2_a1f209cb { f_0: t_32, f_1: x_30 };
}
r_37 = r_33;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_34 = __f0.clone();
t_35 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_34)) };
t_36 = t_5.f_1.clone();
r_37 = Tstd_Tuple2_a1f209cb { f_0: t_35, f_1: t_36 };
}
_ => {
__nm_trap();
}
}
}
return r_37;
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

pub fn k_strata_kernel_transition_put_team_8d487d2d_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_TeamDef) -> Tstrata_kernel_transition_Draft {
let mut x_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut t_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_4: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_5: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_7: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_8: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_10: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_17: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_18: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_19: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_21: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_23: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_25: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
x_0 = k_strata_kernel_schema_TenantSchema_put_te_b4ec7810_u(a1, a2.clone());
t_1 = a0.f_4.clone();
t_2 = a2.f_0.clone();
t_3 = k_strata_kernel_transition_team_principal_7f05087d(t_2);
t_4 = a2.f_3.clone();
t_5 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(t_3, t_4)) };
t_6 = { let mut __t = t_1; let __v = t_5; __nm_push("strata.kernel.transition.put_team", &mut __t, __v); __t };
x_7 = Tstrata_kernel_transition_Draft { f_4: t_6, ..a0.clone() };
t_8 = a2.f_2.clone();
t_9 = k_std_set_elements_46e3272e(t_8);
t_10 = x_7;
t_12 = 0u64;
t_13 = (t_9.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.transition.put_team");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_9[__nm_ix(t_12)].clone();
t_15 = t_10.f_4.clone();
t_16 = a0.f_0.clone();
t_17 = t_16.f_6.clone();
t_18 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(t_17, x_0.clone(), t_11.clone());
t_19 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(t_11, t_18)) };
t_20 = { let mut __t = t_15; let __v = t_19; __nm_push("strata.kernel.transition.put_team", &mut __t, __v); __t };
t_10 = Tstrata_kernel_transition_Draft { f_4: t_20, ..t_10 };
t_12 = (t_12).wrapping_add(1u64);
}
x_21 = t_10;
t_22 = x_21.f_3.clone();
t_23 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(x_0)) };
t_24 = { let mut __t = t_22; let __v = t_23; __nm_push("strata.kernel.transition.put_team", &mut __t, __v); __t };
x_25 = Tstrata_kernel_transition_Draft { f_3: t_24, ..x_21 };
return x_25;
}

pub fn k_strata_kernel_transition_require_an_owne_0cfe2d36_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstd_Map_b4c7e4e8, mut a2: Tstrata_types_TenantSchema) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Big = Big::default();
let mut t_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_5: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_15: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
t_0 = Big::S(0i64);
t_1 = a0.f_0.clone();
t_2 = t_1.f_6.clone();
t_3 = a0.f_0.clone();
t_4 = t_3.f_5.clone();
t_5 = k_strata_kernel_transition_effective_owner_2b882dbe_u(t_2, t_4);
t_6 = k_std_set_size_fe7323d7(t_5);
t_7 = __nm_blt(t_0, t_6);
t_8 = k_strata_kernel_transition_effective_owner_2b882dbe_u(a1, a2);
t_9 = k_std_set_size_fe7323d7(t_8);
t_10 = Big::S(0i64);
t_11 = __nm_beq(t_9, t_10);
t_12 = ((t_7) & (t_11));
if (t_12) != 0 {
t_13 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C26) };
t_14 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a0, t_13, Arc::<str>::from("a tenant keeps at least one owner"));
r_15 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_14)) };
} else {
r_15 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}
return r_15;
}

pub fn k_strata_kernel_transition_require_duties__361bdafa_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstd_Map_b4c7e4e8, mut a2: Tstrata_types_TenantSchema) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_1: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_2: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Tstd_Tuple2_aa4f8bcf = Tstd_Tuple2_aa4f8bcf::__nm_zero();
let mut t_5: Tstd_Tuple2_aa4f8bcf = Tstd_Tuple2_aa4f8bcf::__nm_zero();
let mut t_6: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_7: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_8: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_9: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_10: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_11: Tstd_Tuple2_aa4f8bcf = Tstd_Tuple2_aa4f8bcf::__nm_zero();
let mut t_12: Tstd_Tuple2_aa4f8bcf = Tstd_Tuple2_aa4f8bcf::__nm_zero();
let mut t_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_16: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_17: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_20: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_21: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = t_0.f_6.clone();
t_2 = a0.f_0.clone();
t_3 = t_2.f_5.clone();
t_4 = Tstd_Tuple2_aa4f8bcf { f_0: t_1, f_1: t_3 };
t_5 = Tstd_Tuple2_aa4f8bcf { f_0: a1.clone(), f_1: a2.clone() };
t_6 = k_strata_kernel_agents_made_by_b9c03b91_u(t_4, t_5);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_7 = a0.f_0.clone();
t_8 = t_7.f_6.clone();
t_9 = a0.f_0.clone();
t_10 = t_9.f_5.clone();
t_11 = Tstd_Tuple2_aa4f8bcf { f_0: t_8, f_1: t_10 };
t_12 = Tstd_Tuple2_aa4f8bcf { f_0: a1, f_1: a2 };
t_13 = k_strata_kernel_duties_made_by_87134150_u(t_11, t_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_14 = __f0.clone();
t_15 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C27) };
t_16 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a0, t_15, v_14);
r_17 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_16)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_17;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_18 = __f0.clone();
t_19 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C36) };
t_20 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a0, t_19, v_18);
r_21 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_20)) };
}
_ => {
__nm_trap();
}
}
}
return r_21;
}

pub fn k_strata_kernel_transition_team_member_9506b316_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_TeamId, mut a2: Tstrata_types_PrincipalId, mut a3: u8) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_4: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_5: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_6: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_7: u8 = 0u8;
let mut t_8: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_9: Tstrata_types_Result_1c10e43d = Tstrata_types_Result_1c10e43d::__nm_zero();
let mut v_10: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_11: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_12: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_14: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_15: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_16: u8 = 0u8;
let mut t_17: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_18: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_19: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_20: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut r_21: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut x_22: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut x_23: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_24: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_25: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_26: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_27: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_28: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_29: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_30: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_31: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_32: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_33: u8 = 0u8;
let mut t_34: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_35: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_36: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut x_37: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_38: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_39: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_40: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_42: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_47: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_48: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut r_49: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_50: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_51: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_52: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_53: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_54: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_55: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_56: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_57: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_58: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_59: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_60: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_61: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_62: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_63: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_64: u8 = 0u8;
let mut t_65: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_66: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_67: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut x_68: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_69: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_70: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_71: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_72: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_73: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut t_76: u8 = 0u8;
let mut t_77: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_78: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_79: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut r_80: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_81: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_82: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_83: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_84: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_85: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_86: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_87: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_88: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_89: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_90: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_91: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_92: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_93: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_94: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_95: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_96: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_97: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_98: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_99: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_100: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_101: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_102: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
t_1 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
t_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_3 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_4 = Tstrata_kernel_rules_Subject { f_0: t_2, f_1: t_3 };
t_5 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_4);
t_6 = t_5.f_0.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_7 = __f0.clone();
t_8 = t_5.f_1.clone();
t_9 = k_strata_kernel_transition_team_of_9e81689b_u(t_8, a1);
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstrata_types_Result_1c10e43d::C0(__f0) => {
v_10 = __f0.clone();
t_11 = t_5.f_1.clone();
t_12 = v_10.f_3.clone();
t_13 = k_std_set_elements_7ed4fff1(t_12);
t_14 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_11, t_13);
t_15 = t_14.f_0.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_16 = __f0.clone();
if (a3) != 0 {
t_17 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_18 = v_10.f_2.clone();
r_21 = k_std_set_insert_76d61f50_u(t_17, t_18, a2.clone());
} else {
t_19 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_20 = v_10.f_2.clone();
r_21 = k_std_set_remove_f37f5f55_u(t_19, t_20, a2.clone());
}
x_22 = r_21;
x_23 = Tstrata_types_TeamDef { f_2: x_22, ..v_10 };
t_24 = t_14.f_1.clone();
t_25 = t_24.f_0.clone();
x_26 = t_25.f_5.clone();
x_27 = k_strata_kernel_schema_TenantSchema_put_te_b4ec7810_u(x_26.clone(), x_23.clone());
if (a3) != 0 {
t_28 = t_14.f_1.clone();
t_29 = t_14.f_1.clone();
t_30 = t_29.f_0.clone();
t_31 = t_30.f_6.clone();
t_32 = k_strata_kernel_transition_require_duties__361bdafa_u(t_28, t_31, x_27.clone());
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_33 = __f0.clone();
t_34 = t_14.f_1.clone();
t_35 = t_34.f_0.clone();
t_36 = t_35.f_6.clone();
x_37 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(t_36, x_27, a2.clone());
if (a3) != 0 {
r_50 = t_14.f_1.clone();
} else {
t_38 = t_14.f_1.clone();
t_39 = t_38.f_4.clone();
t_40 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(a2.clone(), x_37.clone())) };
t_41 = { let mut __t = t_39; let __v = t_40; __nm_push("strata.kernel.transition.team_member", &mut __t, __v); __t };
x_42 = Tstrata_kernel_transition_Draft { f_4: t_41, ..t_38 };
t_43 = k_std_set_size_906a4d9b(x_37);
t_44 = Big::S(0i64);
t_45 = __nm_beq(t_43, t_44);
if (t_45) != 0 {
t_46 = x_42.f_5.clone();
t_47 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C1(a2)) };
t_48 = { let mut __t = t_46; let __v = t_47; __nm_push("strata.kernel.transition.team_member", &mut __t, __v); __t };
r_49 = Tstrata_kernel_transition_Draft { f_5: t_48, ..x_42 };
} else {
r_49 = x_42;
}
r_50 = r_49;
}
x_51 = r_50;
x_52 = k_strata_kernel_transition_put_team_8d487d2d_u(x_51, x_26, x_23);
t_53 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
t_54 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_53)) };
r_58 = Tstd_Tuple2_a1f209cb { f_0: t_54, f_1: x_52 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_55 = __f0.clone();
t_56 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_55)) };
t_57 = t_14.f_1.clone();
r_58 = Tstd_Tuple2_a1f209cb { f_0: t_56, f_1: t_57 };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_58;
} else {
t_59 = t_14.f_1.clone();
t_60 = t_14.f_1.clone();
t_61 = t_60.f_0.clone();
t_62 = t_61.f_6.clone();
t_63 = k_strata_kernel_transition_require_an_owne_0cfe2d36_u(t_59, t_62, x_27.clone());
{ let __nm_s = t_63;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_64 = __f0.clone();
t_65 = t_14.f_1.clone();
t_66 = t_65.f_0.clone();
t_67 = t_66.f_6.clone();
x_68 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(t_67, x_27, a2.clone());
if (a3) != 0 {
r_81 = t_14.f_1.clone();
} else {
t_69 = t_14.f_1.clone();
t_70 = t_69.f_4.clone();
t_71 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(a2.clone(), x_68.clone())) };
t_72 = { let mut __t = t_70; let __v = t_71; __nm_push("strata.kernel.transition.team_member", &mut __t, __v); __t };
x_73 = Tstrata_kernel_transition_Draft { f_4: t_72, ..t_69 };
t_74 = k_std_set_size_906a4d9b(x_68);
t_75 = Big::S(0i64);
t_76 = __nm_beq(t_74, t_75);
if (t_76) != 0 {
t_77 = x_73.f_5.clone();
t_78 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C1(a2)) };
t_79 = { let mut __t = t_77; let __v = t_78; __nm_push("strata.kernel.transition.team_member", &mut __t, __v); __t };
r_80 = Tstrata_kernel_transition_Draft { f_5: t_79, ..x_73 };
} else {
r_80 = x_73;
}
r_81 = r_80;
}
x_82 = r_81;
x_83 = k_strata_kernel_transition_put_team_8d487d2d_u(x_82, x_26, x_23);
t_84 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
t_85 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_84)) };
r_89 = Tstd_Tuple2_a1f209cb { f_0: t_85, f_1: x_83 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_86 = __f0.clone();
t_87 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_86)) };
t_88 = t_14.f_1.clone();
r_89 = Tstd_Tuple2_a1f209cb { f_0: t_87, f_1: t_88 };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_89;
}
r_94 = r_90;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_91 = __f0.clone();
t_92 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_91)) };
t_93 = t_14.f_1.clone();
r_94 = Tstd_Tuple2_a1f209cb { f_0: t_92, f_1: t_93 };
}
_ => {
__nm_trap();
}
}
}
r_98 = r_94;
}
__nm_Tstrata_types_Result_1c10e43d::C1(__f0) => {
v_95 = __f0.clone();
t_96 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_95)) };
t_97 = t_5.f_1.clone();
r_98 = Tstd_Tuple2_a1f209cb { f_0: t_96, f_1: t_97 };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_98;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_99 = __f0.clone();
t_100 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_99)) };
t_101 = t_5.f_1.clone();
r_102 = Tstd_Tuple2_a1f209cb { f_0: t_100, f_1: t_101 };
}
_ => {
__nm_trap();
}
}
}
return r_102;
}

pub fn k_strata_kernel_transition_team_of_9e81689b_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_TeamId) -> Tstrata_types_Result_1c10e43d {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_2: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_7: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut r_8: Tstrata_types_Result_1c10e43d = Tstrata_types_Result_1c10e43d::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = t_0.f_5.clone();
t_2 = k_strata_kernel_schema_TenantSchema_team_03cda6cd_u(t_1, a1.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_f234e490::C0 => {
t_3 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_4 = a1.f_0.clone();
t_5 = __nm_cat(&*(Arc::<str>::from("no team ")), &*(t_4));
t_6 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a0, t_3, t_5);
r_8 = Tstrata_types_Result_1c10e43d { v: Arc::new(__nm_Tstrata_types_Result_1c10e43d::C1(t_6)) };
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
v_7 = __f0.clone();
r_8 = Tstrata_types_Result_1c10e43d { v: Arc::new(__nm_Tstrata_types_Result_1c10e43d::C0(v_7)) };
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_transition_team_principal_7f05087d(mut a0: Tstrata_types_TeamId) -> Tstrata_types_PrincipalId {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = __nm_cat(&*(Arc::<str>::from("team:")), &*(t_0));
return Tstrata_types_PrincipalId { f_0: t_1 };
}

pub fn k_strata_kernel_transition_team_role_b7431923_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_TeamId, mut a2: Tstrata_types_RoleId, mut a3: u8) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_4: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_5: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_6: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_7: u8 = 0u8;
let mut t_8: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_9: Tstrata_types_Result_1c10e43d = Tstrata_types_Result_1c10e43d::__nm_zero();
let mut v_10: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_12: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_13: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_14: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_15: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_19: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_23: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_24: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_25: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_28: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_29: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_30: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_31: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_32: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_33: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_35: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_36: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_37: u8 = 0u8;
let mut x_38: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_39: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_40: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut r_41: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_42: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_43: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_44: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_45: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_46: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_47: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_48: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_49: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_50: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_51: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_52: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_53: u8 = 0u8;
let mut t_54: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_55: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_56: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_57: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_58: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_59: u64 = 0u64;
let mut t_60: u64 = 0u64;
let mut t_62: u8 = 0u8;
let mut t_63: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_64: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_65: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_66: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_67: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_68: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut r_71: u8 = 0u8;
let mut t_72: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_73: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut t_76: u8 = 0u8;
let mut t_77: u8 = 0u8;
let mut t_78: u8 = 0u8;
let mut t_79: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_80: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_81: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut r_82: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_83: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_84: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_85: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_86: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_87: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_88: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_89: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_90: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_91: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_92: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_93: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_94: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_95: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_96: u8 = 0u8;
let mut t_97: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_98: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_99: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_100: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_101: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_102: u64 = 0u64;
let mut t_103: u64 = 0u64;
let mut t_105: u8 = 0u8;
let mut t_106: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_107: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_108: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_109: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_110: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_111: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_112: Big = Big::default();
let mut t_113: Big = Big::default();
let mut r_114: u8 = 0u8;
let mut t_115: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_116: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_117: Big = Big::default();
let mut t_118: Big = Big::default();
let mut t_119: u8 = 0u8;
let mut t_120: u8 = 0u8;
let mut t_121: u8 = 0u8;
let mut t_122: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_123: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_124: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut r_125: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_126: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_127: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_128: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_129: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_130: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_131: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_132: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_133: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_134: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_135: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_136: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_137: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_138: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_139: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_140: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_141: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_142: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_143: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_144: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_145: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_146: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_147: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_148: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
t_1 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
t_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_3 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_4 = Tstrata_kernel_rules_Subject { f_0: t_2, f_1: t_3 };
t_5 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_4);
t_6 = t_5.f_0.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_7 = __f0.clone();
t_8 = t_5.f_1.clone();
t_9 = k_strata_kernel_transition_team_of_9e81689b_u(t_8, a1);
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstrata_types_Result_1c10e43d::C0(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_12 = t_5.f_1.clone();
t_13 = t_12.f_0.clone();
t_14 = t_13.f_5.clone();
t_15 = t_14.f_2.clone();
t_16 = k_std_map_has_17017063_u(t_11, t_15, a2.clone());
t_17 = ((t_16) ^ (1u8));
if (t_17) != 0 {
t_18 = t_5.f_1.clone();
t_19 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C7) };
t_20 = a2.f_0.clone();
t_21 = __nm_cat(&*(Arc::<str>::from("no role ")), &*(t_20));
t_22 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_18, t_19, t_21);
t_23 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_22)) };
t_24 = t_5.f_1.clone();
r_140 = Tstd_Tuple2_a1f209cb { f_0: t_23, f_1: t_24 };
} else {
t_25 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_26 = k_strata_types_RoleId_eq_72a603d0_u(a2.clone(), t_25);
if (t_26) != 0 {
t_27 = t_5.f_1.clone();
t_28 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_29 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_27, t_28, Arc::<str>::from("everyone already holds public"));
t_30 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_29)) };
t_31 = t_5.f_1.clone();
r_139 = Tstd_Tuple2_a1f209cb { f_0: t_30, f_1: t_31 };
} else {
t_32 = t_5.f_1.clone();
t_33 = Arc::new(Vec::<Tstrata_types_RoleId>::new());
t_34 = { let mut __t = t_33; let __v = a2.clone(); __nm_push("strata.kernel.transition.team_role", &mut __t, __v); __t };
t_35 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_32, t_34);
t_36 = t_35.f_0.clone();
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_37 = __f0.clone();
x_38 = v_10.f_3.clone();
if (a3) != 0 {
t_39 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_41 = k_std_set_insert_d807bca6_u(t_39, x_38, a2);
} else {
t_40 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_41 = k_std_set_remove_4e204902_u(t_40, x_38, a2);
}
x_42 = r_41;
x_43 = Tstrata_types_TeamDef { f_3: x_42, ..v_10.clone() };
t_44 = t_35.f_1.clone();
t_45 = t_44.f_0.clone();
x_46 = t_45.f_5.clone();
x_47 = k_strata_kernel_schema_TenantSchema_put_te_b4ec7810_u(x_46.clone(), x_43.clone());
if (a3) != 0 {
t_48 = t_35.f_1.clone();
t_49 = t_35.f_1.clone();
t_50 = t_49.f_0.clone();
t_51 = t_50.f_6.clone();
t_52 = k_strata_kernel_transition_require_duties__361bdafa_u(t_48, t_51, x_47.clone());
{ let __nm_s = t_52;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_53 = __f0.clone();
t_54 = v_10.f_2.clone();
t_55 = k_std_set_elements_46e3272e(t_54);
t_56 = t_35.f_1.clone();
t_57 = t_56;
t_59 = 0u64;
t_60 = (t_55.len() as u64);
'l_L_61: loop {
__nm_tick("strata.kernel.transition.team_role");
if ((((t_59) >= (t_60)) as u8)) != 0 {
break 'l_L_61;
} else {
}
t_58 = t_55[__nm_ix(t_59)].clone();
t_62 = ((a3) ^ (1u8));
t_63 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_64 = t_35.f_1.clone();
t_65 = t_64.f_0.clone();
t_66 = t_65.f_6.clone();
t_67 = k_std_map_get_30473c54_u(t_63, t_66, t_58.clone());
{ let __nm_s = t_67;
match &*__nm_s.v {
__nm_Tstd_Option_c3522f9c::C0 => {
r_71 = 1u8;
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_68 = __f0.clone();
t_69 = k_std_set_size_906a4d9b(v_68);
t_70 = Big::S(0i64);
r_71 = __nm_beq(t_69, t_70);
}
_ => {
__nm_trap();
}
}
}
t_72 = k_std_map_empty_de116854();
t_73 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(t_72, x_47.clone(), t_58.clone());
t_74 = k_std_set_size_906a4d9b(t_73);
t_75 = Big::S(0i64);
t_76 = __nm_beq(t_74, t_75);
t_77 = ((r_71) & (t_76));
t_78 = ((t_62) & (t_77));
if (t_78) != 0 {
t_79 = t_57.f_5.clone();
t_80 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C1(t_58)) };
t_81 = { let mut __t = t_79; let __v = t_80; __nm_push("strata.kernel.transition.team_role", &mut __t, __v); __t };
r_82 = Tstrata_kernel_transition_Draft { f_5: t_81, ..t_57 };
} else {
r_82 = t_57;
}
t_57 = r_82;
t_59 = (t_59).wrapping_add(1u64);
}
x_83 = t_57;
x_84 = k_strata_kernel_transition_put_team_8d487d2d_u(x_83, x_46, x_43);
t_85 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
t_86 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_85)) };
r_90 = Tstd_Tuple2_a1f209cb { f_0: t_86, f_1: x_84 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_87 = __f0.clone();
t_88 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_87)) };
t_89 = t_35.f_1.clone();
r_90 = Tstd_Tuple2_a1f209cb { f_0: t_88, f_1: t_89 };
}
_ => {
__nm_trap();
}
}
}
r_134 = r_90;
} else {
t_91 = t_35.f_1.clone();
t_92 = t_35.f_1.clone();
t_93 = t_92.f_0.clone();
t_94 = t_93.f_6.clone();
t_95 = k_strata_kernel_transition_require_an_owne_0cfe2d36_u(t_91, t_94, x_47.clone());
{ let __nm_s = t_95;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_96 = __f0.clone();
t_97 = v_10.f_2.clone();
t_98 = k_std_set_elements_46e3272e(t_97);
t_99 = t_35.f_1.clone();
t_100 = t_99;
t_102 = 0u64;
t_103 = (t_98.len() as u64);
'l_L_104: loop {
__nm_tick("strata.kernel.transition.team_role");
if ((((t_102) >= (t_103)) as u8)) != 0 {
break 'l_L_104;
} else {
}
t_101 = t_98[__nm_ix(t_102)].clone();
t_105 = ((a3) ^ (1u8));
t_106 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_107 = t_35.f_1.clone();
t_108 = t_107.f_0.clone();
t_109 = t_108.f_6.clone();
t_110 = k_std_map_get_30473c54_u(t_106, t_109, t_101.clone());
{ let __nm_s = t_110;
match &*__nm_s.v {
__nm_Tstd_Option_c3522f9c::C0 => {
r_114 = 1u8;
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_111 = __f0.clone();
t_112 = k_std_set_size_906a4d9b(v_111);
t_113 = Big::S(0i64);
r_114 = __nm_beq(t_112, t_113);
}
_ => {
__nm_trap();
}
}
}
t_115 = k_std_map_empty_de116854();
t_116 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(t_115, x_47.clone(), t_101.clone());
t_117 = k_std_set_size_906a4d9b(t_116);
t_118 = Big::S(0i64);
t_119 = __nm_beq(t_117, t_118);
t_120 = ((r_114) & (t_119));
t_121 = ((t_105) & (t_120));
if (t_121) != 0 {
t_122 = t_100.f_5.clone();
t_123 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C1(t_101)) };
t_124 = { let mut __t = t_122; let __v = t_123; __nm_push("strata.kernel.transition.team_role", &mut __t, __v); __t };
r_125 = Tstrata_kernel_transition_Draft { f_5: t_124, ..t_100 };
} else {
r_125 = t_100;
}
t_100 = r_125;
t_102 = (t_102).wrapping_add(1u64);
}
x_126 = t_100;
x_127 = k_strata_kernel_transition_put_team_8d487d2d_u(x_126, x_46, x_43);
t_128 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
t_129 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_128)) };
r_133 = Tstd_Tuple2_a1f209cb { f_0: t_129, f_1: x_127 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_130 = __f0.clone();
t_131 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_130)) };
t_132 = t_35.f_1.clone();
r_133 = Tstd_Tuple2_a1f209cb { f_0: t_131, f_1: t_132 };
}
_ => {
__nm_trap();
}
}
}
r_134 = r_133;
}
r_138 = r_134;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_135 = __f0.clone();
t_136 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_135)) };
t_137 = t_35.f_1.clone();
r_138 = Tstd_Tuple2_a1f209cb { f_0: t_136, f_1: t_137 };
}
_ => {
__nm_trap();
}
}
}
r_139 = r_138;
}
r_140 = r_139;
}
r_144 = r_140;
}
__nm_Tstrata_types_Result_1c10e43d::C1(__f0) => {
v_141 = __f0.clone();
t_142 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_141)) };
t_143 = t_5.f_1.clone();
r_144 = Tstd_Tuple2_a1f209cb { f_0: t_142, f_1: t_143 };
}
_ => {
__nm_trap();
}
}
}
r_148 = r_144;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_145 = __f0.clone();
t_146 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_145)) };
t_147 = t_5.f_1.clone();
r_148 = Tstd_Tuple2_a1f209cb { f_0: t_146, f_1: t_147 };
}
_ => {
__nm_trap();
}
}
}
return r_148;
}

pub fn k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(mut a0: u8) -> u32 {
return 8u32;
}

pub fn k_strata_kernel_triggers_MAX_DETAIL_7898f893(mut a0: u8) -> Big {
return Big::S(256i64);
}

pub fn k_strata_kernel_triggers_after_decision_22e27e8d_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_TransitionResult) -> Tstrata_types_Result_738e0f60 {
let mut t_17: Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8> = (Arc::new(|_p0: Tstrata_types_DeltaOp| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8>);
let mut t_18: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_34: Arc<dyn Fn(Tstrata_types_TriggerDef) -> u8> = (Arc::new(|_p0: Tstrata_types_TriggerDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerDef) -> u8>);
let mut t_35: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_36: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_37: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut v_38: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut r_39: Arc<Vec<Tstrata_types_TriggerDef>> = Arc::new(Vec::new());
let mut t_40: u8 = 0u8;
let mut t_41: u8 = 0u8;
let mut t_42: u8 = 0u8;
let mut t_43: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_44: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_45: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_46: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_47: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_65: Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8> = (Arc::new(|_p0: Tstrata_types_DeltaOp| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8>);
let mut t_66: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_67: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_68: u8 = 0u8;
let mut r_69: Tstd_Tuple2_5bad734d = Tstd_Tuple2_5bad734d::__nm_zero();
let mut x_70: Tstd_Tuple2_5bad734d = Tstd_Tuple2_5bad734d::__nm_zero();
let mut t_71: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_72: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_73: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_74: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_75: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_76: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_77: u32 = 0u32;
let mut r_78: u32 = 0u32;
let mut x_79: u32 = 0u32;
let mut t_80: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_81: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_82: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_83: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut t_84: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut t_85: Tstrata_types_DomainEvent = Tstrata_types_DomainEvent::__nm_zero();
let mut t_86: u64 = 0u64;
let mut t_87: u64 = 0u64;
let mut v_89: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_90: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_91: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_92: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_93: u8 = 0u8;
let mut t_94: u8 = 0u8;
let mut t_95: Arc<Vec<Tstrata_types_TriggerDef>> = Arc::new(Vec::new());
let mut t_96: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut t_97: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut t_98: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_99: u64 = 0u64;
let mut t_100: u64 = 0u64;
let mut v_102: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_103: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut t_104: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_105: u8 = 0u8;
let mut t_106: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_107: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_108: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_109: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_110: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_111: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_112: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_113: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_114: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut r_115: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut v_116: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_117: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut r_118: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut v_119: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_120: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut r_121: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut v_122: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_123: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut v_124: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_125: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_126: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_127: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_128: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_129: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_130: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_131: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_132: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_133: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_134: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_135: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
t_17 = { (Arc::new(move |_a0: Tstrata_types_DeltaOp| -> u8 { k_strata_kernel_triggers_after_decision_22e27e8d_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8>) };
t_18 = a2.f_0.clone();
t_19 = t_18.f_5.clone();
t_20 = k_std_array_any_69b704ff_u(t_17, t_19);
t_21 = ((t_20) ^ (1u8));
t_34 = { let __c0 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_TriggerDef| -> u8 { k_strata_kernel_triggers_after_decision_22e27e8d_u_l_22(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TriggerDef) -> u8>) };
t_35 = a0.f_0.clone();
t_36 = t_35.f_5.clone();
t_37 = t_36.f_10.clone();
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_39 = Arc::new(Vec::<Tstrata_types_TriggerDef>::new());
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_38 = __f0.clone();
r_39 = k_std_map_values_bef05adb(v_38);
}
_ => {
__nm_trap();
}
}
}
t_40 = k_std_array_any_ce61b426_u(t_34, r_39);
t_41 = ((t_40) ^ (1u8));
t_42 = ((t_21) & (t_41));
if (t_42) != 0 {
r_135 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(a2)) };
} else {
t_43 = a0.f_0.clone();
t_44 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(t_43)) };
t_45 = a2.f_0.clone();
t_46 = k_strata_kernel_transition_apply_delta_42a1018f_u(t_44, t_45);
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_47 = __f0.clone();
t_65 = { (Arc::new(move |_a0: Tstrata_types_DeltaOp| -> u8 { k_strata_kernel_triggers_after_decision_22e27e8d_u_l_48(_a0) }) as Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8>) };
t_66 = a2.f_0.clone();
t_67 = t_66.f_5.clone();
t_68 = k_std_array_any_69b704ff_u(t_65, t_67);
if (t_68) != 0 {
r_69 = k_strata_kernel_triggers_suspend_lost_c4a241bb_u(v_47, a1.clone(), a2);
} else {
r_69 = Tstd_Tuple2_5bad734d { f_0: v_47, f_1: a2 };
}
x_70 = r_69;
t_71 = x_70.f_0.clone();
t_72 = t_71.f_5.clone();
t_73 = t_72.f_10.clone();
{ let __nm_s = t_73;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
t_74 = x_70.f_1.clone();
r_132 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_74)) };
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_75 = __f0.clone();
t_76 = a1.f_8.clone();
{ let __nm_s = t_76;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_78 = 0u32;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_77 = __f0.clone();
r_78 = v_77;
}
_ => {
__nm_trap();
}
}
}
x_79 = r_78;
t_80 = x_70.f_1.clone();
t_81 = t_80.f_1.clone();
t_82 = Arc::new(Vec::<Tstrata_types_Effect>::new());
t_83 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C0(t_82)) };
t_84 = t_83;
t_86 = 0u64;
t_87 = (t_81.len() as u64);
'l_L_88: loop {
__nm_tick("strata.kernel.triggers.after_decision");
if ((((t_86) >= (t_87)) as u8)) != 0 {
break 'l_L_88;
} else {
}
t_85 = t_81[__nm_ix(t_86)].clone();
{ let __nm_s = t_84;
match &*__nm_s.v {
__nm_Tstrata_types_Result_90c6d74e::C0(__f0) => {
v_89 = __f0.clone();
t_90 = t_85.f_0.clone();
t_91 = x_70.f_0.clone();
t_92 = t_91.f_0.clone();
t_93 = k_strata_types_TenantId_eq_dc38ce95_u(t_90, t_92);
t_94 = ((t_93) ^ (1u8));
if (t_94) != 0 {
r_121 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C0(v_89)) };
} else {
t_95 = k_std_map_values_bef05adb(v_75.clone());
t_96 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C0(v_89)) };
t_97 = t_96;
t_99 = 0u64;
t_100 = (t_95.len() as u64);
'l_L_101: loop {
__nm_tick("strata.kernel.triggers.after_decision");
if ((((t_99) >= (t_100)) as u8)) != 0 {
break 'l_L_101;
} else {
}
t_98 = t_95[__nm_ix(t_99)].clone();
{ let __nm_s = t_97;
match &*__nm_s.v {
__nm_Tstrata_types_Result_90c6d74e::C0(__f0) => {
v_102 = __f0.clone();
t_103 = t_98.f_1.clone();
t_104 = t_85.f_6.clone();
t_105 = k_strata_kernel_triggers_matches_32fba31e_u(t_103, t_104);
if (t_105) != 0 {
t_106 = x_70.f_0.clone();
t_107 = a0.f_1.clone();
t_108 = Tstrata_kernel_rules_Lookup { f_0: t_106, f_1: t_107 };
t_109 = x_70.f_0.clone();
t_110 = t_109.f_5.clone();
t_111 = k_strata_kernel_triggers_decide_ed5e35e5_u(t_108, t_110, a1.clone(), x_79, t_85.clone(), t_98);
{ let __nm_s = t_111;
match &*__nm_s.v {
__nm_Tstrata_types_Result_435492ef::C0(__f0) => {
v_112 = __f0.clone();
{ let __nm_s = v_112;
match &*__nm_s.v {
__nm_Tstd_Option_2353a9db::C0 => {
r_115 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C0(v_102)) };
}
__nm_Tstd_Option_2353a9db::C1(__f0) => {
v_113 = __f0.clone();
t_114 = { let mut __t = v_102; let __v = v_113; __nm_push("strata.kernel.triggers.after_decision", &mut __t, __v); __t };
r_115 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C0(t_114)) };
}
_ => {
__nm_trap();
}
}
}
r_117 = r_115;
}
__nm_Tstrata_types_Result_435492ef::C1(__f0) => {
v_116 = __f0.clone();
r_117 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C1(v_116)) };
}
_ => {
__nm_trap();
}
}
}
r_118 = r_117;
} else {
r_118 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C0(v_102)) };
}
r_120 = r_118;
}
__nm_Tstrata_types_Result_90c6d74e::C1(__f0) => {
v_119 = __f0.clone();
r_120 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
t_97 = r_120;
t_99 = (t_99).wrapping_add(1u64);
}
r_121 = t_97;
}
r_123 = r_121;
}
__nm_Tstrata_types_Result_90c6d74e::C1(__f0) => {
v_122 = __f0.clone();
r_123 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C1(v_122)) };
}
_ => {
__nm_trap();
}
}
}
t_84 = r_123;
t_86 = (t_86).wrapping_add(1u64);
}
{ let __nm_s = t_84;
match &*__nm_s.v {
__nm_Tstrata_types_Result_90c6d74e::C0(__f0) => {
v_124 = __f0.clone();
t_125 = x_70.f_1.clone();
t_126 = x_70.f_1.clone();
t_127 = t_126.f_2.clone();
t_128 = k_std_array_concat_2bf125dc_u(t_127, v_124);
t_129 = Tstrata_types_TransitionResult { f_2: t_128, ..t_125 };
r_131 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_129)) };
}
__nm_Tstrata_types_Result_90c6d74e::C1(__f0) => {
v_130 = __f0.clone();
r_131 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_130)) };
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
r_134 = r_132;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_133 = __f0.clone();
r_134 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_133)) };
}
_ => {
__nm_trap();
}
}
}
r_135 = r_134;
}
return r_135;
}

pub fn k_strata_kernel_triggers_after_decision_22e27e8d_u_l_0(mut a0: Tstrata_types_DeltaOp) -> u8 {
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_4: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_5: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_8: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_9: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_10: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_13: u64 = 0u64;
let mut v_14: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_15: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_16: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_1 = __f0.clone();
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_2 = __f0.clone();
r_16 = 1u8;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
r_16 = 1u8;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_5 = __f0.clone();
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_8 = __f0.clone();
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_14 = __f0.clone();
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_15 = __f0.clone();
r_16 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

pub fn k_strata_kernel_triggers_after_decision_22e27e8d_u_l_22(mut cp_31: Tstrata_types_TransitionResult, mut a0: Tstrata_types_TriggerDef) -> u8 {
let mut t_23: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_24: u8 = 0u8;
let mut r_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_30: Arc<dyn Fn(Tstrata_types_DomainEvent) -> u8> = (Arc::new(|_p0: Tstrata_types_DomainEvent| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> u8>);
let mut t_32: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_33: u8 = 0u8;
t_23 = a0.f_4.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_25 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_24 = __f0.clone();
r_25 = v_24;
}
_ => {
__nm_trap();
}
}
}
t_26 = ((r_25) ^ (1u8));
t_30 = { let __c0 = a0.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_DomainEvent| -> u8 { k_strata_kernel_triggers_after_decision_22e27e8d_u_l_27(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> u8>) };
t_32 = cp_31.f_1.clone();
t_33 = k_std_array_any_3e685ef3_u(t_30, t_32);
return ((t_26) & (t_33));
}

pub fn k_strata_kernel_triggers_after_decision_22e27e8d_u_l_27(mut cp_28: Tstrata_types_TriggerEvent, mut a0: Tstrata_types_DomainEvent) -> u8 {
let mut t_29: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
t_29 = a0.f_6.clone();
return k_strata_kernel_triggers_matches_32fba31e_u(cp_28, t_29);
}

pub fn k_strata_kernel_triggers_after_decision_22e27e8d_u_l_48(mut a0: Tstrata_types_DeltaOp) -> u8 {
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut v_50: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_51: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_52: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_53: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_56: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_57: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_58: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_59: Arc<str> = Arc::<str>::from("");
let mut v_60: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_61: u64 = 0u64;
let mut v_62: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_63: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_64: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_49 = __f0.clone();
r_64 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_50 = __f0.clone();
r_64 = 1u8;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_64 = 1u8;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_53 = __f0.clone();
r_64 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_64 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_56 = __f0.clone();
r_64 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
v_59 = __f2.clone();
r_64 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_60 = __f0.clone();
v_61 = __f1.clone();
r_64 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_62 = __f0.clone();
r_64 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_63 = __f0.clone();
r_64 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_64;
}

pub fn k_strata_kernel_triggers_append_events_7113587c_u(mut a0: Tstrata_types_TransitionResult, mut a1: Tstrata_types_Context, mut a2: Arc<Vec<Tstrata_types_EventBody>>) -> Tstrata_types_TransitionResult {
let mut t_0: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_1: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut t_5: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: Big = Big::default();
let mut t_8: u64 = 0u64;
let mut x_9: u64 = 0u64;
let mut t_10: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_11: Big = Big::default();
let mut t_12: Tstd_Tuple2_13075b9b = Tstd_Tuple2_13075b9b::__nm_zero();
let mut t_13: Tstd_Tuple2_13075b9b = Tstd_Tuple2_13075b9b::__nm_zero();
let mut t_14: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: u8 = 0u8;
let mut v_19: u64 = 0u64;
let mut v_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_21: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut v_22: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut r_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut r_29: Tstd_Tuple2_13075b9b = Tstd_Tuple2_13075b9b::__nm_zero();
let mut x_30: Big = Big::default();
let mut t_31: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_32: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_33: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_34: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut x_36: Tstrata_types_DomainEvent = Tstrata_types_DomainEvent::__nm_zero();
let mut t_37: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_38: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_39: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_40: u64 = 0u64;
let mut t_41: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_42: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_43: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_46: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_47: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_49: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
t_0 = a0;
t_2 = 0u64;
t_3 = (a2.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.triggers.append_events");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a2[__nm_ix(t_2)].clone();
t_5 = t_0.f_0.clone();
t_6 = t_5.f_4.clone();
t_7 = Big::S(1i64);
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_7.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.append_events", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_8 = ((__nm_btos(t_7)) as u64);
x_9 = (t_6).wrapping_add(t_8);
t_10 = t_0.f_2.clone();
t_11 = Big::S(0i64);
t_12 = Tstd_Tuple2_13075b9b { f_0: t_11, f_1: 1u8 };
t_13 = t_12;
t_15 = 0u64;
t_16 = (t_10.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.triggers.append_events");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = t_10[__nm_ix(t_15)].clone();
t_18 = t_13.f_1.clone();
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstrata_types_Effect::C0(__f0) => {
v_19 = __f0.clone();
r_23 = 1u8;
}
__nm_Tstrata_types_Effect::C1(__f0) => {
v_20 = __f0.clone();
r_23 = 0u8;
}
__nm_Tstrata_types_Effect::C2(__f0) => {
v_21 = __f0.clone();
r_23 = 0u8;
}
__nm_Tstrata_types_Effect::C3(__f0) => {
v_22 = __f0.clone();
r_23 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_24 = ((t_18) & (r_23));
if (t_24) != 0 {
t_25 = t_13.f_0.clone();
t_26 = Big::S(1i64);
t_27 = __nm_badd(t_25, t_26);
r_29 = Tstd_Tuple2_13075b9b { f_0: t_27, f_1: 1u8 };
} else {
t_28 = t_13.f_0.clone();
r_29 = Tstd_Tuple2_13075b9b { f_0: t_28, f_1: 0u8 };
}
t_13 = r_29;
t_15 = (t_15).wrapping_add(1u64);
}
x_30 = t_13.f_0.clone();
t_31 = t_5.f_0.clone();
t_32 = t_5.f_2.clone();
t_33 = a1.f_3.clone();
t_34 = a1.f_1.clone();
t_35 = a1.f_4.clone();
x_36 = Tstrata_types_DomainEvent { f_0: t_31, f_1: x_9, f_2: t_32, f_3: t_33, f_4: t_34, f_5: t_35, f_6: t_1 };
t_37 = t_5.f_0.clone();
t_38 = t_5.f_1.clone();
t_39 = t_5.f_2.clone();
t_40 = t_5.f_3.clone();
t_41 = t_5.f_5.clone();
t_42 = Tstrata_types_StateDelta { f_0: t_37, f_1: t_38, f_2: t_39, f_3: t_40, f_4: x_9, f_5: t_41 };
t_43 = t_0.f_1.clone();
t_44 = { let mut __t = t_43; let __v = x_36; __nm_push("strata.kernel.triggers.append_events", &mut __t, __v); __t };
t_45 = t_0.f_2.clone();
t_46 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C0(x_9)) };
t_47 = k_std_array_insert_at_1cf64242_u(t_45, x_30, t_46);
t_48 = t_0.f_3.clone();
t_49 = t_0.f_4.clone();
t_0 = Tstrata_types_TransitionResult { f_0: t_42, f_1: t_44, f_2: t_47, f_3: t_48, f_4: t_49 };
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_Context, mut a3: u32, mut a4: Tstrata_types_DomainEvent, mut a5: Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef {
let mut x_0: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_1: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
let mut x_4: u8 = 0u8;
let mut t_5: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_6: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_7: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_9: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_10: Tstd_Option_83b42bd5 = Tstd_Option_83b42bd5::__nm_zero();
let mut t_11: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_12: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_15: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_21: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_22: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_23: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_24: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_25: u8 = 0u8;
let mut t_26: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_27: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_28: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_29: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_30: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_31: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_32: Tstrata_types_Result_cd1932ba = Tstrata_types_Result_cd1932ba::__nm_zero();
let mut v_33: Tstd_Option_552c482f = Tstd_Option_552c482f::__nm_zero();
let mut t_34: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_35: Tstrata_kernel_triggers_Scopes = Tstrata_kernel_triggers_Scopes::__nm_zero();
let mut t_36: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut x_37: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_38: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_39: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_40: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_41: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_42: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_43: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_44: u32 = 0u32;
let mut t_45: u8 = 0u8;
let mut t_46: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_47: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_48: u64 = 0u64;
let mut t_49: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_50: Big = Big::default();
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: u32 = 0u32;
let mut t_53: Big = Big::default();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_60: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_61: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_62: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_63: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_64: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_65: u64 = 0u64;
let mut t_66: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_67: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_68: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_69: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_70: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_71: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_72: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_73: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_74: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_75: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_76: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_77: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_78: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_79: u8 = 0u8;
let mut t_80: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_81: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_82: u64 = 0u64;
let mut t_83: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_84: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_90: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_91: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_92: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_93: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_94: u64 = 0u64;
let mut t_95: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_96: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_97: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_98: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_99: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_102: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_103: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_104: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_105: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_106: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_107: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_108: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_109: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_110: u64 = 0u64;
let mut t_111: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_112: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_118: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_119: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_120: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_121: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_122: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_123: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_126: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_127: u64 = 0u64;
let mut t_128: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_129: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_136: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_137: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_138: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_139: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_140: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_141: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_142: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_143: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_144: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_145: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_146: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_147: u8 = 0u8;
let mut t_148: u32 = 0u32;
let mut t_149: u8 = 0u8;
let mut t_150: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_151: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_152: u64 = 0u64;
let mut t_153: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_154: Big = Big::default();
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: u32 = 0u32;
let mut t_157: Big = Big::default();
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_164: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_165: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_166: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_167: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_168: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_169: u64 = 0u64;
let mut t_170: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_171: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_172: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_173: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_174: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_175: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_176: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_177: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_178: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_179: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_180: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_181: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_182: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_183: u8 = 0u8;
let mut t_184: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_185: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_186: u64 = 0u64;
let mut t_187: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_188: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Arc<str> = Arc::<str>::from("");
let mut t_191: Arc<str> = Arc::<str>::from("");
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_194: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_195: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_196: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_197: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_198: u64 = 0u64;
let mut t_199: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_200: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_201: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_202: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_203: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_204: Arc<str> = Arc::<str>::from("");
let mut t_205: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_206: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_207: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_208: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_209: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_210: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_211: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_212: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_213: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_214: u64 = 0u64;
let mut t_215: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_216: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_217: Arc<str> = Arc::<str>::from("");
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_222: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_223: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_224: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_225: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_226: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_227: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_230: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_231: u64 = 0u64;
let mut t_232: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_233: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_234: Arc<str> = Arc::<str>::from("");
let mut t_235: Arc<str> = Arc::<str>::from("");
let mut t_236: Arc<str> = Arc::<str>::from("");
let mut t_237: Arc<str> = Arc::<str>::from("");
let mut t_238: Arc<str> = Arc::<str>::from("");
let mut t_239: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_240: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_241: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_242: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_243: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_244: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_245: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_246: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut t_247: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_248: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_249: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_250: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_251: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_252: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_253: u64 = 0u64;
let mut t_254: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_255: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Arc<str> = Arc::<str>::from("");
let mut t_258: Arc<str> = Arc::<str>::from("");
let mut t_259: Arc<str> = Arc::<str>::from("");
let mut t_260: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_261: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_262: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_263: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_264: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_265: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_266: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_267: Arc<str> = Arc::<str>::from("");
let mut t_268: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_269: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_270: u64 = 0u64;
let mut t_271: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_272: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_273: Arc<str> = Arc::<str>::from("");
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut t_275: Arc<str> = Arc::<str>::from("");
let mut t_276: Arc<str> = Arc::<str>::from("");
let mut t_277: Arc<str> = Arc::<str>::from("");
let mut t_278: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_279: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_280: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_281: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_282: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_283: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_284: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_285: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_286: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_287: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut t_288: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_289: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_290: u64 = 0u64;
let mut t_291: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_292: Arc<str> = Arc::<str>::from("");
let mut t_293: Arc<str> = Arc::<str>::from("");
let mut t_294: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_295: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_296: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_297: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_298: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_299: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_300: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_301: u64 = 0u64;
let mut t_302: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_303: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_304: Arc<str> = Arc::<str>::from("");
let mut t_305: Arc<str> = Arc::<str>::from("");
let mut t_306: Arc<str> = Arc::<str>::from("");
let mut t_307: Arc<str> = Arc::<str>::from("");
let mut t_308: Arc<str> = Arc::<str>::from("");
let mut t_309: Arc<str> = Arc::<str>::from("");
let mut t_310: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_311: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_312: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_313: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_314: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_315: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
x_0 = a2.f_3.clone();
t_1 = a5.f_4.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_2 = __f0.clone();
r_3 = v_2;
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
if (x_4) != 0 {
t_5 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C0) };
r_315 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_5)) };
} else {
t_6 = a1.f_11.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_10 = Tstd_Option_83b42bd5 { v: Arc::new(__nm_Tstd_Option_83b42bd5::C0) };
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_7 = __f0.clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_9 = a5.f_3.clone();
r_10 = k_std_map_get_6bbdd595_u(t_8, v_7, t_9);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_10;
match &*__nm_s.v {
__nm_Tstd_Option_83b42bd5::C0 => {
t_11 = a5.f_0.clone();
t_12 = a5.f_3.clone();
t_13 = a4.f_1.clone();
t_14 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C4) };
t_15 = a5.f_3.clone();
t_16 = t_15.f_0.clone();
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(" does not exist")));
t_18 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_17));
t_19 = k_strata_kernel_triggers_detail_7631d0fc(t_18);
t_20 = Tstrata_types_AutomationDecline { f_0: t_11, f_1: t_12, f_2: t_13, f_3: a3, f_4: t_14, f_5: t_19 };
t_21 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_20)) };
t_22 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_21)) };
r_314 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_22)) };
}
__nm_Tstd_Option_83b42bd5::C1(__f0) => {
v_23 = __f0.clone();
t_24 = v_23.f_8.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
t_25 = k_strata_kernel_activation_is_active_34143fdf(v_23.clone());
if (t_25) != 0 {
t_26 = v_23.f_0.clone();
t_27 = k_strata_kernel_automation_automation_prin_d898dc0a(t_26);
x_28 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(t_27)) };
t_29 = a0.f_0.clone();
x_30 = k_strata_kernel_rules_roles_of_b70b3808_u(t_29, x_28.clone());
t_31 = a4.f_6.clone();
t_32 = k_strata_kernel_triggers_scopes_1ea1b1f9_u(a0.clone(), x_28.clone(), x_0.clone(), t_31);
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstrata_types_Result_cd1932ba::C0(__f0) => {
v_33 = __f0.clone();
{ let __nm_s = v_33;
match &*__nm_s.v {
__nm_Tstd_Option_552c482f::C0 => {
t_34 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C0) };
r_285 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_34)) };
}
__nm_Tstd_Option_552c482f::C1(__f0) => {
v_35 = __f0.clone();
t_36 = a5.f_1.clone();
x_37 = k_strata_kernel_triggers_event_params_f9461f6b_u(a4.clone(), a3, t_36);
t_38 = v_35.f_0.clone();
t_39 = v_35.f_1.clone();
t_40 = v_35.f_2.clone();
t_41 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0.clone())) };
x_42 = Tstrata_kernel_expr_Env { f_0: t_38, f_1: t_39, f_2: t_40, f_3: x_37.clone(), f_4: x_0.clone(), f_5: x_28.clone(), f_6: x_30.clone(), f_7: t_41 };
t_43 = a5.f_2.clone();
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_44 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_45 = (((a3) > (t_44)) as u8);
if (t_45) != 0 {
t_46 = a5.f_0.clone();
t_47 = a5.f_3.clone();
t_48 = a4.f_1.clone();
t_49 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C0) };
t_50 = __nm_bofu(((a3) as u128));
t_51 = __nm_bdec(t_50);
t_52 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_53 = __nm_bofu(((t_52) as u128));
t_54 = __nm_bdec(t_53);
t_55 = __nm_cat(&*(Arc::<str>::from(" is past the hop limit of ")), &*(t_54));
t_56 = __nm_cat(&*(t_51), &*(t_55));
t_57 = __nm_cat(&*(Arc::<str>::from("hop ")), &*(t_56));
t_58 = k_strata_kernel_triggers_detail_7631d0fc(t_57);
t_59 = Tstrata_types_AutomationDecline { f_0: t_46, f_1: t_47, f_2: t_48, f_3: a3, f_4: t_49, f_5: t_58 };
t_60 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_59)) };
t_61 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_60)) };
r_142 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_61)) };
} else {
t_62 = v_23.f_3.clone();
{ let __nm_s = t_62;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_63 = a5.f_0.clone();
t_64 = v_23.f_0.clone();
t_65 = a4.f_1.clone();
t_66 = v_23.f_0.clone();
t_67 = k_strata_kernel_automation_automation_prin_d898dc0a(t_66);
t_68 = v_23.f_6.clone();
t_69 = a1.f_0.clone();
t_70 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_71 = Tstrata_types_AutomationStart { f_0: t_63, f_1: t_64, f_2: t_65, f_3: a3, f_4: t_67, f_5: t_68, f_6: t_69, f_7: t_70, f_8: x_37 };
t_72 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_71)) };
t_73 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_72)) };
r_141 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_73)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_74 = __f0.clone();
t_75 = k_strata_kernel_triggers_unreadable_f6205e6d_u(a0, x_28, x_30, x_0, v_74.clone(), v_35);
{ let __nm_s = t_75;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6ca7fa5c::C0(__f0) => {
v_76 = __f0.clone();
{ let __nm_s = v_76;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_77 = k_strata_kernel_expr_eval_1a19cd7b_u(v_74.clone(), x_42.clone());
{ let __nm_s = t_77;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_78 = __f0.clone();
t_79 = k_strata_kernel_types_Value_is_null_1f043704(v_78.clone());
if (t_79) != 0 {
t_80 = a5.f_0.clone();
t_81 = a5.f_3.clone();
t_82 = a4.f_1.clone();
t_83 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
t_84 = v_23.f_0.clone();
t_85 = t_84.f_0.clone();
t_86 = __nm_cat(&*(t_85), &*(Arc::<str>::from(" is null")));
t_87 = __nm_cat(&*(Arc::<str>::from("the run key of automation ")), &*(t_86));
t_88 = k_strata_kernel_triggers_detail_7631d0fc(t_87);
t_89 = Tstrata_types_AutomationDecline { f_0: t_80, f_1: t_81, f_2: t_82, f_3: a3, f_4: t_83, f_5: t_88 };
t_90 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_89)) };
t_91 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_90)) };
r_105 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_91)) };
} else {
t_92 = a5.f_0.clone();
t_93 = v_23.f_0.clone();
t_94 = a4.f_1.clone();
t_95 = v_23.f_0.clone();
t_96 = k_strata_kernel_automation_automation_prin_d898dc0a(t_95);
t_97 = v_23.f_6.clone();
t_98 = a1.f_0.clone();
t_99 = k_strata_kernel_json_types_Value_9f8198f0(v_78);
t_100 = k_strata_kernel_canon_hash_of_d98d0076(t_99);
t_101 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_100)) };
t_102 = Tstrata_types_AutomationStart { f_0: t_92, f_1: t_93, f_2: t_94, f_3: a3, f_4: t_96, f_5: t_97, f_6: t_98, f_7: t_101, f_8: x_37 };
t_103 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_102)) };
t_104 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_103)) };
r_105 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_104)) };
}
r_123 = r_105;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_106 = __f0.clone();
t_107 = k_strata_kernel_expr_missing_d44c9965_u(v_74, x_42);
{ let __nm_s = t_107;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_108 = a5.f_0.clone();
t_109 = a5.f_3.clone();
t_110 = a4.f_1.clone();
t_111 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
t_112 = v_23.f_0.clone();
t_113 = t_112.f_0.clone();
t_114 = __nm_cat(&*(t_113), &*(Arc::<str>::from(" cannot be evaluated")));
t_115 = __nm_cat(&*(Arc::<str>::from("the run key of automation ")), &*(t_114));
t_116 = k_strata_kernel_triggers_detail_7631d0fc(t_115);
t_117 = Tstrata_types_AutomationDecline { f_0: t_108, f_1: t_109, f_2: t_110, f_3: a3, f_4: t_111, f_5: t_116 };
t_118 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_117)) };
t_119 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_118)) };
r_122 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_119)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_120 = __f0.clone();
t_121 = k_strata_kernel_rules_insufficient_f1fa08ec(v_120);
r_122 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_121)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_122;
}
_ => {
__nm_trap();
}
}
}
r_138 = r_123;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_124 = __f0.clone();
t_125 = a5.f_0.clone();
t_126 = a5.f_3.clone();
t_127 = a4.f_1.clone();
t_128 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
t_129 = v_23.f_0.clone();
t_130 = t_129.f_0.clone();
t_131 = __nm_cat(&*(Arc::<str>::from(" ")), &*(v_124));
t_132 = __nm_cat(&*(t_130), &*(t_131));
t_133 = __nm_cat(&*(Arc::<str>::from("the run key of automation ")), &*(t_132));
t_134 = k_strata_kernel_triggers_detail_7631d0fc(t_133);
t_135 = Tstrata_types_AutomationDecline { f_0: t_125, f_1: t_126, f_2: t_127, f_3: a3, f_4: t_128, f_5: t_134 };
t_136 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_135)) };
t_137 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_136)) };
r_138 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_137)) };
}
_ => {
__nm_trap();
}
}
}
r_140 = r_138;
}
__nm_Tstrata_types_Result_6ca7fa5c::C1(__f0) => {
v_139 = __f0.clone();
r_140 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(v_139)) };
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
r_142 = r_141;
}
r_284 = r_142;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_143 = __f0.clone();
t_144 = k_strata_kernel_triggers_unreadable_f6205e6d_u(a0.clone(), x_28.clone(), x_30.clone(), x_0.clone(), v_143.clone(), v_35.clone());
{ let __nm_s = t_144;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6ca7fa5c::C0(__f0) => {
v_145 = __f0.clone();
{ let __nm_s = v_145;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_146 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_143.clone(), x_42.clone());
{ let __nm_s = t_146;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_147 = __f0.clone();
if (v_147) != 0 {
t_148 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_149 = (((a3) > (t_148)) as u8);
if (t_149) != 0 {
t_150 = a5.f_0.clone();
t_151 = a5.f_3.clone();
t_152 = a4.f_1.clone();
t_153 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C0) };
t_154 = __nm_bofu(((a3) as u128));
t_155 = __nm_bdec(t_154);
t_156 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_157 = __nm_bofu(((t_156) as u128));
t_158 = __nm_bdec(t_157);
t_159 = __nm_cat(&*(Arc::<str>::from(" is past the hop limit of ")), &*(t_158));
t_160 = __nm_cat(&*(t_155), &*(t_159));
t_161 = __nm_cat(&*(Arc::<str>::from("hop ")), &*(t_160));
t_162 = k_strata_kernel_triggers_detail_7631d0fc(t_161);
t_163 = Tstrata_types_AutomationDecline { f_0: t_150, f_1: t_151, f_2: t_152, f_3: a3, f_4: t_153, f_5: t_162 };
t_164 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_163)) };
t_165 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_164)) };
r_246 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_165)) };
} else {
t_166 = v_23.f_3.clone();
{ let __nm_s = t_166;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_167 = a5.f_0.clone();
t_168 = v_23.f_0.clone();
t_169 = a4.f_1.clone();
t_170 = v_23.f_0.clone();
t_171 = k_strata_kernel_automation_automation_prin_d898dc0a(t_170);
t_172 = v_23.f_6.clone();
t_173 = a1.f_0.clone();
t_174 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_175 = Tstrata_types_AutomationStart { f_0: t_167, f_1: t_168, f_2: t_169, f_3: a3, f_4: t_171, f_5: t_172, f_6: t_173, f_7: t_174, f_8: x_37 };
t_176 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_175)) };
t_177 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_176)) };
r_245 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_177)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_178 = __f0.clone();
t_179 = k_strata_kernel_triggers_unreadable_f6205e6d_u(a0, x_28, x_30, x_0, v_178.clone(), v_35);
{ let __nm_s = t_179;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6ca7fa5c::C0(__f0) => {
v_180 = __f0.clone();
{ let __nm_s = v_180;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_181 = k_strata_kernel_expr_eval_1a19cd7b_u(v_178.clone(), x_42.clone());
{ let __nm_s = t_181;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_182 = __f0.clone();
t_183 = k_strata_kernel_types_Value_is_null_1f043704(v_182.clone());
if (t_183) != 0 {
t_184 = a5.f_0.clone();
t_185 = a5.f_3.clone();
t_186 = a4.f_1.clone();
t_187 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
t_188 = v_23.f_0.clone();
t_189 = t_188.f_0.clone();
t_190 = __nm_cat(&*(t_189), &*(Arc::<str>::from(" is null")));
t_191 = __nm_cat(&*(Arc::<str>::from("the run key of automation ")), &*(t_190));
t_192 = k_strata_kernel_triggers_detail_7631d0fc(t_191);
t_193 = Tstrata_types_AutomationDecline { f_0: t_184, f_1: t_185, f_2: t_186, f_3: a3, f_4: t_187, f_5: t_192 };
t_194 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_193)) };
t_195 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_194)) };
r_209 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_195)) };
} else {
t_196 = a5.f_0.clone();
t_197 = v_23.f_0.clone();
t_198 = a4.f_1.clone();
t_199 = v_23.f_0.clone();
t_200 = k_strata_kernel_automation_automation_prin_d898dc0a(t_199);
t_201 = v_23.f_6.clone();
t_202 = a1.f_0.clone();
t_203 = k_strata_kernel_json_types_Value_9f8198f0(v_182);
t_204 = k_strata_kernel_canon_hash_of_d98d0076(t_203);
t_205 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_204)) };
t_206 = Tstrata_types_AutomationStart { f_0: t_196, f_1: t_197, f_2: t_198, f_3: a3, f_4: t_200, f_5: t_201, f_6: t_202, f_7: t_205, f_8: x_37 };
t_207 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_206)) };
t_208 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_207)) };
r_209 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_208)) };
}
r_227 = r_209;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_210 = __f0.clone();
t_211 = k_strata_kernel_expr_missing_d44c9965_u(v_178, x_42);
{ let __nm_s = t_211;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_212 = a5.f_0.clone();
t_213 = a5.f_3.clone();
t_214 = a4.f_1.clone();
t_215 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
t_216 = v_23.f_0.clone();
t_217 = t_216.f_0.clone();
t_218 = __nm_cat(&*(t_217), &*(Arc::<str>::from(" cannot be evaluated")));
t_219 = __nm_cat(&*(Arc::<str>::from("the run key of automation ")), &*(t_218));
t_220 = k_strata_kernel_triggers_detail_7631d0fc(t_219);
t_221 = Tstrata_types_AutomationDecline { f_0: t_212, f_1: t_213, f_2: t_214, f_3: a3, f_4: t_215, f_5: t_220 };
t_222 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_221)) };
t_223 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_222)) };
r_226 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_223)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_224 = __f0.clone();
t_225 = k_strata_kernel_rules_insufficient_f1fa08ec(v_224);
r_226 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_225)) };
}
_ => {
__nm_trap();
}
}
}
r_227 = r_226;
}
_ => {
__nm_trap();
}
}
}
r_242 = r_227;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_228 = __f0.clone();
t_229 = a5.f_0.clone();
t_230 = a5.f_3.clone();
t_231 = a4.f_1.clone();
t_232 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
t_233 = v_23.f_0.clone();
t_234 = t_233.f_0.clone();
t_235 = __nm_cat(&*(Arc::<str>::from(" ")), &*(v_228));
t_236 = __nm_cat(&*(t_234), &*(t_235));
t_237 = __nm_cat(&*(Arc::<str>::from("the run key of automation ")), &*(t_236));
t_238 = k_strata_kernel_triggers_detail_7631d0fc(t_237);
t_239 = Tstrata_types_AutomationDecline { f_0: t_229, f_1: t_230, f_2: t_231, f_3: a3, f_4: t_232, f_5: t_238 };
t_240 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_239)) };
t_241 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_240)) };
r_242 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_241)) };
}
_ => {
__nm_trap();
}
}
}
r_244 = r_242;
}
__nm_Tstrata_types_Result_6ca7fa5c::C1(__f0) => {
v_243 = __f0.clone();
r_244 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(v_243)) };
}
_ => {
__nm_trap();
}
}
}
r_245 = r_244;
}
_ => {
__nm_trap();
}
}
}
r_246 = r_245;
}
r_248 = r_246;
} else {
t_247 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C0) };
r_248 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_247)) };
}
r_266 = r_248;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_249 = __f0.clone();
t_250 = k_strata_kernel_expr_missing_d44c9965_u(v_143, x_42);
{ let __nm_s = t_250;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_251 = a5.f_0.clone();
t_252 = a5.f_3.clone();
t_253 = a4.f_1.clone();
t_254 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
t_255 = a5.f_0.clone();
t_256 = t_255.f_0.clone();
t_257 = __nm_cat(&*(t_256), &*(Arc::<str>::from(" cannot be evaluated")));
t_258 = __nm_cat(&*(Arc::<str>::from("the condition of trigger ")), &*(t_257));
t_259 = k_strata_kernel_triggers_detail_7631d0fc(t_258);
t_260 = Tstrata_types_AutomationDecline { f_0: t_251, f_1: t_252, f_2: t_253, f_3: a3, f_4: t_254, f_5: t_259 };
t_261 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_260)) };
t_262 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_261)) };
r_265 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_262)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_263 = __f0.clone();
t_264 = k_strata_kernel_rules_insufficient_f1fa08ec(v_263);
r_265 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_264)) };
}
_ => {
__nm_trap();
}
}
}
r_266 = r_265;
}
_ => {
__nm_trap();
}
}
}
r_281 = r_266;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_267 = __f0.clone();
t_268 = a5.f_0.clone();
t_269 = a5.f_3.clone();
t_270 = a4.f_1.clone();
t_271 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
t_272 = a5.f_0.clone();
t_273 = t_272.f_0.clone();
t_274 = __nm_cat(&*(Arc::<str>::from(" ")), &*(v_267));
t_275 = __nm_cat(&*(t_273), &*(t_274));
t_276 = __nm_cat(&*(Arc::<str>::from("the condition of trigger ")), &*(t_275));
t_277 = k_strata_kernel_triggers_detail_7631d0fc(t_276);
t_278 = Tstrata_types_AutomationDecline { f_0: t_268, f_1: t_269, f_2: t_270, f_3: a3, f_4: t_271, f_5: t_277 };
t_279 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_278)) };
t_280 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_279)) };
r_281 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_280)) };
}
_ => {
__nm_trap();
}
}
}
r_283 = r_281;
}
__nm_Tstrata_types_Result_6ca7fa5c::C1(__f0) => {
v_282 = __f0.clone();
r_283 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(v_282)) };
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
r_285 = r_284;
}
_ => {
__nm_trap();
}
}
}
r_287 = r_285;
}
__nm_Tstrata_types_Result_cd1932ba::C1(__f0) => {
v_286 = __f0.clone();
r_287 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(v_286)) };
}
_ => {
__nm_trap();
}
}
}
r_297 = r_287;
} else {
t_288 = a5.f_0.clone();
t_289 = a5.f_3.clone();
t_290 = a4.f_1.clone();
t_291 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C3) };
t_292 = k_strata_kernel_activation_inactive_detail_6fd0121a(v_23);
t_293 = k_strata_kernel_triggers_detail_7631d0fc(t_292);
t_294 = Tstrata_types_AutomationDecline { f_0: t_288, f_1: t_289, f_2: t_290, f_3: a3, f_4: t_291, f_5: t_293 };
t_295 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_294)) };
t_296 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_295)) };
r_297 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_296)) };
}
r_313 = r_297;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_298 = __f0.clone();
t_299 = a5.f_0.clone();
t_300 = a5.f_3.clone();
t_301 = a4.f_1.clone();
t_302 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C2) };
t_303 = v_23.f_0.clone();
t_304 = t_303.f_0.clone();
t_305 = v_298.f_0.clone();
t_306 = __nm_cat(&*(Arc::<str>::from(" is suspended: its definer may not confer role ")), &*(t_305));
t_307 = __nm_cat(&*(t_304), &*(t_306));
t_308 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_307));
t_309 = k_strata_kernel_triggers_detail_7631d0fc(t_308);
t_310 = Tstrata_types_AutomationDecline { f_0: t_299, f_1: t_300, f_2: t_301, f_3: a3, f_4: t_302, f_5: t_309 };
t_311 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_310)) };
t_312 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_311)) };
r_313 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_312)) };
}
_ => {
__nm_trap();
}
}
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
return r_315;
}

pub fn k_strata_kernel_triggers_detail_7631d0fc(mut a0: Arc<str>) -> Arc<str> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut r_4: Arc<str> = Arc::<str>::from("");
t_0 = __nm_bofu(((__nm_slen(&*(a0.clone()))) as u128));
t_1 = k_strata_kernel_triggers_MAX_DETAIL_7898f893(0u8);
t_2 = __nm_ble(t_0, t_1);
if (t_2) != 0 {
r_4 = a0;
} else {
t_3 = k_strata_kernel_triggers_MAX_DETAIL_7898f893(0u8);
r_4 = k_std_str_prefix_chars_8554a0ae_u(a0, t_3);
}
return r_4;
}

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u(mut a0: Tstrata_types_DomainEvent, mut a1: u32, mut a2: Tstrata_types_TriggerEvent) -> Tstd_Map_7ba94ddd {
let mut t_0: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_3: i64 = 0i64;
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: u64 = 0u64;
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut r_15: i64 = 0i64;
let mut t_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_17: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_18: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_19: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_20: i64 = 0i64;
let mut t_21: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_22: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_24: u64 = 0u64;
let mut t_25: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_26: i64 = 0i64;
let mut t_27: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_28: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_29: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_30: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_31: u64 = 0u64;
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut t_35: u64 = 0u64;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut r_38: i64 = 0i64;
let mut t_39: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_40: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_41: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_42: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_43: i64 = 0i64;
let mut t_44: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_45: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_46: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_47: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_48: i64 = 0i64;
let mut t_49: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_50: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_51: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_52: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_53: u64 = 0u64;
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: u8 = 0u8;
let mut t_57: u64 = 0u64;
let mut t_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut r_60: i64 = 0i64;
let mut t_61: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_62: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_63: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_64: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_65: i64 = 0i64;
let mut t_66: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_67: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_68: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_69: i64 = 0i64;
let mut t_70: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_71: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_72: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_73: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_74: u64 = 0u64;
let mut t_75: Big = Big::default();
let mut t_76: Big = Big::default();
let mut t_77: u8 = 0u8;
let mut t_78: u64 = 0u64;
let mut t_79: Big = Big::default();
let mut t_80: Big = Big::default();
let mut r_81: i64 = 0i64;
let mut t_82: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_83: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_84: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_85: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_86: i64 = 0i64;
let mut t_87: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_88: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_89: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_90: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut x_91: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_92: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_93: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_94: i64 = 0i64;
let mut t_95: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_96: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_97: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_98: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_99: u64 = 0u64;
let mut t_100: Big = Big::default();
let mut t_101: Big = Big::default();
let mut t_102: u8 = 0u8;
let mut t_103: u64 = 0u64;
let mut t_104: Big = Big::default();
let mut t_105: Big = Big::default();
let mut r_106: i64 = 0i64;
let mut t_107: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_108: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_109: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_110: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_111: i64 = 0i64;
let mut t_112: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_113: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_114: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_115: Big = Big::default();
let mut t_116: Big = Big::default();
let mut t_117: u8 = 0u8;
let mut t_118: Big = Big::default();
let mut t_119: Big = Big::default();
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut r_121: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_123: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_124: Big = Big::default();
let mut t_125: Big = Big::default();
let mut t_126: u8 = 0u8;
let mut t_127: Big = Big::default();
let mut t_128: Big = Big::default();
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut r_130: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_131: Arc<str> = Arc::<str>::from("");
let mut r_132: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_133: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_134: Big = Big::default();
let mut t_135: Big = Big::default();
let mut t_136: u8 = 0u8;
let mut t_137: Big = Big::default();
let mut t_138: Big = Big::default();
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut r_140: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_141: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_142: Big = Big::default();
let mut t_143: Big = Big::default();
let mut t_144: u8 = 0u8;
let mut t_145: Big = Big::default();
let mut t_146: Big = Big::default();
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut r_148: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_149: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_150: Big = Big::default();
let mut t_151: Big = Big::default();
let mut t_152: u8 = 0u8;
let mut t_153: Big = Big::default();
let mut t_154: Big = Big::default();
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut r_156: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_157: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_158: Big = Big::default();
let mut t_159: Big = Big::default();
let mut t_160: u8 = 0u8;
let mut t_161: Big = Big::default();
let mut t_162: Big = Big::default();
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut r_164: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_165: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_166: Big = Big::default();
let mut t_167: Big = Big::default();
let mut t_168: u8 = 0u8;
let mut t_169: Big = Big::default();
let mut t_170: Big = Big::default();
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut r_172: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_173: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut t_174: Big = Big::default();
let mut t_175: Big = Big::default();
let mut t_176: u8 = 0u8;
let mut t_177: Big = Big::default();
let mut t_178: Big = Big::default();
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut r_180: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Big = Big::default();
let mut t_183: Big = Big::default();
let mut t_184: u8 = 0u8;
let mut t_185: Big = Big::default();
let mut t_186: Big = Big::default();
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut r_188: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_189: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut t_190: Big = Big::default();
let mut t_191: Big = Big::default();
let mut t_192: u8 = 0u8;
let mut t_193: Big = Big::default();
let mut t_194: Big = Big::default();
let mut t_195: Arc<str> = Arc::<str>::from("");
let mut r_196: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_197: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_198: Arc<str> = Arc::<str>::from("");
let mut r_199: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_200: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_201: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_202: i64 = 0i64;
let mut t_203: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_204: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_205: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_206: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_207: u64 = 0u64;
let mut t_208: Big = Big::default();
let mut t_209: Big = Big::default();
let mut t_210: u8 = 0u8;
let mut t_211: u64 = 0u64;
let mut t_212: Big = Big::default();
let mut t_213: Big = Big::default();
let mut r_214: i64 = 0i64;
let mut t_215: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_216: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_217: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_218: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_219: i64 = 0i64;
let mut t_220: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_221: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_222: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_223: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_224: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_225: i64 = 0i64;
let mut t_226: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_227: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_228: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_229: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_230: u64 = 0u64;
let mut t_231: Big = Big::default();
let mut t_232: Big = Big::default();
let mut t_233: u8 = 0u8;
let mut t_234: u64 = 0u64;
let mut t_235: Big = Big::default();
let mut t_236: Big = Big::default();
let mut r_237: i64 = 0i64;
let mut t_238: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_239: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_240: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_241: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_242: i64 = 0i64;
let mut t_243: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_244: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_245: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_246: Arc<str> = Arc::<str>::from("");
let mut t_247: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_248: i64 = 0i64;
let mut t_249: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_250: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_251: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_252: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_253: u64 = 0u64;
let mut t_254: Big = Big::default();
let mut t_255: Big = Big::default();
let mut t_256: u8 = 0u8;
let mut t_257: u64 = 0u64;
let mut t_258: Big = Big::default();
let mut t_259: Big = Big::default();
let mut r_260: i64 = 0i64;
let mut t_261: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_262: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_263: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_264: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_265: i64 = 0i64;
let mut t_266: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_267: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_268: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_269: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_270: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_271: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_272: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_273: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_274: u64 = 0u64;
let mut v_275: Arc<str> = Arc::<str>::from("");
let mut t_276: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_277: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_278: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_279: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_280: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_281: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_282: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_283: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_284: i64 = 0i64;
let mut t_285: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_286: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_287: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_288: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_289: u64 = 0u64;
let mut t_290: Big = Big::default();
let mut t_291: Big = Big::default();
let mut t_292: u8 = 0u8;
let mut t_293: u64 = 0u64;
let mut t_294: Big = Big::default();
let mut t_295: Big = Big::default();
let mut r_296: i64 = 0i64;
let mut t_297: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_298: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_299: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_300: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_301: i64 = 0i64;
let mut t_302: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_303: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_304: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_305: Arc<str> = Arc::<str>::from("");
let mut v_306: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_307: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_308: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_309: Arc<str> = Arc::<str>::from("");
let mut t_310: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_311: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_312: i64 = 0i64;
let mut t_313: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_314: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_315: i64 = 0i64;
let mut t_316: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_317: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_318: i64 = 0i64;
let mut t_319: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_320: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_321: Big = Big::default();
let mut t_322: Big = Big::default();
let mut t_323: u8 = 0u8;
let mut t_324: Big = Big::default();
let mut t_325: Big = Big::default();
let mut r_326: i64 = 0i64;
let mut t_327: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_328: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_329: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_330: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
t_0 = a0.f_6.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_1 = __f0.clone();
t_2 = a0.f_3.clone();
x_3 = t_2.f_0.clone();
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = k_std_map_empty_a5915e25();
t_8 = a0.f_1.clone();
t_9 = __nm_bofu(((t_8) as u128));
t_10 = Big::S(9223372036854775807i64);
t_11 = __nm_ble(t_9, t_10);
if (t_11) != 0 {
t_12 = a0.f_1.clone();
t_13 = __nm_bofu(((t_12) as u128));
if (((__nm_blt(t_13.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_15 = ((__nm_btos(t_13)) as i64);
} else {
t_14 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_14.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_14.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_15 = ((__nm_btos(t_14)) as i64);
}
t_16 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_15)) };
t_17 = k_std_map_insert_6f72ce72_u(t_6, t_7, Arc::<str>::from("seq"), t_16);
t_18 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(x_3)) };
t_19 = k_std_map_insert_6f72ce72_u(t_5, t_17, Arc::<str>::from("at"), t_18);
t_20 = ((a1) as i64);
t_21 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_20)) };
r_330 = k_std_map_insert_6f72ce72_u(t_4, t_19, Arc::<str>::from("hop"), t_21);
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
v_24 = __f2.clone();
t_25 = a0.f_3.clone();
x_26 = t_25.f_0.clone();
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_28 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_29 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_30 = k_std_map_empty_a5915e25();
t_31 = a0.f_1.clone();
t_32 = __nm_bofu(((t_31) as u128));
t_33 = Big::S(9223372036854775807i64);
t_34 = __nm_ble(t_32, t_33);
if (t_34) != 0 {
t_35 = a0.f_1.clone();
t_36 = __nm_bofu(((t_35) as u128));
if (((__nm_blt(t_36.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_36.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_38 = ((__nm_btos(t_36)) as i64);
} else {
t_37 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_37.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_37.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_38 = ((__nm_btos(t_37)) as i64);
}
t_39 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_38)) };
t_40 = k_std_map_insert_6f72ce72_u(t_29, t_30, Arc::<str>::from("seq"), t_39);
t_41 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(x_26)) };
t_42 = k_std_map_insert_6f72ce72_u(t_28, t_40, Arc::<str>::from("at"), t_41);
t_43 = ((a1) as i64);
t_44 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_43)) };
r_330 = k_std_map_insert_6f72ce72_u(t_27, t_42, Arc::<str>::from("hop"), t_44);
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
t_47 = a0.f_3.clone();
x_48 = t_47.f_0.clone();
t_49 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_50 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_51 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_52 = k_std_map_empty_a5915e25();
t_53 = a0.f_1.clone();
t_54 = __nm_bofu(((t_53) as u128));
t_55 = Big::S(9223372036854775807i64);
t_56 = __nm_ble(t_54, t_55);
if (t_56) != 0 {
t_57 = a0.f_1.clone();
t_58 = __nm_bofu(((t_57) as u128));
if (((__nm_blt(t_58.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_58.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_60 = ((__nm_btos(t_58)) as i64);
} else {
t_59 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_59.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_59.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_60 = ((__nm_btos(t_59)) as i64);
}
t_61 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_60)) };
t_62 = k_std_map_insert_6f72ce72_u(t_51, t_52, Arc::<str>::from("seq"), t_61);
t_63 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(x_48)) };
t_64 = k_std_map_insert_6f72ce72_u(t_50, t_62, Arc::<str>::from("at"), t_63);
t_65 = ((a1) as i64);
t_66 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_65)) };
r_330 = k_std_map_insert_6f72ce72_u(t_49, t_64, Arc::<str>::from("hop"), t_66);
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_67 = __f0.clone();
t_68 = a0.f_3.clone();
x_69 = t_68.f_0.clone();
t_70 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_71 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_72 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_73 = k_std_map_empty_a5915e25();
t_74 = a0.f_1.clone();
t_75 = __nm_bofu(((t_74) as u128));
t_76 = Big::S(9223372036854775807i64);
t_77 = __nm_ble(t_75, t_76);
if (t_77) != 0 {
t_78 = a0.f_1.clone();
t_79 = __nm_bofu(((t_78) as u128));
if (((__nm_blt(t_79.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_79.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_81 = ((__nm_btos(t_79)) as i64);
} else {
t_80 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_80.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_80.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_81 = ((__nm_btos(t_80)) as i64);
}
t_82 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_81)) };
t_83 = k_std_map_insert_6f72ce72_u(t_72, t_73, Arc::<str>::from("seq"), t_82);
t_84 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(x_69)) };
t_85 = k_std_map_insert_6f72ce72_u(t_71, t_83, Arc::<str>::from("at"), t_84);
t_86 = ((a1) as i64);
t_87 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_86)) };
r_330 = k_std_map_insert_6f72ce72_u(t_70, t_85, Arc::<str>::from("hop"), t_87);
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
v_90 = __f2.clone();
x_91 = k_strata_kernel_triggers_fired_9a6bb4af(v_90);
t_92 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_93 = a0.f_3.clone();
x_94 = t_93.f_0.clone();
t_95 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_96 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_97 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_98 = k_std_map_empty_a5915e25();
t_99 = a0.f_1.clone();
t_100 = __nm_bofu(((t_99) as u128));
t_101 = Big::S(9223372036854775807i64);
t_102 = __nm_ble(t_100, t_101);
if (t_102) != 0 {
t_103 = a0.f_1.clone();
t_104 = __nm_bofu(((t_103) as u128));
if (((__nm_blt(t_104.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_104.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_106 = ((__nm_btos(t_104)) as i64);
} else {
t_105 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_105.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_105.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_106 = ((__nm_btos(t_105)) as i64);
}
t_107 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_106)) };
t_108 = k_std_map_insert_6f72ce72_u(t_97, t_98, Arc::<str>::from("seq"), t_107);
t_109 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(x_94)) };
t_110 = k_std_map_insert_6f72ce72_u(t_96, t_108, Arc::<str>::from("at"), t_109);
t_111 = ((a1) as i64);
t_112 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_111)) };
t_113 = k_std_map_insert_6f72ce72_u(t_95, t_110, Arc::<str>::from("hop"), t_112);
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_114 = __f0.clone();
t_115 = __nm_bofu((((x_91.len() as u64)) as u128));
t_116 = Big::S(0i64);
t_117 = __nm_beq(t_115, t_116);
if (t_117) != 0 {
r_121 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
} else {
t_118 = Big::S(0i64);
t_119 = __nm_bofu((((x_91.len() as u64)) as u128));
if (((__nm_blt(t_118.clone(), Big::S(0i64))) | (__nm_ble(t_119, t_118.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_120 = x_91[__nm_ix(((__nm_btos(t_118)) as u64))].clone();
r_121 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_120)) };
}
r_197 = r_121;
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_122 = __f0.clone();
v_123 = __f1.clone();
{ let __nm_s = v_123;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_124 = __nm_bofu((((x_91.len() as u64)) as u128));
t_125 = Big::S(0i64);
t_126 = __nm_beq(t_124, t_125);
if (t_126) != 0 {
r_130 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
} else {
t_127 = Big::S(0i64);
t_128 = __nm_bofu((((x_91.len() as u64)) as u128));
if (((__nm_blt(t_127.clone(), Big::S(0i64))) | (__nm_ble(t_128, t_127.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_129 = x_91[__nm_ix(((__nm_btos(t_127)) as u64))].clone();
r_130 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_129)) };
}
r_132 = r_130;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_131 = __f0.clone();
r_132 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_131)) };
}
_ => {
__nm_trap();
}
}
}
r_197 = r_132;
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_133 = __f0.clone();
t_134 = __nm_bofu((((x_91.len() as u64)) as u128));
t_135 = Big::S(0i64);
t_136 = __nm_beq(t_134, t_135);
if (t_136) != 0 {
r_140 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
} else {
t_137 = Big::S(0i64);
t_138 = __nm_bofu((((x_91.len() as u64)) as u128));
if (((__nm_blt(t_137.clone(), Big::S(0i64))) | (__nm_ble(t_138, t_137.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_139 = x_91[__nm_ix(((__nm_btos(t_137)) as u64))].clone();
r_140 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_139)) };
}
r_197 = r_140;
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_141 = __f0.clone();
t_142 = __nm_bofu((((x_91.len() as u64)) as u128));
t_143 = Big::S(0i64);
t_144 = __nm_beq(t_142, t_143);
if (t_144) != 0 {
r_148 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
} else {
t_145 = Big::S(0i64);
t_146 = __nm_bofu((((x_91.len() as u64)) as u128));
if (((__nm_blt(t_145.clone(), Big::S(0i64))) | (__nm_ble(t_146, t_145.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_147 = x_91[__nm_ix(((__nm_btos(t_145)) as u64))].clone();
r_148 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_147)) };
}
r_197 = r_148;
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_149 = __f0.clone();
t_150 = __nm_bofu((((x_91.len() as u64)) as u128));
t_151 = Big::S(0i64);
t_152 = __nm_beq(t_150, t_151);
if (t_152) != 0 {
r_156 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
} else {
t_153 = Big::S(0i64);
t_154 = __nm_bofu((((x_91.len() as u64)) as u128));
if (((__nm_blt(t_153.clone(), Big::S(0i64))) | (__nm_ble(t_154, t_153.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_155 = x_91[__nm_ix(((__nm_btos(t_153)) as u64))].clone();
r_156 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_155)) };
}
r_197 = r_156;
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_157 = __f0.clone();
t_158 = __nm_bofu((((x_91.len() as u64)) as u128));
t_159 = Big::S(0i64);
t_160 = __nm_beq(t_158, t_159);
if (t_160) != 0 {
r_164 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
} else {
t_161 = Big::S(0i64);
t_162 = __nm_bofu((((x_91.len() as u64)) as u128));
if (((__nm_blt(t_161.clone(), Big::S(0i64))) | (__nm_ble(t_162, t_161.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_163 = x_91[__nm_ix(((__nm_btos(t_161)) as u64))].clone();
r_164 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_163)) };
}
r_197 = r_164;
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_165 = __f0.clone();
t_166 = __nm_bofu((((x_91.len() as u64)) as u128));
t_167 = Big::S(0i64);
t_168 = __nm_beq(t_166, t_167);
if (t_168) != 0 {
r_172 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
} else {
t_169 = Big::S(0i64);
t_170 = __nm_bofu((((x_91.len() as u64)) as u128));
if (((__nm_blt(t_169.clone(), Big::S(0i64))) | (__nm_ble(t_170, t_169.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_171 = x_91[__nm_ix(((__nm_btos(t_169)) as u64))].clone();
r_172 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_171)) };
}
r_197 = r_172;
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_173 = __f0.clone();
t_174 = __nm_bofu((((x_91.len() as u64)) as u128));
t_175 = Big::S(0i64);
t_176 = __nm_beq(t_174, t_175);
if (t_176) != 0 {
r_180 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
} else {
t_177 = Big::S(0i64);
t_178 = __nm_bofu((((x_91.len() as u64)) as u128));
if (((__nm_blt(t_177.clone(), Big::S(0i64))) | (__nm_ble(t_178, t_177.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_179 = x_91[__nm_ix(((__nm_btos(t_177)) as u64))].clone();
r_180 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_179)) };
}
r_197 = r_180;
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_181 = __f0.clone();
t_182 = __nm_bofu((((x_91.len() as u64)) as u128));
t_183 = Big::S(0i64);
t_184 = __nm_beq(t_182, t_183);
if (t_184) != 0 {
r_188 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
} else {
t_185 = Big::S(0i64);
t_186 = __nm_bofu((((x_91.len() as u64)) as u128));
if (((__nm_blt(t_185.clone(), Big::S(0i64))) | (__nm_ble(t_186, t_185.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_187 = x_91[__nm_ix(((__nm_btos(t_185)) as u64))].clone();
r_188 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_187)) };
}
r_197 = r_188;
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_189 = __f0.clone();
t_190 = __nm_bofu((((x_91.len() as u64)) as u128));
t_191 = Big::S(0i64);
t_192 = __nm_beq(t_190, t_191);
if (t_192) != 0 {
r_196 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
} else {
t_193 = Big::S(0i64);
t_194 = __nm_bofu((((x_91.len() as u64)) as u128));
if (((__nm_blt(t_193.clone(), Big::S(0i64))) | (__nm_ble(t_194, t_193.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_195 = x_91[__nm_ix(((__nm_btos(t_193)) as u64))].clone();
r_196 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_195)) };
}
r_197 = r_196;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_197;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_199 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_198 = __f0.clone();
r_199 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_198)) };
}
_ => {
__nm_trap();
}
}
}
r_330 = k_std_map_insert_6f72ce72_u(t_92, t_113, Arc::<str>::from("transition"), r_199);
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_200 = __f0.clone();
t_201 = a0.f_3.clone();
x_202 = t_201.f_0.clone();
t_203 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_204 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_205 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_206 = k_std_map_empty_a5915e25();
t_207 = a0.f_1.clone();
t_208 = __nm_bofu(((t_207) as u128));
t_209 = Big::S(9223372036854775807i64);
t_210 = __nm_ble(t_208, t_209);
if (t_210) != 0 {
t_211 = a0.f_1.clone();
t_212 = __nm_bofu(((t_211) as u128));
if (((__nm_blt(t_212.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_212.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_214 = ((__nm_btos(t_212)) as i64);
} else {
t_213 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_213.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_213.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_214 = ((__nm_btos(t_213)) as i64);
}
t_215 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_214)) };
t_216 = k_std_map_insert_6f72ce72_u(t_205, t_206, Arc::<str>::from("seq"), t_215);
t_217 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(x_202)) };
t_218 = k_std_map_insert_6f72ce72_u(t_204, t_216, Arc::<str>::from("at"), t_217);
t_219 = ((a1) as i64);
t_220 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_219)) };
r_330 = k_std_map_insert_6f72ce72_u(t_203, t_218, Arc::<str>::from("hop"), t_220);
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_221 = __f0.clone();
v_222 = __f1.clone();
v_223 = __f2.clone();
t_224 = a0.f_3.clone();
x_225 = t_224.f_0.clone();
t_226 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_227 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_228 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_229 = k_std_map_empty_a5915e25();
t_230 = a0.f_1.clone();
t_231 = __nm_bofu(((t_230) as u128));
t_232 = Big::S(9223372036854775807i64);
t_233 = __nm_ble(t_231, t_232);
if (t_233) != 0 {
t_234 = a0.f_1.clone();
t_235 = __nm_bofu(((t_234) as u128));
if (((__nm_blt(t_235.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_235.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_237 = ((__nm_btos(t_235)) as i64);
} else {
t_236 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_236.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_236.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_237 = ((__nm_btos(t_236)) as i64);
}
t_238 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_237)) };
t_239 = k_std_map_insert_6f72ce72_u(t_228, t_229, Arc::<str>::from("seq"), t_238);
t_240 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(x_225)) };
t_241 = k_std_map_insert_6f72ce72_u(t_227, t_239, Arc::<str>::from("at"), t_240);
t_242 = ((a1) as i64);
t_243 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_242)) };
r_330 = k_std_map_insert_6f72ce72_u(t_226, t_241, Arc::<str>::from("hop"), t_243);
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_244 = __f0.clone();
v_245 = __f1.clone();
v_246 = __f2.clone();
t_247 = a0.f_3.clone();
x_248 = t_247.f_0.clone();
t_249 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_250 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_251 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_252 = k_std_map_empty_a5915e25();
t_253 = a0.f_1.clone();
t_254 = __nm_bofu(((t_253) as u128));
t_255 = Big::S(9223372036854775807i64);
t_256 = __nm_ble(t_254, t_255);
if (t_256) != 0 {
t_257 = a0.f_1.clone();
t_258 = __nm_bofu(((t_257) as u128));
if (((__nm_blt(t_258.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_258.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_260 = ((__nm_btos(t_258)) as i64);
} else {
t_259 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_259.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_259.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_260 = ((__nm_btos(t_259)) as i64);
}
t_261 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_260)) };
t_262 = k_std_map_insert_6f72ce72_u(t_251, t_252, Arc::<str>::from("seq"), t_261);
t_263 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(x_248)) };
t_264 = k_std_map_insert_6f72ce72_u(t_250, t_262, Arc::<str>::from("at"), t_263);
t_265 = ((a1) as i64);
t_266 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_265)) };
r_330 = k_std_map_insert_6f72ce72_u(t_249, t_264, Arc::<str>::from("hop"), t_266);
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_267 = __f0.clone();
v_268 = __f1.clone();
v_269 = __f2.clone();
v_270 = __f3.clone();
v_271 = __f4.clone();
v_272 = __f5.clone();
v_273 = __f6.clone();
v_274 = __f7.clone();
v_275 = __f8.clone();
t_276 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_277 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_278 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_279 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_280 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_281 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_282 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_283 = a0.f_3.clone();
x_284 = t_283.f_0.clone();
t_285 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_286 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_287 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_288 = k_std_map_empty_a5915e25();
t_289 = a0.f_1.clone();
t_290 = __nm_bofu(((t_289) as u128));
t_291 = Big::S(9223372036854775807i64);
t_292 = __nm_ble(t_290, t_291);
if (t_292) != 0 {
t_293 = a0.f_1.clone();
t_294 = __nm_bofu(((t_293) as u128));
if (((__nm_blt(t_294.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_294.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_296 = ((__nm_btos(t_294)) as i64);
} else {
t_295 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_295.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_295.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_296 = ((__nm_btos(t_295)) as i64);
}
t_297 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_296)) };
t_298 = k_std_map_insert_6f72ce72_u(t_287, t_288, Arc::<str>::from("seq"), t_297);
t_299 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(x_284)) };
t_300 = k_std_map_insert_6f72ce72_u(t_286, t_298, Arc::<str>::from("at"), t_299);
t_301 = ((a1) as i64);
t_302 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_301)) };
t_303 = k_std_map_insert_6f72ce72_u(t_285, t_300, Arc::<str>::from("hop"), t_302);
{ let __nm_s = v_268;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_304 = __f0.clone();
t_305 = v_304.f_0.clone();
r_307 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_305)) };
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_306 = __f0.clone();
r_307 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
_ => {
__nm_trap();
}
}
}
t_308 = k_std_map_insert_6f72ce72_u(t_282, t_303, Arc::<str>::from("owner"), r_307);
t_309 = v_269.f_0.clone();
t_310 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_309)) };
t_311 = k_std_map_insert_6f72ce72_u(t_281, t_308, Arc::<str>::from("unit"), t_310);
t_312 = v_271.f_0.clone();
t_313 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_312)) };
t_314 = k_std_map_insert_6f72ce72_u(t_280, t_311, Arc::<str>::from("amount"), t_313);
t_315 = v_272.f_0.clone();
t_316 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_315)) };
t_317 = k_std_map_insert_6f72ce72_u(t_279, t_314, Arc::<str>::from("balance"), t_316);
t_318 = v_273.f_0.clone();
t_319 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_318)) };
t_320 = k_std_map_insert_6f72ce72_u(t_278, t_317, Arc::<str>::from("balance_before"), t_319);
t_321 = __nm_bofu(((v_274) as u128));
t_322 = Big::S(9223372036854775807i64);
t_323 = __nm_ble(t_321, t_322);
if (t_323) != 0 {
t_324 = __nm_bofu(((v_274) as u128));
if (((__nm_blt(t_324.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_324.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_326 = ((__nm_btos(t_324)) as i64);
} else {
t_325 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_325.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_325.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_326 = ((__nm_btos(t_325)) as i64);
}
t_327 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_326)) };
t_328 = k_std_map_insert_6f72ce72_u(t_277, t_320, Arc::<str>::from("entry_sequence"), t_327);
t_329 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_275)) };
r_330 = k_std_map_insert_6f72ce72_u(t_276, t_328, Arc::<str>::from("reason"), t_329);
}
_ => {
__nm_trap();
}
}
}
return r_330;
}

pub fn k_strata_kernel_triggers_fired_9a6bb4af(mut a0: Tstd_Option_ccceeea5) -> Arc<Vec<Arc<str>>> {
let mut v_0: Tstd_Map_8ccc5199 = Tstd_Map_8ccc5199::__nm_zero();
let mut r_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_ccceeea5::C0 => {
r_1 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_ccceeea5::C1(__f0) => {
v_0 = __f0.clone();
r_1 = k_std_map_values_1b29e7ac(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_kernel_triggers_hidden_162ea046_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_a4e5261e, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Record, mut a5: Arc<str>) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut v_5: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut v_11: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_12: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_13: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1 = a4.f_6.clone();
t_2 = Tstrata_types_FieldId { f_0: a5.clone() };
t_3 = k_std_map_has_2134c802_u(t_0, t_1, t_2);
if (t_3) != 0 {
t_4 = k_strata_kernel_read_redact_690b229f_u(a0, a1, a2, a3, a4);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_7 = v_5.f_6.clone();
t_8 = Tstrata_types_FieldId { f_0: a5 };
t_9 = k_std_map_has_2134c802_u(t_6, t_7, t_8);
t_10 = ((t_9) ^ (1u8));
r_12 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(t_10)) };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_11 = __f0.clone();
r_12 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_11)) };
}
_ => {
__nm_trap();
}
}
}
r_13 = r_12;
} else {
r_13 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
return r_13;
}

pub fn k_strata_kernel_triggers_lost_authority_6bc5133e(mut a0: Tstrata_types_TenantState) -> Arc<Vec<Tstrata_kernel_triggers_LostAuthority>> {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_2: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_AutomationDef>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_kernel_triggers_LostAuthority>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_kernel_triggers_LostAuthority>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut v_11: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_12: u8 = 0u8;
let mut t_13: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_14: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_15: Tstrata_types_RunAs = Tstrata_types_RunAs::__nm_zero();
let mut t_16: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_18: Tstd_Option_4cf0acc1 = Tstd_Option_4cf0acc1::__nm_zero();
let mut t_19: Tstd_Option_4cf0acc1 = Tstd_Option_4cf0acc1::__nm_zero();
let mut t_20: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut t_24: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_25: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstd_Tuple2_13fcb8f8 = Tstd_Tuple2_13fcb8f8::__nm_zero();
let mut r_30: Tstd_Option_4cf0acc1 = Tstd_Option_4cf0acc1::__nm_zero();
let mut v_31: Tstd_Tuple2_13fcb8f8 = Tstd_Tuple2_13fcb8f8::__nm_zero();
let mut r_32: Tstd_Option_4cf0acc1 = Tstd_Option_4cf0acc1::__nm_zero();
let mut x_33: Tstd_Option_4cf0acc1 = Tstd_Option_4cf0acc1::__nm_zero();
let mut v_34: Tstd_Tuple2_13fcb8f8 = Tstd_Tuple2_13fcb8f8::__nm_zero();
let mut t_35: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_36: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Tstrata_kernel_triggers_LostAuthority = Tstrata_kernel_triggers_LostAuthority::__nm_zero();
let mut r_39: Arc<Vec<Tstrata_kernel_triggers_LostAuthority>> = Arc::new(Vec::new());
let mut r_40: Arc<Vec<Tstrata_kernel_triggers_LostAuthority>> = Arc::new(Vec::new());
let mut r_41: Arc<Vec<Tstrata_kernel_triggers_LostAuthority>> = Arc::new(Vec::new());
let mut r_42: Arc<Vec<Tstrata_kernel_triggers_LostAuthority>> = Arc::new(Vec::new());
t_0 = a0.f_5.clone();
t_1 = t_0.f_11.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_42 = Arc::new(Vec::<Tstrata_kernel_triggers_LostAuthority>::new());
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_2 = __f0.clone();
t_3 = k_std_map_values_e7ba4442(v_2);
t_4 = Arc::new(Vec::<Tstrata_kernel_triggers_LostAuthority>::new());
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.triggers.lost_authority");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = t_6.f_8.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
r_12 = 0u8;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_11 = __f0.clone();
r_12 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_12) != 0 {
r_41 = t_5;
} else {
t_13 = t_6.f_6.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_40 = t_5;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_14 = __f0.clone();
t_15 = t_6.f_2.clone();
t_16 = t_15.f_0.clone();
t_17 = k_std_set_elements_7ed4fff1(t_16);
t_18 = Tstd_Option_4cf0acc1 { v: Arc::new(__nm_Tstd_Option_4cf0acc1::C0) };
t_19 = t_18;
t_21 = 0u64;
t_22 = (t_17.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.triggers.lost_authority");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = t_17[__nm_ix(t_21)].clone();
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_4cf0acc1::C0 => {
t_24 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_14.clone())) };
t_25 = k_strata_kernel_rules_may_confer_3bddaea8_u(a0.clone(), t_24, t_20.clone());
t_26 = t_25.f_1.clone();
t_27 = ((t_26) ^ (1u8));
if (t_27) != 0 {
t_28 = t_25.f_2.clone();
t_29 = Tstd_Tuple2_13fcb8f8 { f_0: t_20, f_1: t_28 };
r_30 = Tstd_Option_4cf0acc1 { v: Arc::new(__nm_Tstd_Option_4cf0acc1::C1(t_29)) };
} else {
r_30 = Tstd_Option_4cf0acc1 { v: Arc::new(__nm_Tstd_Option_4cf0acc1::C0) };
}
r_32 = r_30;
}
__nm_Tstd_Option_4cf0acc1::C1(__f0) => {
v_31 = __f0.clone();
r_32 = Tstd_Option_4cf0acc1 { v: Arc::new(__nm_Tstd_Option_4cf0acc1::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
t_19 = r_32;
t_21 = (t_21).wrapping_add(1u64);
}
x_33 = t_19;
{ let __nm_s = x_33;
match &*__nm_s.v {
__nm_Tstd_Option_4cf0acc1::C0 => {
r_39 = t_5;
}
__nm_Tstd_Option_4cf0acc1::C1(__f0) => {
v_34 = __f0.clone();
t_35 = t_6.f_0.clone();
t_36 = v_34.f_0.clone();
t_37 = v_34.f_1.clone();
t_38 = Tstrata_kernel_triggers_LostAuthority { f_0: t_35, f_1: v_14, f_2: t_36, f_3: t_37 };
r_39 = { let mut __t = t_5; let __v = t_38; __nm_push("strata.kernel.triggers.lost_authority", &mut __t, __v); __t };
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
r_41 = r_40;
}
t_5 = r_41;
t_7 = (t_7).wrapping_add(1u64);
}
r_42 = t_5;
}
_ => {
__nm_trap();
}
}
}
return r_42;
}

pub fn k_strata_kernel_triggers_matches_32fba31e_u(mut a0: Tstrata_types_TriggerEvent, mut a1: Tstrata_types_EventBody) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_6: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_7: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_10: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_11: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_12: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_13: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_14: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_15: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_16: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_17: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_20: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_21: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_22: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_23: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_24: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_25: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_26: u64 = 0u64;
let mut v_27: Arc<str> = Arc::<str>::from("");
let mut r_28: u8 = 0u8;
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_31: Arc<str> = Arc::<str>::from("");
let mut v_32: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_33: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_34: u64 = 0u64;
let mut v_35: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_36: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_37: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_38: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_39: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_40: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut t_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_42: u8 = 0u8;
let mut v_43: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_48: u8 = 0u8;
let mut v_49: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_50: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_51: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_52: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_53: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_54: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_55: Arc<str> = Arc::<str>::from("");
let mut v_56: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_57: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_58: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_59: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_60: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_61: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_62: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_63: u64 = 0u64;
let mut v_64: Arc<str> = Arc::<str>::from("");
let mut r_65: u8 = 0u8;
let mut v_66: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_67: Arc<str> = Arc::<str>::from("");
let mut v_68: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_69: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_70: u64 = 0u64;
let mut v_71: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_72: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_73: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_74: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_75: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_76: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_77: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_80: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_81: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_82: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_83: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_84: Arc<str> = Arc::<str>::from("");
let mut v_85: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_86: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_87: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_88: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_89: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_90: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_91: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_92: u64 = 0u64;
let mut v_93: Arc<str> = Arc::<str>::from("");
let mut r_94: u8 = 0u8;
let mut v_95: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_96: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_97: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_98: Arc<str> = Arc::<str>::from("");
let mut v_99: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_100: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_101: u64 = 0u64;
let mut v_102: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_103: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_104: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_105: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_106: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_107: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_108: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_109: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_110: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_111: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_112: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_113: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_114: Arc<str> = Arc::<str>::from("");
let mut v_115: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_116: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_117: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_118: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_119: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_120: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_121: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_122: u64 = 0u64;
let mut v_123: Arc<str> = Arc::<str>::from("");
let mut r_124: u8 = 0u8;
let mut v_125: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_126: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut v_127: Arc<str> = Arc::<str>::from("");
let mut v_128: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut r_129: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_0 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_1 = __f0.clone();
r_28 = 0u8;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
v_4 = __f2.clone();
r_28 = 0u8;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
r_28 = 0u8;
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_7 = __f0.clone();
t_8 = v_7.f_1.clone();
r_28 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_8, v_0);
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
r_28 = 0u8;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_12 = __f0.clone();
r_28 = 0u8;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
v_15 = __f2.clone();
r_28 = 0u8;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
v_18 = __f2.clone();
r_28 = 0u8;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
v_21 = __f2.clone();
v_22 = __f3.clone();
v_23 = __f4.clone();
v_24 = __f5.clone();
v_25 = __f6.clone();
v_26 = __f7.clone();
v_27 = __f8.clone();
r_28 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_129 = r_28;
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_31 = __f0.clone();
r_65 = 0u8;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
r_65 = 0u8;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_65 = 0u8;
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_37 = __f0.clone();
r_65 = 0u8;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
v_40 = __f2.clone();
t_41 = v_39.f_1.clone();
t_42 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_41, v_29);
{ let __nm_s = v_30;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_48 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_43 = __f0.clone();
t_46 = { let __c0 = v_43; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_triggers_matches_32fba31e_u_l_44(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_47 = k_strata_kernel_triggers_fired_9a6bb4af(v_40);
r_48 = k_std_array_any_2cbde623_u(t_46, t_47);
}
_ => {
__nm_trap();
}
}
}
r_65 = ((t_42) & (r_48));
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_49 = __f0.clone();
r_65 = 0u8;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
v_52 = __f2.clone();
r_65 = 0u8;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
v_55 = __f2.clone();
r_65 = 0u8;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
v_58 = __f2.clone();
v_59 = __f3.clone();
v_60 = __f4.clone();
v_61 = __f5.clone();
v_62 = __f6.clone();
v_63 = __f7.clone();
v_64 = __f8.clone();
r_65 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_129 = r_65;
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_66 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_67 = __f0.clone();
r_94 = 0u8;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
v_70 = __f2.clone();
r_94 = 0u8;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_71 = __f0.clone();
v_72 = __f1.clone();
r_94 = 0u8;
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_73 = __f0.clone();
r_94 = 0u8;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
v_76 = __f2.clone();
r_94 = 0u8;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_77 = __f0.clone();
t_78 = v_77.f_1.clone();
r_94 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_78, v_66);
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
v_81 = __f2.clone();
r_94 = 0u8;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
v_84 = __f2.clone();
r_94 = 0u8;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
v_87 = __f2.clone();
v_88 = __f3.clone();
v_89 = __f4.clone();
v_90 = __f5.clone();
v_91 = __f6.clone();
v_92 = __f7.clone();
v_93 = __f8.clone();
r_94 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_129 = r_94;
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_95 = __f0.clone();
r_129 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_96 = __f0.clone();
r_129 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_97 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_98 = __f0.clone();
r_124 = 0u8;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
v_101 = __f2.clone();
r_124 = 0u8;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_102 = __f0.clone();
v_103 = __f1.clone();
r_124 = 0u8;
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_104 = __f0.clone();
r_124 = 0u8;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_105 = __f0.clone();
v_106 = __f1.clone();
v_107 = __f2.clone();
r_124 = 0u8;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_108 = __f0.clone();
r_124 = 0u8;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_109 = __f0.clone();
v_110 = __f1.clone();
v_111 = __f2.clone();
r_124 = 0u8;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_112 = __f0.clone();
v_113 = __f1.clone();
v_114 = __f2.clone();
r_124 = 0u8;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_115 = __f0.clone();
v_116 = __f1.clone();
v_117 = __f2.clone();
v_118 = __f3.clone();
v_119 = __f4.clone();
v_120 = __f5.clone();
v_121 = __f6.clone();
v_122 = __f7.clone();
v_123 = __f8.clone();
r_124 = k_strata_types_LedgerUnit_eq_f08e7539_u(v_97, v_117);
}
_ => {
__nm_trap();
}
}
}
r_129 = r_124;
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_125 = __f0.clone();
r_129 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_126 = __f0.clone();
r_129 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_127 = __f0.clone();
r_129 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_128 = __f0.clone();
r_129 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_129;
}

pub fn k_strata_kernel_triggers_matches_32fba31e_u_l_44(mut cp_45: Arc<str>, mut a0: Arc<str>) -> u8 {
return __nm_seq(&*(a0), &*(cp_45));
}

pub fn k_strata_kernel_triggers_reads_b8809535_u(mut a0: Tstrata_types_Expr, mut a1: Arc<Vec<Tstrata_kernel_triggers_Reads>>) -> Arc<Vec<Tstrata_kernel_triggers_Reads>> {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_kernel_triggers_Reads = Tstrata_kernel_triggers_Reads::__nm_zero();
let mut v_4: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_kernel_triggers_Reads = Tstrata_kernel_triggers_Reads::__nm_zero();
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_11: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut v_17: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut t_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut v_23: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_29: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_35: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_38: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_52: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut t_53: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut v_54: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_57: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut v_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_59: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_60: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut v_61: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_65: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_67: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut tcp_a1: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
'l_tail: loop {
__nm_tick("strata.kernel.triggers.reads");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_67 = a1;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
t_3 = Tstrata_kernel_triggers_Reads { v: Arc::new(__nm_Tstrata_kernel_triggers_Reads::C0(v_1, v_2)) };
r_67 = { let mut __t = a1; let __v = t_3; __nm_push("strata.kernel.triggers.reads", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
t_7 = Tstrata_kernel_triggers_Reads { v: Arc::new(__nm_Tstrata_kernel_triggers_Reads::C1(v_4, v_5, v_6)) };
r_67 = { let mut __t = a1; let __v = t_7; __nm_push("strata.kernel.triggers.reads", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_8 = __f0.clone();
r_67 = a1;
}
__nm_Tstrata_types_Expr::C4 => {
r_67 = a1;
}
__nm_Tstrata_types_Expr::C5 => {
r_67 = a1;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_9 = __f0.clone();
r_67 = a1;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_10 = __f0.clone();
tcp_a0 = v_10;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_11 = __f0.clone();
t_12 = a1;
t_14 = 0u64;
t_15 = (v_11.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.triggers.reads");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = v_11[__nm_ix(t_14)].clone();
t_12 = k_strata_kernel_triggers_reads_b8809535_u(t_13, t_12);
t_14 = (t_14).wrapping_add(1u64);
}
r_67 = t_12;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_17 = __f0.clone();
t_18 = a1;
t_20 = 0u64;
t_21 = (v_17.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.triggers.reads");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = v_17[__nm_ix(t_20)].clone();
t_18 = k_strata_kernel_triggers_reads_b8809535_u(t_19, t_18);
t_20 = (t_20).wrapping_add(1u64);
}
r_67 = t_18;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
v_25 = __f2.clone();
t_26 = k_strata_kernel_triggers_reads_b8809535_u(v_24, a1);
tcp_a0 = v_25;
tcp_a1 = t_26;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
t_29 = k_strata_kernel_triggers_reads_b8809535_u(v_27, a1);
tcp_a0 = v_28;
tcp_a1 = t_29;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_30 = __f0.clone();
tcp_a0 = v_30;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_31 = __f0.clone();
tcp_a0 = v_31;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_32 = __f0.clone();
tcp_a0 = v_32;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
t_35 = k_strata_kernel_triggers_reads_b8809535_u(v_33, a1);
tcp_a0 = v_34;
tcp_a1 = t_35;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
t_38 = k_strata_kernel_triggers_reads_b8809535_u(v_36, a1);
tcp_a0 = v_37;
tcp_a1 = t_38;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_39 = __f0.clone();
tcp_a0 = v_39;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_40 = __f0.clone();
tcp_a0 = v_40;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_41 = __f0.clone();
tcp_a0 = v_41;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
v_44 = __f2.clone();
v_45 = __f3.clone();
t_46 = k_strata_kernel_triggers_reads_b8809535_u(v_42, a1);
t_47 = k_strata_kernel_triggers_reads_b8809535_u(v_43, t_46);
t_48 = k_strata_kernel_triggers_reads_b8809535_u(v_44, t_47);
tcp_a0 = v_45;
tcp_a1 = t_48;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
v_51 = __f2.clone();
t_52 = k_strata_kernel_triggers_reads_b8809535_u(v_49, a1);
t_53 = k_strata_kernel_triggers_reads_b8809535_u(v_50, t_52);
tcp_a0 = v_51;
tcp_a1 = t_53;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
v_56 = __f2.clone();
t_57 = k_strata_kernel_triggers_reads_b8809535_u(v_55, a1);
tcp_a0 = v_56;
tcp_a1 = t_57;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
t_60 = k_strata_kernel_triggers_reads_b8809535_u(v_58, a1);
tcp_a0 = v_59;
tcp_a1 = t_60;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
tcp_a0 = v_62;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
t_65 = k_strata_kernel_triggers_reads_b8809535_u(v_63, a1);
tcp_a0 = v_64;
tcp_a1 = t_65;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_66 = __f0.clone();
tcp_a0 = v_66;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
return r_67;
}
}

pub fn k_strata_kernel_triggers_scopes_1ea1b1f9_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_EventBody) -> Tstrata_types_Result_cd1932ba {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstd_Option_552c482f = Tstd_Option_552c482f::__nm_zero();
let mut v_2: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut t_5: Tstd_Option_552c482f = Tstd_Option_552c482f::__nm_zero();
let mut v_6: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_7: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_8: Tstd_Option_552c482f = Tstd_Option_552c482f::__nm_zero();
let mut v_9: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_10: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_11: u8 = 0u8;
let mut t_12: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_13: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_14: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_15: Tstrata_kernel_triggers_Scopes = Tstrata_kernel_triggers_Scopes::__nm_zero();
let mut r_16: Tstd_Option_552c482f = Tstd_Option_552c482f::__nm_zero();
let mut v_17: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_18: Tstrata_types_Result_cd1932ba = Tstrata_types_Result_cd1932ba::__nm_zero();
let mut v_19: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_20: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_21: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut t_22: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_23: u8 = 0u8;
let mut t_24: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_25: u8 = 0u8;
let mut t_26: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_27: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_28: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_29: Tstrata_kernel_triggers_Scopes = Tstrata_kernel_triggers_Scopes::__nm_zero();
let mut t_30: Tstd_Option_552c482f = Tstd_Option_552c482f::__nm_zero();
let mut v_31: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_32: Tstrata_types_Result_cd1932ba = Tstrata_types_Result_cd1932ba::__nm_zero();
let mut t_33: Tstd_Option_552c482f = Tstd_Option_552c482f::__nm_zero();
let mut r_34: Tstrata_types_Result_cd1932ba = Tstrata_types_Result_cd1932ba::__nm_zero();
let mut v_35: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_36: Tstrata_types_Result_cd1932ba = Tstrata_types_Result_cd1932ba::__nm_zero();
let mut v_37: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_38: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_39: u8 = 0u8;
let mut t_40: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_41: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_42: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_43: Tstrata_kernel_triggers_Scopes = Tstrata_kernel_triggers_Scopes::__nm_zero();
let mut r_44: Tstd_Option_552c482f = Tstd_Option_552c482f::__nm_zero();
let mut v_45: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_46: Tstrata_types_Result_cd1932ba = Tstrata_types_Result_cd1932ba::__nm_zero();
let mut v_47: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_48: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_49: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_50: Tstd_Option_552c482f = Tstd_Option_552c482f::__nm_zero();
let mut v_51: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_52: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Tstd_Option_552c482f = Tstd_Option_552c482f::__nm_zero();
let mut v_55: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_56: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_57: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_58: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_59: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_60: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_61: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_62: u64 = 0u64;
let mut v_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_65: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_66: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_67: Tstrata_kernel_triggers_Scopes = Tstrata_kernel_triggers_Scopes::__nm_zero();
let mut t_68: Tstd_Option_552c482f = Tstd_Option_552c482f::__nm_zero();
let mut r_69: Tstrata_types_Result_cd1932ba = Tstrata_types_Result_cd1932ba::__nm_zero();
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_0 = __f0.clone();
t_1 = Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C0) };
r_69 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C0(t_1)) };
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
v_4 = __f2.clone();
t_5 = Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C0) };
r_69 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C0(t_5)) };
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
t_8 = Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C0) };
r_69 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C0(t_8)) };
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_9 = __f0.clone();
t_10 = k_strata_kernel_read_visible_in_a16c2a52_u(a0, a1, v_9.clone(), a2);
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_11 = __f0.clone();
if (v_11) != 0 {
t_12 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_9.clone())) };
t_13 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_14 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_9)) };
t_15 = Tstrata_kernel_triggers_Scopes { f_0: t_12, f_1: t_13, f_2: t_14 };
r_16 = Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C1(t_15)) };
} else {
r_16 = Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C0) };
}
r_18 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C0(r_16)) };
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_17 = __f0.clone();
r_18 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C1(v_17)) };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_18;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
v_21 = __f2.clone();
t_22 = k_strata_kernel_read_visible_in_a16c2a52_u(a0.clone(), a1.clone(), v_20.clone(), a2.clone());
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_23 = __f0.clone();
if (v_23) != 0 {
t_24 = k_strata_kernel_read_visible_in_a16c2a52_u(a0, a1, v_19.clone(), a2);
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_25 = __f0.clone();
t_26 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
if (v_25) != 0 {
r_27 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_19)) };
} else {
r_27 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}
t_28 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_20)) };
t_29 = Tstrata_kernel_triggers_Scopes { f_0: t_26, f_1: r_27, f_2: t_28 };
t_30 = Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C1(t_29)) };
r_32 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C0(t_30)) };
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_31 = __f0.clone();
r_32 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
r_34 = r_32;
} else {
t_33 = Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C0) };
r_34 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C0(t_33)) };
}
r_36 = r_34;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_35 = __f0.clone();
r_36 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C1(v_35)) };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_36;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_37 = __f0.clone();
t_38 = k_strata_kernel_read_visible_in_a16c2a52_u(a0, a1, v_37.clone(), a2);
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_39 = __f0.clone();
if (v_39) != 0 {
t_40 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_41 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_37)) };
t_42 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_43 = Tstrata_kernel_triggers_Scopes { f_0: t_40, f_1: t_41, f_2: t_42 };
r_44 = Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C1(t_43)) };
} else {
r_44 = Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C0) };
}
r_46 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C0(r_44)) };
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_45 = __f0.clone();
r_46 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C1(v_45)) };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_46;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
v_49 = __f2.clone();
t_50 = Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C0) };
r_69 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C0(t_50)) };
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
v_53 = __f2.clone();
t_54 = Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C0) };
r_69 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C0(t_54)) };
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
v_57 = __f2.clone();
v_58 = __f3.clone();
v_59 = __f4.clone();
v_60 = __f5.clone();
v_61 = __f6.clone();
v_62 = __f7.clone();
v_63 = __f8.clone();
t_64 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_65 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_66 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_67 = Tstrata_kernel_triggers_Scopes { f_0: t_64, f_1: t_65, f_2: t_66 };
t_68 = Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C1(t_67)) };
r_69 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C0(t_68)) };
}
_ => {
__nm_trap();
}
}
}
return r_69;
}

pub fn k_strata_kernel_triggers_suspend_lost_c4a241bb_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_TransitionResult) -> Tstd_Tuple2_5bad734d {
let mut x_0: Arc<Vec<Tstrata_kernel_triggers_LostAuthority>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_5: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_6: Tstrata_kernel_triggers_LostAuthority = Tstrata_kernel_triggers_LostAuthority::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_11: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_12: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_13: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_14: Tstd_Option_83b42bd5 = Tstd_Option_83b42bd5::__nm_zero();
let mut v_15: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_16: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_17: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_19: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_20: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut r_21: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut r_22: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut x_23: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_24: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_29: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_30: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_31: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_32: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_33: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_34: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_35: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_37: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_38: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_39: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_40: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_42: Tstrata_kernel_triggers_LostAuthority = Tstrata_kernel_triggers_LostAuthority::__nm_zero();
let mut t_43: u64 = 0u64;
let mut t_44: u64 = 0u64;
let mut t_46: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_61: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_62: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_64: Tstrata_kernel_triggers_LostAuthority = Tstrata_kernel_triggers_LostAuthority::__nm_zero();
let mut t_65: u64 = 0u64;
let mut t_66: u64 = 0u64;
let mut t_68: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_69: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_70: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_71: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_72: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut r_73: Tstd_Tuple2_5bad734d = Tstd_Tuple2_5bad734d::__nm_zero();
x_0 = k_strata_kernel_triggers_lost_authority_6bc5133e(a0.clone());
t_1 = __nm_bofu((((x_0.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
r_73 = Tstd_Tuple2_5bad734d { f_0: a0, f_1: a2 };
} else {
t_4 = a0.f_5.clone();
t_5 = t_4;
t_7 = 0u64;
t_8 = (x_0.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.triggers.suspend_lost");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = x_0[__nm_ix(t_7)].clone();
t_10 = t_5.f_11.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_22 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) };
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_11 = __f0.clone();
t_12 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_13 = t_6.f_0.clone();
t_14 = k_std_map_get_6bbdd595_u(t_12, v_11.clone(), t_13);
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Option_83b42bd5::C0 => {
r_21 = v_11;
}
__nm_Tstd_Option_83b42bd5::C1(__f0) => {
v_15 = __f0.clone();
t_16 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_17 = t_6.f_0.clone();
t_18 = t_6.f_2.clone();
t_19 = Tstd_Option_9106fc70 { v: Arc::new(__nm_Tstd_Option_9106fc70::C1(t_18)) };
t_20 = Tstrata_types_AutomationDef { f_8: t_19, ..v_15 };
r_21 = k_std_map_insert_7e1520b1_u(t_16, v_11, t_17, t_20);
}
_ => {
__nm_trap();
}
}
}
r_22 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C1(r_21)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = Tstrata_types_TenantSchema { f_11: r_22, ..t_5 };
t_7 = (t_7).wrapping_add(1u64);
}
x_23 = t_5;
t_24 = a0.f_0.clone();
t_25 = a0.f_1.clone();
t_26 = a0.f_2.clone();
t_27 = a0.f_3.clone();
t_28 = a0.f_4.clone();
t_29 = a0.f_6.clone();
t_30 = a0.f_7.clone();
t_31 = a0.f_8.clone();
t_32 = a0.f_9.clone();
t_33 = a0.f_10.clone();
t_34 = Tstrata_types_TenantState { f_0: t_24, f_1: t_25, f_2: t_26, f_3: t_27, f_4: t_28, f_5: x_23.clone(), f_6: t_29, f_7: t_30, f_8: t_31, f_9: t_32, f_10: t_33 };
t_35 = a2.f_0.clone();
t_36 = t_35.f_5.clone();
t_37 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(x_23)) };
t_38 = { let mut __t = t_36; let __v = t_37; __nm_push("strata.kernel.triggers.suspend_lost", &mut __t, __v); __t };
t_39 = Tstrata_types_StateDelta { f_5: t_38, ..t_35 };
t_40 = a2.f_3.clone();
t_41 = t_40;
t_43 = 0u64;
t_44 = (x_0.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.triggers.suspend_lost");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
t_42 = x_0[__nm_ix(t_43)].clone();
t_46 = t_42.f_0.clone();
t_47 = t_46.f_0.clone();
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(":suspended")));
t_49 = __nm_cat(&*(Arc::<str>::from("automation:")), &*(t_48));
t_50 = t_42.f_1.clone();
t_51 = t_50.f_0.clone();
t_52 = t_42.f_2.clone();
t_53 = t_52.f_0.clone();
t_54 = t_42.f_3.clone();
t_55 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_54));
t_56 = __nm_cat(&*(t_53), &*(t_55));
t_57 = __nm_cat(&*(Arc::<str>::from(" may no longer confer role ")), &*(t_56));
t_58 = __nm_cat(&*(t_51), &*(t_57));
t_59 = __nm_cat(&*(Arc::<str>::from("definer ")), &*(t_58));
t_60 = Tstrata_types_Check { f_0: t_49, f_1: 1u8, f_2: t_59 };
{ let __v = t_60; __nm_push("strata.kernel.triggers.suspend_lost", &mut t_41, __v); }
t_43 = (t_43).wrapping_add(1u64);
}
t_61 = Tstrata_types_TransitionResult { f_0: t_39, f_3: t_41, ..a2 };
t_62 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_63 = t_62;
t_65 = 0u64;
t_66 = (x_0.len() as u64);
'l_L_67: loop {
__nm_tick("strata.kernel.triggers.suspend_lost");
if ((((t_65) >= (t_66)) as u8)) != 0 {
break 'l_L_67;
} else {
}
t_64 = x_0[__nm_ix(t_65)].clone();
t_68 = t_64.f_0.clone();
t_69 = t_64.f_1.clone();
t_70 = t_64.f_2.clone();
t_71 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C6(t_68, t_69, t_70)) };
{ let __v = t_71; __nm_push("strata.kernel.triggers.suspend_lost", &mut t_63, __v); }
t_65 = (t_65).wrapping_add(1u64);
}
t_72 = k_strata_kernel_triggers_append_events_7113587c_u(t_61, a1, t_63);
r_73 = Tstd_Tuple2_5bad734d { f_0: t_34, f_1: t_72 };
}
return r_73;
}

pub fn k_strata_kernel_triggers_unreadable_f6205e6d_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_a4e5261e, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Expr, mut a5: Tstrata_kernel_triggers_Scopes) -> Tstrata_types_Result_6ca7fa5c {
let mut t_0: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut t_4: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut t_5: Tstrata_kernel_triggers_Reads = Tstrata_kernel_triggers_Reads::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut v_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_10: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_14: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_15: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_16: u8 = 0u8;
let mut t_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_25: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_26: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_27: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut r_28: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_29: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_30: Arc<str> = Arc::<str>::from("");
let mut v_31: Arc<str> = Arc::<str>::from("");
let mut r_32: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_33: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_34: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_35: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_36: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_37: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_38: u8 = 0u8;
let mut t_39: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_40: i64 = 0i64;
let mut t_41: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_44: i64 = 0i64;
let mut t_45: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_46: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_47: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_48: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_49: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_50: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_51: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_52: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_54: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_55: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_56: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_57: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_58: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_59: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_60: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut t_61: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_62: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_63: u8 = 0u8;
let mut t_64: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_65: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_66: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_67: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_68: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_69: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_70: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_71: u8 = 0u8;
let mut t_72: u8 = 0u8;
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: u64 = 0u64;
let mut t_77: Big = Big::default();
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_88: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_89: u8 = 0u8;
let mut t_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_97: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_98: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_99: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_100: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut r_101: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_102: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_103: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut r_104: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_105: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_106: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut r_107: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut r_108: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_109: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_110: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_111: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut r_112: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut r_113: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_116: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_117: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_118: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_kernel_triggers_Reads>::new());
t_1 = k_strata_kernel_triggers_reads_b8809535_u(a4, t_0);
t_2 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_3 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_2)) };
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_1.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.triggers.unreadable");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_1[__nm_ix(t_6)].clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6ca7fa5c::C0(__f0) => {
v_9 = __f0.clone();
{ let __nm_s = v_9;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_kernel_triggers_Reads::C0(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
{ let __nm_s = v_10;
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
r_12 = a5.f_0.clone();
}
__nm_Tstrata_types_Scope::C1 => {
r_12 = a5.f_1.clone();
}
__nm_Tstrata_types_Scope::C2 => {
r_12 = a5.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_12;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_28 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_13)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_14 = __f0.clone();
t_15 = k_strata_kernel_triggers_hidden_162ea046_u(a0.clone(), a1.clone(), a2.clone(), a3.clone(), v_14.clone(), v_11.clone());
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_16 = __f0.clone();
if (v_16) != 0 {
t_17 = v_14.f_1.clone();
t_18 = t_17.f_0.clone();
t_19 = __nm_cat(&*(v_11), &*(Arc::<str>::from(", which the automation may not read")));
t_20 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_19));
t_21 = __nm_cat(&*(t_18), &*(t_20));
t_22 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_21));
t_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_22)) };
r_25 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_23)) };
} else {
t_24 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_25 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_24)) };
}
r_27 = r_25;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_26 = __f0.clone();
r_27 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C1(v_26)) };
}
_ => {
__nm_trap();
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
r_113 = r_28;
}
__nm_Tstrata_kernel_triggers_Reads::C1(__f0, __f1, __f2) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
{ let __nm_s = v_29;
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
r_32 = a5.f_0.clone();
}
__nm_Tstrata_types_Scope::C1 => {
r_32 = a5.f_1.clone();
}
__nm_Tstrata_types_Scope::C2 => {
r_32 = a5.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_32;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_33 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_112 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_33)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_34 = __f0.clone();
t_35 = Tstrata_types_FieldId { f_0: v_30.clone() };
t_36 = k_strata_kernel_state_Record_get_4ef205d7_u(v_34.clone(), t_35);
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_37 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_111 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_37)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_38 = __f0.clone();
t_39 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_111 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_39)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_40 = __f0.clone();
t_41 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_111 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_41)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_42 = __f0.clone();
t_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_111 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_43)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_44 = __f0.clone();
t_45 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_111 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_45)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_46 = __f0.clone();
x_47 = v_34.f_1.clone();
t_48 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_49 = a0.f_0.clone();
t_50 = t_49.f_5.clone();
t_51 = t_50.f_1.clone();
t_52 = k_std_map_get_72d7be2b_u(t_48, t_51, x_47.clone());
{ let __nm_s = t_52;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_57 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_53 = __f0.clone();
t_54 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_55 = v_53.f_2.clone();
t_56 = Tstrata_types_FieldId { f_0: v_30.clone() };
r_57 = k_std_map_get_57f6cd71_u(t_54, t_55, t_56);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_57;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_60 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_58 = __f0.clone();
t_59 = v_58.f_2.clone();
r_60 = k_strata_kernel_types_FieldType_ref_target_01044950(t_59);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_60;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
t_61 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_108 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_61)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_62 = __f0.clone();
t_63 = v_62.f_2.clone();
if (t_63) != 0 {
t_64 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_107 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_64)) };
} else {
t_65 = v_62.f_0.clone();
t_66 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a0.clone(), t_65, v_46.clone());
{ let __nm_s = t_66;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_67 = __f0.clone();
{ let __nm_s = v_67;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_68 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_104 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_68)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_69 = __f0.clone();
t_70 = k_strata_kernel_read_visible_in_a16c2a52_u(a0.clone(), a1.clone(), v_69.clone(), a3.clone());
{ let __nm_s = t_70;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_71 = __f0.clone();
t_72 = ((v_71) ^ (1u8));
if (t_72) != 0 {
t_73 = x_47.f_0.clone();
t_74 = v_62.f_0.clone();
t_75 = t_74.f_0.clone();
t_76 = v_46.f_0.clone();
t_77 = __nm_bofu(((t_76) as u128));
t_78 = __nm_bdec(t_77);
t_79 = __nm_cat(&*(t_78), &*(Arc::<str>::from(", which the automation may not read")));
t_80 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_79));
t_81 = __nm_cat(&*(t_75), &*(t_80));
t_82 = __nm_cat(&*(Arc::<str>::from(" to ")), &*(t_81));
t_83 = __nm_cat(&*(v_30), &*(t_82));
t_84 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_83));
t_85 = __nm_cat(&*(t_73), &*(t_84));
t_86 = __nm_cat(&*(Arc::<str>::from("follows ")), &*(t_85));
t_87 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_86)) };
r_101 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_87)) };
} else {
t_88 = k_strata_kernel_triggers_hidden_162ea046_u(a0.clone(), a1.clone(), a2.clone(), a3.clone(), v_69, v_31.clone());
{ let __nm_s = t_88;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_89 = __f0.clone();
if (v_89) != 0 {
t_90 = v_62.f_0.clone();
t_91 = t_90.f_0.clone();
t_92 = __nm_cat(&*(v_31), &*(Arc::<str>::from(", which the automation may not read")));
t_93 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_92));
t_94 = __nm_cat(&*(t_91), &*(t_93));
t_95 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_94));
t_96 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_95)) };
r_98 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_96)) };
} else {
t_97 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_98 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_97)) };
}
r_100 = r_98;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_99 = __f0.clone();
r_100 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C1(v_99)) };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_100;
}
r_103 = r_101;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_102 = __f0.clone();
r_103 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C1(v_102)) };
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
r_106 = r_104;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_105 = __f0.clone();
r_106 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C1(v_105)) };
}
_ => {
__nm_trap();
}
}
}
r_107 = r_106;
}
r_108 = r_107;
}
_ => {
__nm_trap();
}
}
}
r_111 = r_108;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_109 = __f0.clone();
t_110 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_111 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_110)) };
}
_ => {
__nm_trap();
}
}
}
r_112 = r_111;
}
_ => {
__nm_trap();
}
}
}
r_113 = r_112;
}
_ => {
__nm_trap();
}
}
}
r_116 = r_113;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_114 = __f0.clone();
t_115 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_114)) };
r_116 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_115)) };
}
_ => {
__nm_trap();
}
}
}
r_118 = r_116;
}
__nm_Tstrata_types_Result_6ca7fa5c::C1(__f0) => {
v_117 = __f0.clone();
r_118 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C1(v_117)) };
}
_ => {
__nm_trap();
}
}
}
t_4 = r_118;
t_6 = (t_6).wrapping_add(1u64);
}
return t_4;
}

