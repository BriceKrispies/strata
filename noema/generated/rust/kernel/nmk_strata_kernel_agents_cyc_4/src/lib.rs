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
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

#[derive(Clone)]
pub struct Tstd_Map_36675cd5 {
pub f_0: Arc<Vec<Tstd_Tuple2_3e7f2940>>,
}

impl Tstd_Map_36675cd5 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_19c89ba9 {
C0,
C1(Tstrata_kernel_blocks_ValueType),
}
#[derive(Clone)]
pub struct Tstd_Option_19c89ba9 { pub v: Arc<__nm_Tstd_Option_19c89ba9> }

impl Tstd_Option_19c89ba9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_19fb4d02 {
C0,
C1(Tstrata_kernel_declared_types_DeclaredType),
}
#[derive(Clone)]
pub struct Tstd_Option_19fb4d02 { pub v: Arc<__nm_Tstd_Option_19fb4d02> }

impl Tstd_Option_19fb4d02 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_19fb4d02 { v: Arc::new(__nm_Tstd_Option_19fb4d02::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_0828bfdf {
pub f_0: Tstrata_kernel_blocks_Walk,
pub f_1: Big,
}

impl Tstd_Tuple2_0828bfdf {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_0828bfdf { f_0: Tstrata_kernel_blocks_Walk { f_0: Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }, f_1: Big::default(), f_2: 0u8 }, f_1: Big::default() } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_3e7f2940 {
pub f_0: Arc<String>,
pub f_1: Tstrata_kernel_blocks_ValueType,
}

impl Tstd_Tuple2_3e7f2940 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_3e7f2940 { f_0: Arc::new(String::new()), f_1: Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C0) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_44eaf6ca {
pub f_0: Tstd_Option_dd0b56c6,
pub f_1: Tstrata_kernel_blocks_Walk,
}

impl Tstd_Tuple2_44eaf6ca {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_44eaf6ca { f_0: Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C0) }, f_1: Tstrata_kernel_blocks_Walk { f_0: Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }, f_1: Big::default(), f_2: 0u8 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_4ed55efb {
pub f_0: Tstd_Option_ac72a09a,
pub f_1: Tstrata_kernel_blocks_Walk,
}

impl Tstd_Tuple2_4ed55efb {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_4ed55efb { f_0: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_1: Tstrata_kernel_blocks_Walk { f_0: Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }, f_1: Big::default(), f_2: 0u8 } } }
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
pub struct Tstd_Tuple2_9e2e33cb {
pub f_0: Tstd_Option_19c89ba9,
pub f_1: Tstrata_kernel_blocks_Walk,
}

impl Tstd_Tuple2_9e2e33cb {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_9e2e33cb { f_0: Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C0) }, f_1: Tstrata_kernel_blocks_Walk { f_0: Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }, f_1: Big::default(), f_2: 0u8 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_aaaa6434 {
pub f_0: u8,
pub f_1: Tstrata_kernel_blocks_Walk,
}

impl Tstd_Tuple2_aaaa6434 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_aaaa6434 { f_0: 0u8, f_1: Tstrata_kernel_blocks_Walk { f_0: Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }, f_1: Big::default(), f_2: 0u8 } } }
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
pub struct Tstrata_kernel_blocks_Analysis {
pub f_0: Arc<Vec<Arc<String>>>,
pub f_1: Tstd_Set_284063f7,
pub f_2: Tstd_Map_36675cd5,
}

impl Tstrata_kernel_blocks_Analysis {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_blocks_Walk {
pub f_0: Tstrata_kernel_blocks_Analysis,
pub f_1: Big,
pub f_2: u8,
}

impl Tstrata_kernel_blocks_Walk {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_blocks_Walk { f_0: Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }, f_1: Big::default(), f_2: 0u8 } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_declared_types_DeclaredType {
pub f_0: Arc<String>,
pub f_1: Tstrata_kernel_declared_types_TypeKind,
pub f_2: Arc<dyn Fn(Arc<String>) -> u8>,
}

impl Tstrata_kernel_declared_types_DeclaredType {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_declared_types_DeclaredType { f_0: Arc::new(String::new()), f_1: Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C0) }, f_2: (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_declared_types_TypeKind {
C0,
C1,
C2,
}
#[derive(Clone)]
pub struct Tstrata_kernel_declared_types_TypeKind { pub v: Arc<__nm_Tstrata_kernel_declared_types_TypeKind> }

impl Tstrata_kernel_declared_types_TypeKind {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_definitions_ReferenceCheck {
C0(Tstd_Option_ac72a09a),
C1,
}
#[derive(Clone)]
pub struct Tstrata_kernel_definitions_ReferenceCheck { pub v: Arc<__nm_Tstrata_kernel_definitions_ReferenceCheck> }

impl Tstrata_kernel_definitions_ReferenceCheck {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_definitions_ReferenceCheck { v: Arc::new(__nm_Tstrata_kernel_definitions_ReferenceCheck::C0(Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_definitions_StepCheck {
pub f_0: Tstrata_types_TenantSchema,
pub f_1: Tstd_Set_a4e5261e,
pub f_2: Tstd_Map_32c06dab,
pub f_3: Arc<String>,
pub f_4: Tstd_Set_284063f7,
}

impl Tstrata_kernel_definitions_StepCheck {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_definitions_StepCheck { f_0: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_32c06dab { f_0: Arc::new(Vec::new()) }, f_3: Arc::new(String::new()), f_4: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) } } }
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

pub fn k_std_array_bsearch_a997ae0b_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_3e7f2940>>, mut a3: Arc<String>) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_293c04c9_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_293c04c9_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_3e7f2940>>, mut a3: Arc<String>, mut a4: Big, mut a5: Big) -> Big {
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
let mut t_7: Tstd_Tuple2_3e7f2940;
let mut t_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>;
let mut t_10: Tstd_Ordering;
let mut r_13: Big;
let mut tcp_a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<String>>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
let mut tcp_a3: Arc<String>;
let mut tcp_a4: Big;
let mut tcp_a5: Big;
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

pub fn k_std_array_concat_fe5d5ab2_u(mut a0: Arc<Vec<Tstd_Tuple2_3e7f2940>>, mut a1: Arc<Vec<Tstd_Tuple2_3e7f2940>>) -> Arc<Vec<Tstd_Tuple2_3e7f2940>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: Tstd_Tuple2_3e7f2940;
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

pub fn k_std_array_insert_at_06363829_u(mut a0: Arc<Vec<Tstd_Tuple2_3e7f2940>>, mut a1: Big, mut a2: Tstd_Tuple2_3e7f2940) -> Arc<Vec<Tstd_Tuple2_3e7f2940>> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
let mut t_3: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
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
return k_std_array_concat_fe5d5ab2_u(t_3, t_7);
}

pub fn k_std_fst_fe97520d(mut a0: Tstd_Tuple2_3e7f2940) -> Arc<String> {
return a0.f_0;
}

fn k_std_map_empty_11ab1106__nm_init() -> Tstd_Map_36675cd5 {
return k_std_map_empty_11ab1106_k725186a2();
}

pub fn k_std_map_empty_11ab1106() -> Tstd_Map_36675cd5 { __nm_konst(12975350310337536749u64, "k_std_map_empty_11ab1106", k_std_map_empty_11ab1106__nm_init) }

fn k_std_map_empty_11ab1106_k725186a2__nm_init() -> Tstd_Map_36675cd5 {
let mut t_0: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_3e7f2940>::new());
return Tstd_Map_36675cd5 { f_0: t_0 };
}

pub fn k_std_map_empty_11ab1106_k725186a2() -> Tstd_Map_36675cd5 { __nm_konst(14269124628936465186u64, "k_std_map_empty_11ab1106_k725186a2", k_std_map_empty_11ab1106_k725186a2__nm_init) }

pub fn k_std_map_entries_4d45aaab(mut a0: Tstd_Map_36675cd5) -> Arc<Vec<Tstd_Tuple2_3e7f2940>> {
return a0.f_0;
}

pub fn k_std_map_get_16f2f139_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_36675cd5, mut a2: Arc<String>) -> Tstd_Option_19c89ba9 {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_6: Tstd_Option_19c89ba9;
x_0 = k_std_map_search_14818761_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
let mut t_3: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
let mut t_4: Big;
let mut t_5: Tstd_Tuple2_3e7f2940;
t_3 = k_std_map_entries_4d45aaab(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_16f2f139_u_kc9341074();
}
return r_6;
}

fn k_std_map_get_16f2f139_u_kc9341074__nm_init() -> Tstd_Option_19c89ba9 {
return Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C0) };
}

pub fn k_std_map_get_16f2f139_u_kc9341074() -> Tstd_Option_19c89ba9 { __nm_konst(12367834148741804668u64, "k_std_map_get_16f2f139_u_kc9341074", k_std_map_get_16f2f139_u_kc9341074__nm_init) }

pub fn k_std_map_insert_04ec931b_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_36675cd5, mut a2: Arc<String>, mut a3: Tstrata_kernel_blocks_ValueType) -> Tstd_Map_36675cd5 {
let mut x_0: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_10: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
x_0 = k_std_map_entries_4d45aaab(a1.clone());
x_1 = k_std_map_search_14818761_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
let mut t_4: Tstd_Tuple2_3e7f2940;
let mut t_5: Big;
t_4 = Tstd_Tuple2_3e7f2940 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstd_Tuple2_3e7f2940;
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_3e7f2940 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_06363829_u(x_0, t_8, t_9);
}
return Tstd_Map_36675cd5 { f_0: r_10 };
}

pub fn k_std_map_search_14818761_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_36675cd5, mut a2: Arc<String>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<String>>;
let mut t_1: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_3e7f2940| -> Arc<String> { k_std_fst_fe97520d(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<String>>) };
t_1 = k_std_map_entries_4d45aaab(a1);
return k_std_array_bsearch_a997ae0b_u(a0, t_0, t_1, a2);
}

pub fn k_strata_kernel_aggregates_groupable_a46a7dc0(mut a0: Tstrata_types_FieldType) -> u8 {
let mut r_6: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C5(__f0) => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
r_6 = 0u8;
}
_ => {
r_6 = 1u8;
}
}
}
return r_6;
}

pub fn k_strata_kernel_aggregates_named_field_bc1da15c_u(mut a0: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a2: Arc<Vec<Tstrata_types_FieldId>>, mut a3: Tstrata_types_ObjectTypeDef, mut a4: Arc<String>, mut a5: Tstrata_types_FieldId, mut a6: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>;
let mut x_1: u8;
let mut r_10: Arc<Vec<Arc<String>>>;
let mut x_11: Arc<Vec<Arc<String>>>;
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut x_13: Tstd_Option_0e9265c3;
let mut r_42: Arc<Vec<Arc<String>>>;
t_0 = k_strata_types_FieldId_eq_929a38f5(a5.clone());
x_1 = k_std_array_any_5fb98682_u(t_0, a2);
if (x_1) != 0 {
r_10 = a0;
} else {
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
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
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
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
let mut v_26: Tstrata_types_FieldDef;
let mut t_27: u8;
let mut t_28: u8;
let mut r_41: Arc<Vec<Arc<String>>>;
v_26 = __f0;
t_27 = (&*(a6))(v_26.f_2.clone());
t_28 = ((t_27) ^ (1u8));
if (t_28) != 0 {
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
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
let mut r_6: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = 1u8;
}
_ => {
r_6 = 0u8;
}
}
}
return r_6;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstrata_types_QueryDef>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_3: u64;
let mut t_4: u64;
let mut x_327: Arc<Vec<Arc<String>>>;
let mut t_328: Arc<Vec<Tstrata_types_ViewDef>>;
let mut t_329: Arc<Vec<Arc<String>>>;
let mut t_331: u64;
let mut t_332: u64;
let mut x_389: Arc<Vec<Arc<String>>>;
t_0 = k_std_map_values_2725ca6a(a0.f_8.clone());
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.aggregates.problems");
let mut t_2: Tstrata_types_QueryDef;
let mut x_6: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut x_7: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: u8;
let mut t_14: u8;
let mut r_326: Arc<Vec<Arc<String>>>;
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
r_326 = k_strata_kernel_aggregates_problems_17b05020_u_o0(a0.clone(), t_2, t_1, x_7, x_6);
}
t_1 = r_326;
t_3 = (t_3).wrapping_add(1u64);
}
x_327 = t_1;
t_328 = k_std_map_values_24f5f66b(a0.f_9.clone());
t_329 = x_327;
t_331 = 0u64;
t_332 = (t_328.len() as u64);
'l_L_333: loop {
__nm_tick("strata.kernel.aggregates.problems");
let mut t_330: Tstrata_types_ViewDef;
let mut t_334: Arc<Vec<Tstd_Tuple2_12d38a66>>;
let mut t_335: Arc<Vec<Arc<String>>>;
let mut t_337: u64;
let mut t_338: u64;
if ((((t_331) >= (t_332)) as u8)) != 0 {
break 'l_L_333;
} else {
}
t_330 = t_328[__nm_ix(t_331)].clone();
t_334 = k_std_map_entries_c42aab45(t_330.f_3.clone());
t_335 = t_329;
t_337 = 0u64;
t_338 = (t_334.len() as u64);
'l_L_339: loop {
__nm_tick("strata.kernel.aggregates.problems");
let mut t_336: Tstd_Tuple2_12d38a66;
let mut t_340: Tstd_Option_b8b0810d;
let mut r_388: Arc<Vec<Arc<String>>>;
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
let mut v_341: Tstrata_types_AggregateId;
v_341 = __f0;
r_388 = k_strata_kernel_aggregates_problems_17b05020_u_o20(t_336, a0.clone(), t_335, v_341, t_330.clone());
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
let mut r_125: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
r_125 = 1u8;
}
_ => {
r_125 = 0u8;
}
}
}
return r_125;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_132(mut a0: Tstrata_types_FieldType) -> u8 {
let mut r_139: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
r_139 = 1u8;
}
_ => {
r_139 = 0u8;
}
}
}
return r_139;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_169(mut a0: Tstrata_types_FieldType) -> u8 {
let mut r_179: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_172: Tstrata_types_FieldType;
let mut t_173: Tstd_Option_7c596d00;
let mut r_175: u8;
v_172 = __f0;
t_173 = k_strata_kernel_types_FieldType_ref_target_01044950(v_172);
{ let __nm_s = t_173;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_175 = 0u8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
r_175 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_179 = r_175;
}
_ => {
r_179 = 0u8;
}
}
}
return r_179;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_182(mut a0: Tstrata_types_FieldType) -> u8 {
let mut r_189: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C3 => {
r_189 = 1u8;
}
_ => {
r_189 = 0u8;
}
}
}
return r_189;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_346(mut cp_347: Tstrata_types_AggregateId, mut a0: Tstrata_types_AggregateDef) -> u8 {
return k_strata_types_AggregateId_eq_ff20ac64_u(a0.f_0, cp_347);
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o0(mut a0: Tstrata_types_TenantSchema, mut t_2: Tstrata_types_QueryDef, mut t_1: Arc<Vec<Arc<String>>>, mut x_7: Arc<Vec<Tstrata_types_FieldId>>, mut x_6: Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<Vec<Arc<String>>> {
let mut t_15: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_16: Tstd_Option_c840c1c2;
let mut r_325: Arc<Vec<Arc<String>>>;
let mut r_326: Arc<Vec<Arc<String>>>;
t_15 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_16 = k_std_map_get_72d7be2b_u(t_15, a0.f_1, t_2.f_1.clone());
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_325 = t_1;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_17: Tstrata_types_ObjectTypeDef;
v_17 = __f0;
r_325 = k_strata_kernel_aggregates_problems_17b05020_u_o1(t_2, t_1, x_7, v_17, x_6);
}
_ => {
__nm_trap();
}
}
}
r_326 = r_325;
return r_326;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o1(mut t_2: Tstrata_types_QueryDef, mut t_1: Arc<Vec<Arc<String>>>, mut x_7: Arc<Vec<Tstrata_types_FieldId>>, mut v_17: Tstrata_types_ObjectTypeDef, mut x_6: Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<Vec<Arc<String>>> {
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut x_20: Arc<String>;
let mut t_21: Tstd_Set_9f8c6afd;
let mut t_22: Tstd_Tuple2_6ad711f0;
let mut t_23: Tstd_Tuple2_6ad711f0;
let mut t_25: u64;
let mut t_26: u64;
let mut x_52: Tstd_Tuple2_6ad711f0;
let mut x_53: Arc<Vec<Arc<String>>>;
let mut t_54: Big;
let mut t_55: Big;
let mut t_56: u8;
let mut r_69: Arc<Vec<Arc<String>>>;
let mut x_70: Arc<Vec<Arc<String>>>;
let mut t_71: Tstd_Set_5459b631;
let mut t_72: Tstd_Tuple2_ed404424;
let mut t_73: Tstd_Tuple2_ed404424;
let mut t_75: u64;
let mut t_76: u64;
let mut x_324: Tstd_Tuple2_ed404424;
let mut r_325: Arc<Vec<Arc<String>>>;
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
let mut t_24: Tstrata_types_FieldId;
let mut t_28: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_29: u8;
let mut r_39: Arc<Vec<Arc<String>>>;
let mut x_40: Arc<Vec<Arc<String>>>;
let mut t_41: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_42: u8;
let mut r_48: Arc<Vec<Arc<String>>>;
let mut x_49: Arc<Vec<Arc<String>>>;
let mut t_50: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_51: Tstd_Set_9f8c6afd;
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
r_39 = k_strata_kernel_aggregates_problems_17b05020_u_o8(x_20.clone(), t_24.clone(), v_17.clone(), t_23.clone());
}
x_40 = r_39;
t_41 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_42 = k_std_set_has_f402d93c_u(t_41, t_23.f_1.clone(), t_24.clone());
if (t_42) != 0 {
r_48 = k_strata_kernel_aggregates_problems_17b05020_u_o9(x_20.clone(), t_24.clone(), x_40);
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
r_69 = k_strata_kernel_aggregates_problems_17b05020_u_o2(x_20.clone(), x_6.clone(), x_53);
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
let mut t_74: Tstrata_types_AggregateDef;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut x_81: Arc<String>;
let mut t_82: Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>>;
let mut x_83: u8;
let mut r_86: Arc<Vec<Arc<String>>>;
let mut x_87: Arc<Vec<Arc<String>>>;
let mut t_88: Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>>;
let mut x_89: Tstd_Set_5459b631;
let mut t_90: u8;
let mut t_91: u32;
let mut t_92: u8;
let mut t_93: u8;
let mut r_107: Arc<Vec<Arc<String>>>;
let mut x_108: Arc<Vec<Arc<String>>>;
let mut r_160: Arc<Vec<Arc<String>>>;
let mut x_161: Arc<Vec<Arc<String>>>;
let mut r_192: Arc<Vec<Arc<String>>>;
let mut x_193: Arc<Vec<Arc<String>>>;
let mut r_233: Arc<Vec<Arc<String>>>;
let mut x_234: Arc<Vec<Arc<String>>>;
let mut t_235: u8;
let mut r_237: u8;
let mut t_238: u8;
let mut r_241: Arc<Vec<Arc<String>>>;
let mut x_242: Arc<Vec<Arc<String>>>;
let mut r_256: Arc<Vec<Arc<String>>>;
let mut x_257: Arc<Vec<Arc<String>>>;
let mut r_322: Arc<Vec<Arc<String>>>;
let mut x_323: Arc<Vec<Arc<String>>>;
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
r_86 = k_strata_kernel_aggregates_problems_17b05020_u_o10(x_81.clone(), t_73.clone());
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
r_107 = k_strata_kernel_aggregates_problems_17b05020_u_o3(x_81.clone(), t_74.clone(), x_87);
} else {
r_107 = x_87;
}
x_108 = r_107;
{ let __nm_s = t_74.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
r_160 = k_strata_kernel_aggregates_problems_17b05020_u_o11(t_74.clone(), x_108, x_81.clone());
}
__nm_Tstrata_types_AggregateKind::C1 => {
r_160 = k_strata_kernel_aggregates_problems_17b05020_u_o12(t_74.clone(), x_81.clone(), x_108, x_7.clone(), v_17.clone());
}
__nm_Tstrata_types_AggregateKind::C2 => {
r_160 = k_strata_kernel_aggregates_problems_17b05020_u_o13(t_74.clone(), x_81.clone(), x_108, x_7.clone(), v_17.clone());
}
__nm_Tstrata_types_AggregateKind::C3 => {
r_160 = k_strata_kernel_aggregates_problems_17b05020_u_o14(t_74.clone(), x_81.clone(), x_108, x_7.clone(), v_17.clone());
}
__nm_Tstrata_types_AggregateKind::C4 => {
r_160 = k_strata_kernel_aggregates_problems_17b05020_u_o15(t_74.clone(), x_81.clone(), x_108, x_7.clone(), v_17.clone());
}
__nm_Tstrata_types_AggregateKind::C5 => {
r_160 = k_strata_kernel_aggregates_problems_17b05020_u_o16(t_74.clone(), x_81.clone(), x_108, x_7.clone(), v_17.clone());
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
r_192 = k_strata_kernel_aggregates_problems_17b05020_u_o17(t_74.clone(), x_161, x_81.clone());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_166: Tstrata_types_FieldId;
v_166 = __f0.clone();
r_192 = k_strata_kernel_aggregates_problems_17b05020_u_o4(t_74.clone(), x_161, x_81.clone(), x_7.clone(), v_17.clone(), v_166);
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
let mut v_194: Tstrata_types_SummaryDecl;
v_194 = __f0.clone();
r_233 = k_strata_kernel_aggregates_problems_17b05020_u_o5(t_74.clone(), x_81.clone(), x_193, v_194);
}
_ => {
__nm_trap();
}
}
}
x_234 = r_233;
t_235 = k_strata_kernel_aggregates_roll_up_02d74ad1(t_74.clone());
{ let __nm_s = t_74.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
r_237 = 0u8;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
r_237 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_238 = ((t_235) & (r_237));
if (t_238) != 0 {
r_241 = k_strata_kernel_aggregates_problems_17b05020_u_o18(x_81.clone(), x_234);
} else {
r_241 = x_234;
}
x_242 = r_241;
{ let __nm_s = t_74.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_256 = x_242;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_243: Tstrata_types_FieldId;
v_243 = __f0.clone();
r_256 = k_strata_kernel_aggregates_problems_17b05020_u_o6(t_74.clone(), x_81.clone(), x_242, v_243, x_7.clone(), v_17.clone());
}
_ => {
__nm_trap();
}
}
}
x_257 = r_256;
{ let __nm_s = t_74.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C5 => {
r_322 = k_strata_kernel_aggregates_problems_17b05020_u_o7(t_74, x_81, x_257);
}
_ => {
r_322 = k_strata_kernel_aggregates_problems_17b05020_u_o19(t_74, x_257, x_81);
}
}
}
x_323 = r_322;
t_73 = Tstd_Tuple2_ed404424 { f_0: x_89, f_1: x_323 };
t_75 = (t_75).wrapping_add(1u64);
}
x_324 = t_73;
r_325 = x_324.f_1;
return r_325;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o10(mut x_81: Arc<String>, mut t_73: Tstd_Tuple2_ed404424) -> Arc<Vec<Arc<String>>> {
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut r_86: Arc<Vec<Arc<String>>>;
t_84 = k_strata_kernel_aggregates_problems_17b05020_u_k6fa9fcc2();
t_85 = __nm_cat(x_81, &*{t_84});
r_86 = { let mut __t = t_73.f_1; let __v = t_85; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
return r_86;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o11(mut t_74: Tstrata_types_AggregateDef, mut x_108: Arc<Vec<Arc<String>>>, mut x_81: Arc<String>) -> Arc<Vec<Arc<String>>> {
let mut r_113: Arc<Vec<Arc<String>>>;
let mut r_160: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_74.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_113 = x_108;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_109: Tstrata_types_FieldId;
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
v_109 = __f0;
t_110 = k_strata_kernel_aggregates_problems_17b05020_u_k912ed77f();
t_111 = __nm_cat(x_81, &*{t_110});
t_112 = __nm_cat(t_111, &*{v_109.f_0});
r_113 = { let mut __t = x_108; let __v = t_112; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_160 = r_113;
return r_160;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o12(mut t_74: Tstrata_types_AggregateDef, mut x_81: Arc<String>, mut x_108: Arc<Vec<Arc<String>>>, mut x_7: Arc<Vec<Tstrata_types_FieldId>>, mut v_17: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Arc<String>>> {
let mut r_127: Arc<Vec<Arc<String>>>;
let mut r_160: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_74.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
t_114 = k_strata_kernel_aggregates_problems_17b05020_u_k7f6e39bf();
t_115 = __nm_cat(x_81, &*{t_114});
r_127 = { let mut __t = x_108; let __v = t_115; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_116: Tstrata_types_FieldId;
let mut t_117: Arc<String>;
let mut t_126: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>;
v_116 = __f0;
t_117 = k_strata_kernel_aggregates_problems_17b05020_u_k9877b1cc();
t_126 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_118(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_127 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_108, x_81, x_7, v_17, t_117, v_116, t_126);
}
_ => {
__nm_trap();
}
}
}
r_160 = r_127;
return r_160;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o13(mut t_74: Tstrata_types_AggregateDef, mut x_81: Arc<String>, mut x_108: Arc<Vec<Arc<String>>>, mut x_7: Arc<Vec<Tstrata_types_FieldId>>, mut v_17: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Arc<String>>> {
let mut r_141: Arc<Vec<Arc<String>>>;
let mut r_160: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_74.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
t_128 = k_strata_kernel_aggregates_problems_17b05020_u_k5d327ef4();
t_129 = __nm_cat(x_81, &*{t_128});
r_141 = { let mut __t = x_108; let __v = t_129; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_130: Tstrata_types_FieldId;
let mut t_131: Arc<String>;
let mut t_140: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>;
v_130 = __f0;
t_131 = k_strata_kernel_aggregates_problems_17b05020_u_k9877b1cc();
t_140 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_132(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_141 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_108, x_81, x_7, v_17, t_131, v_130, t_140);
}
_ => {
__nm_trap();
}
}
}
r_160 = r_141;
return r_160;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o14(mut t_74: Tstrata_types_AggregateDef, mut x_81: Arc<String>, mut x_108: Arc<Vec<Arc<String>>>, mut x_7: Arc<Vec<Tstrata_types_FieldId>>, mut v_17: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Arc<String>>> {
let mut r_147: Arc<Vec<Arc<String>>>;
let mut r_160: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_74.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
t_142 = k_strata_kernel_aggregates_problems_17b05020_u_kcbdf9924();
t_143 = __nm_cat(x_81, &*{t_142});
r_147 = { let mut __t = x_108; let __v = t_143; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_144: Tstrata_types_FieldId;
let mut t_145: Arc<String>;
let mut t_146: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>;
v_144 = __f0;
t_145 = k_strata_kernel_aggregates_problems_17b05020_u_k9b62127a();
t_146 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_orderable_bbc8a36a(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_147 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_108, x_81, x_7, v_17, t_145, v_144, t_146);
}
_ => {
__nm_trap();
}
}
}
r_160 = r_147;
return r_160;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o15(mut t_74: Tstrata_types_AggregateDef, mut x_81: Arc<String>, mut x_108: Arc<Vec<Arc<String>>>, mut x_7: Arc<Vec<Tstrata_types_FieldId>>, mut v_17: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Arc<String>>> {
let mut r_153: Arc<Vec<Arc<String>>>;
let mut r_160: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_74.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
t_148 = k_strata_kernel_aggregates_problems_17b05020_u_kb66a776a();
t_149 = __nm_cat(x_81, &*{t_148});
r_153 = { let mut __t = x_108; let __v = t_149; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_150: Tstrata_types_FieldId;
let mut t_151: Arc<String>;
let mut t_152: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>;
v_150 = __f0;
t_151 = k_strata_kernel_aggregates_problems_17b05020_u_k9b62127a();
t_152 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_orderable_bbc8a36a(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_153 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_108, x_81, x_7, v_17, t_151, v_150, t_152);
}
_ => {
__nm_trap();
}
}
}
r_160 = r_153;
return r_160;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o16(mut t_74: Tstrata_types_AggregateDef, mut x_81: Arc<String>, mut x_108: Arc<Vec<Arc<String>>>, mut x_7: Arc<Vec<Tstrata_types_FieldId>>, mut v_17: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Arc<String>>> {
let mut r_159: Arc<Vec<Arc<String>>>;
let mut r_160: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_74.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
let mut t_154: Arc<String>;
let mut t_155: Arc<String>;
t_154 = k_strata_kernel_aggregates_problems_17b05020_u_ke2b91856();
t_155 = __nm_cat(x_81, &*{t_154});
r_159 = { let mut __t = x_108; let __v = t_155; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_156: Tstrata_types_FieldId;
let mut t_157: Arc<String>;
let mut t_158: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>;
v_156 = __f0;
t_157 = k_strata_kernel_aggregates_problems_17b05020_u_k9b62127a();
t_158 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_orderable_bbc8a36a(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_159 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_108, x_81, x_7, v_17, t_157, v_156, t_158);
}
_ => {
__nm_trap();
}
}
}
r_160 = r_159;
return r_160;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o17(mut t_74: Tstrata_types_AggregateDef, mut x_161: Arc<Vec<Arc<String>>>, mut x_81: Arc<String>) -> Arc<Vec<Arc<String>>> {
let mut r_165: Arc<Vec<Arc<String>>>;
let mut r_192: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_74.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d2b846bf::C0 => {
r_165 = x_161;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
let mut t_163: Arc<String>;
let mut t_164: Arc<String>;
t_163 = k_strata_kernel_aggregates_problems_17b05020_u_kbd19b62f();
t_164 = __nm_cat(x_81, &*{t_163});
r_165 = { let mut __t = x_161; let __v = t_164; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_192 = r_165;
return r_192;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o18(mut x_81: Arc<String>, mut x_234: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_239: Arc<String>;
let mut t_240: Arc<String>;
let mut r_241: Arc<Vec<Arc<String>>>;
t_239 = k_strata_kernel_aggregates_problems_17b05020_u_k6b710474();
t_240 = __nm_cat(x_81, &*{t_239});
r_241 = { let mut __t = x_234; let __v = t_240; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
return r_241;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o19(mut t_74: Tstrata_types_AggregateDef, mut x_257: Arc<Vec<Arc<String>>>, mut x_81: Arc<String>) -> Arc<Vec<Arc<String>>> {
let mut r_264: Arc<Vec<Arc<String>>>;
let mut r_322: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_74.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_264 = x_257;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_258: u32;
let mut t_259: Arc<String>;
let mut t_260: Arc<String>;
let mut t_261: Big;
let mut t_262: Arc<String>;
let mut t_263: Arc<String>;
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
return r_322;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o2(mut x_20: Arc<String>, mut x_6: Arc<Vec<Tstrata_types_AggregateDef>>, mut x_53: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Big;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Big;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut r_69: Arc<Vec<Arc<String>>>;
t_57 = k_strata_kernel_aggregates_problems_17b05020_u_kb7ffb8d2();
t_58 = __nm_cat(t_57, &*{x_20});
t_59 = k_strata_kernel_aggregates_problems_17b05020_u_k30f30443();
t_60 = __nm_cat(t_58, &*{t_59});
t_61 = __nm_bofu(((({x_6}.len() as u64)) as u128));
t_62 = __nm_bdec(t_61);
t_63 = __nm_cat(t_60, &*{t_62});
t_64 = k_strata_kernel_aggregates_problems_17b05020_u_k176f0f65();
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = k_strata_kernel_limits_MAX_AGGREGATES_PER__65799278(0u8);
t_67 = __nm_bdec(t_66);
t_68 = __nm_cat(t_65, &*{t_67});
r_69 = { let mut __t = x_53; let __v = t_68; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
return r_69;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o20(mut t_336: Tstd_Tuple2_12d38a66, mut a0: Tstrata_types_TenantSchema, mut t_335: Arc<Vec<Arc<String>>>, mut v_341: Tstrata_types_AggregateId, mut t_330: Tstrata_types_ViewDef) -> Arc<Vec<Arc<String>>> {
let mut t_342: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_343: Tstrata_types_QueryId;
let mut t_344: Tstd_Option_deb6976a;
let mut r_386: Arc<Vec<Arc<String>>>;
let mut x_387: Arc<Vec<Arc<String>>>;
let mut r_388: Arc<Vec<Arc<String>>>;
t_342 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_343 = t_336.f_1.f_0.clone();
t_344 = k_std_map_get_44a7418e_u(t_342, a0.f_8, t_343);
{ let __nm_s = t_344;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_386 = t_335;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_345: Tstrata_types_QueryDef;
let mut t_348: Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>;
let mut t_349: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_350: u8;
let mut r_364: Arc<Vec<Arc<String>>>;
let mut x_365: Arc<Vec<Arc<String>>>;
let mut t_366: Big;
let mut t_367: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_368: Big;
let mut t_369: u8;
let mut t_370: Big;
let mut t_371: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_372: Big;
let mut t_373: u8;
let mut t_374: u8;
let mut t_375: u8;
let mut t_376: u8;
let mut r_385: Arc<Vec<Arc<String>>>;
v_345 = __f0;
t_348 = { let __c0 = v_341.clone(); (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_346(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>) };
t_349 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_345.clone());
t_350 = k_std_array_any_bec6bf04_u(t_348, t_349);
if (t_350) != 0 {
r_364 = t_335;
} else {
let mut t_351: Arc<String>;
let mut t_352: Arc<String>;
let mut t_353: Arc<String>;
let mut t_354: Arc<String>;
let mut t_355: Arc<String>;
let mut t_356: Arc<String>;
let mut t_357: Arc<String>;
let mut t_358: Arc<String>;
let mut t_359: Arc<String>;
let mut t_360: Arc<String>;
let mut t_361: Arc<String>;
let mut t_362: Arc<String>;
let mut t_363: Arc<String>;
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
let mut t_377: Arc<String>;
let mut t_378: Arc<String>;
let mut t_379: Arc<String>;
let mut t_380: Arc<String>;
let mut t_381: Arc<String>;
let mut t_382: Arc<String>;
let mut t_383: Arc<String>;
let mut t_384: Arc<String>;
t_377 = k_strata_kernel_aggregates_problems_17b05020_u_kf6fb361b();
t_378 = t_330.f_0.f_0;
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
return r_388;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o3(mut x_81: Arc<String>, mut t_74: Tstrata_types_AggregateDef, mut x_87: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Big;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: u32;
let mut t_104: Big;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut r_107: Arc<Vec<Arc<String>>>;
t_94 = k_strata_kernel_aggregates_problems_17b05020_u_kb7ffb8d2();
t_95 = __nm_cat(t_94, &*{x_81});
t_96 = k_strata_kernel_aggregates_problems_17b05020_u_k637b075b();
t_97 = __nm_cat(t_95, &*{t_96});
t_98 = __nm_bofu(((t_74.f_7) as u128));
t_99 = __nm_bdec(t_98);
t_100 = __nm_cat(t_97, &*{t_99});
t_101 = k_strata_kernel_aggregates_problems_17b05020_u_kcd7d19f2();
t_102 = __nm_cat(t_100, &*{t_101});
t_103 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_104 = __nm_bofu(((t_103) as u128));
t_105 = __nm_bdec(t_104);
t_106 = __nm_cat(t_102, &*{t_105});
r_107 = { let mut __t = x_87; let __v = t_106; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
return r_107;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o4(mut t_74: Tstrata_types_AggregateDef, mut x_161: Arc<Vec<Arc<String>>>, mut x_81: Arc<String>, mut x_7: Arc<Vec<Tstrata_types_FieldId>>, mut v_17: Tstrata_types_ObjectTypeDef, mut v_166: Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>> {
let mut t_167: Arc<String>;
let mut t_168: u8;
let mut r_191: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>;
let mut r_192: Arc<Vec<Arc<String>>>;
t_167 = k_strata_kernel_aggregates_problems_17b05020_u_k2d447452();
t_168 = k_strata_kernel_aggregates_roll_up_02d74ad1(t_74.clone());
if (t_168) != 0 {
r_191 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_169(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
} else {
let mut r_181: u8;
let mut r_190: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>;
{ let __nm_s = t_74.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d2b846bf::C0 => {
r_181 = 0u8;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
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
r_192 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_161, x_81, x_7, v_17, t_167, v_166, r_191);
return r_192;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o5(mut t_74: Tstrata_types_AggregateDef, mut x_81: Arc<String>, mut x_193: Arc<Vec<Arc<String>>>, mut v_194: Tstrata_types_SummaryDecl) -> Arc<Vec<Arc<String>>> {
let mut r_195: u8;
let mut r_198: Arc<Vec<Arc<String>>>;
let mut x_199: Arc<Vec<Arc<String>>>;
let mut t_200: Big;
let mut t_201: Big;
let mut t_202: u8;
let mut r_205: Arc<Vec<Arc<String>>>;
let mut x_206: Arc<Vec<Arc<String>>>;
let mut x_207: Arc<Vec<Arc<String>>>;
let mut r_232: Arc<Vec<Arc<String>>>;
let mut r_233: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_74.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AggregateKind::C5 => {
r_195 = 1u8;
}
_ => {
r_195 = 0u8;
}
}
}
if (r_195) != 0 {
let mut t_196: Arc<String>;
let mut t_197: Arc<String>;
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
let mut t_203: Arc<String>;
let mut t_204: Arc<String>;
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
let mut v_208: u32;
let mut t_209: u8;
let mut t_210: u32;
let mut t_211: u8;
let mut t_212: u8;
let mut r_231: Arc<Vec<Arc<String>>>;
v_208 = __f0;
t_209 = (((v_208) == (0u32)) as u8);
t_210 = k_strata_kernel_limits_MAX_SUMMARY_FAN_OUT_392c7181(0u8);
t_211 = (((t_210) < (v_208)) as u8);
t_212 = ((t_209) | (t_211));
if (t_212) != 0 {
let mut t_213: Arc<String>;
let mut t_214: Arc<String>;
let mut t_215: Arc<String>;
let mut t_216: Arc<String>;
let mut t_217: Big;
let mut t_218: Arc<String>;
let mut t_219: Arc<String>;
let mut t_220: Arc<String>;
let mut t_221: Arc<String>;
let mut t_222: u32;
let mut t_223: Big;
let mut t_224: Arc<String>;
let mut t_225: Arc<String>;
t_213 = k_strata_kernel_aggregates_problems_17b05020_u_kb7ffb8d2();
t_214 = __nm_cat(t_213, &*{x_81});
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
let mut r_227: u8;
let mut r_230: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_74.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_227 = 0u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
r_227 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_227) != 0 {
let mut t_228: Arc<String>;
let mut t_229: Arc<String>;
t_228 = k_strata_kernel_aggregates_problems_17b05020_u_ka50b2709();
t_229 = __nm_cat(x_81, &*{t_228});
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
return r_233;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o6(mut t_74: Tstrata_types_AggregateDef, mut x_81: Arc<String>, mut x_242: Arc<Vec<Arc<String>>>, mut v_243: Tstrata_types_FieldId, mut x_7: Arc<Vec<Tstrata_types_FieldId>>, mut v_17: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Arc<String>>> {
let mut r_252: Arc<Vec<Arc<String>>>;
let mut x_253: Arc<Vec<Arc<String>>>;
let mut t_254: Arc<String>;
let mut t_255: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>;
let mut r_256: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_74.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
let mut t_244: Arc<String>;
let mut t_245: Arc<String>;
t_244 = k_strata_kernel_aggregates_problems_17b05020_u_k82cd4b61();
t_245 = __nm_cat(x_81.clone(), &*{t_244});
r_252 = { let mut __t = x_242; let __v = t_245; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_246: Tstrata_types_FieldId;
let mut t_247: u8;
let mut r_251: Arc<Vec<Arc<String>>>;
v_246 = __f0;
t_247 = k_strata_types_FieldId_eq_929a38f5_u(v_246, v_243.clone());
if (t_247) != 0 {
let mut t_248: Arc<String>;
let mut t_249: Arc<String>;
let mut t_250: Arc<String>;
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
r_256 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_253, x_81, x_7, v_17, t_254, v_243, t_255);
return r_256;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o7(mut t_74: Tstrata_types_AggregateDef, mut x_81: Arc<String>, mut x_257: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_321: Arc<Vec<Arc<String>>>;
let mut r_322: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_74.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
let mut t_293: Arc<String>;
let mut t_294: Arc<String>;
let mut t_295: u32;
let mut t_296: Big;
let mut t_297: Arc<String>;
let mut t_298: Arc<String>;
let mut t_299: Arc<String>;
let mut t_300: Arc<String>;
let mut t_301: Arc<dyn Fn(u32) -> Arc<String>>;
let mut t_302: Arc<String>;
let mut t_303: Arc<String>;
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
let mut v_304: u32;
let mut t_305: u8;
let mut t_306: u32;
let mut t_307: u8;
let mut t_308: u8;
let mut r_320: Arc<Vec<Arc<String>>>;
v_304 = __f0.clone();
t_305 = (((1u32) <= (v_304)) as u8);
t_306 = k_strata_kernel_limits_MAX_TOP_LEN_70abd6e7(0u8);
t_307 = (((v_304) <= (t_306)) as u8);
t_308 = ((t_305) & (t_307));
if (t_308) != 0 {
r_320 = x_257;
} else {
let mut t_309: Arc<String>;
let mut t_310: Arc<String>;
let mut t_311: u32;
let mut t_312: Big;
let mut t_313: Arc<String>;
let mut t_314: Arc<String>;
let mut t_315: Arc<String>;
let mut t_316: Arc<String>;
let mut t_317: Arc<dyn Fn(u32) -> Arc<String>>;
let mut t_318: Arc<String>;
let mut t_319: Arc<String>;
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
return r_322;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o8(mut x_20: Arc<String>, mut t_24: Tstrata_types_FieldId, mut v_17: Tstrata_types_ObjectTypeDef, mut t_23: Tstd_Tuple2_6ad711f0) -> Arc<Vec<Arc<String>>> {
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut r_39: Arc<Vec<Arc<String>>>;
t_30 = k_strata_kernel_aggregates_problems_17b05020_u_k1b1a4166();
t_31 = __nm_cat(x_20, &*{t_30});
t_32 = __nm_cat(t_31, &*{t_24.f_0});
t_33 = k_strata_kernel_aggregates_problems_17b05020_u_kf642f233();
t_34 = __nm_cat(t_32, &*{t_33});
t_35 = v_17.f_0.f_0;
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = k_strata_kernel_aggregates_problems_17b05020_u_k91b8dceb();
t_38 = __nm_cat(t_36, &*{t_37});
r_39 = { let mut __t = t_23.f_0; let __v = t_38; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
return r_39;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o9(mut x_20: Arc<String>, mut t_24: Tstrata_types_FieldId, mut x_40: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut r_48: Arc<Vec<Arc<String>>>;
t_43 = k_strata_kernel_aggregates_problems_17b05020_u_k1b1a4166();
t_44 = __nm_cat(x_20, &*{t_43});
t_45 = __nm_cat(t_44, &*{t_24.f_0});
t_46 = k_strata_kernel_aggregates_problems_17b05020_u_k15afe4ea();
t_47 = __nm_cat(t_45, &*{t_46});
r_48 = { let mut __t = x_40; let __v = t_47; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
return r_48;
}

pub fn k_strata_kernel_aggregates_roll_up_02d74ad1(mut a0: Tstrata_types_AggregateDef) -> u8 {
let mut r_3: u8;
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ff8609c::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
let mut v_0: Tstrata_types_SummaryDecl;
let mut r_2: u8;
v_0 = __f0;
{ let __nm_s = v_0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_2 = 0u8;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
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

pub fn k_strata_kernel_blocks_MAX_INLINE_DEPTH_b9715c84(mut a0: u8) -> Big {
return Big::S(8i64);
}

pub fn k_strata_kernel_blocks_MAX_NODES_e499c4f3(mut a0: u8) -> Big {
return Big::S(5000i64);
}

pub fn k_strata_kernel_blocks_MAX_PROBLEMS_8095407d(mut a0: u8) -> Big {
return Big::S(20i64);
}

pub fn k_strata_kernel_blocks_MAX_QUOTE_DEPTH_10f00a7f(mut a0: u8) -> Big {
return Big::S(8i64);
}

pub fn k_strata_kernel_blocks_ValueType_eq_96df0bed_u(mut a0: Tstrata_kernel_blocks_ValueType, mut a1: Tstrata_kernel_blocks_ValueType) -> u8 {
let mut r_0: Big;
let mut x_1: Big;
let mut r_2: Big;
let mut x_3: Big;
let mut t_4: u8;
let mut r_6: u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_blocks_ValueType::C0 => {
r_0 = Big::S(0i64);
}
__nm_Tstrata_kernel_blocks_ValueType::C1 => {
r_0 = Big::S(1i64);
}
__nm_Tstrata_kernel_blocks_ValueType::C2 => {
r_0 = Big::S(2i64);
}
__nm_Tstrata_kernel_blocks_ValueType::C3 => {
r_0 = Big::S(3i64);
}
_ => {
__nm_trap();
}
}
}
x_1 = r_0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_blocks_ValueType::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_kernel_blocks_ValueType::C1 => {
r_2 = Big::S(1i64);
}
__nm_Tstrata_kernel_blocks_ValueType::C2 => {
r_2 = Big::S(2i64);
}
__nm_Tstrata_kernel_blocks_ValueType::C3 => {
r_2 = Big::S(3i64);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = __nm_beq(x_1, x_3);
if (t_4) != 0 {
let mut r_5: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
_ => {
r_5 = 1u8;
}
}
}
r_6 = r_5;
} else {
r_6 = 0u8;
}
return r_6;
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138(mut a0: Arc<String>) -> Tstd_Option_19c89ba9 {
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut r_11: Tstd_Option_19c89ba9;
t_0 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_k83d09077();
t_1 = __nm_seq(&*{a0.clone()}, &*{t_0});
if (t_1) != 0 {
r_11 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_kd30102a1();
} else {
let mut t_2: Arc<String>;
let mut t_3: u8;
let mut r_10: Tstd_Option_19c89ba9;
t_2 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_k1d3a33f4();
t_3 = __nm_seq(&*{a0.clone()}, &*{t_2});
if (t_3) != 0 {
r_10 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_kfef4daa0();
} else {
let mut t_4: Arc<String>;
let mut t_5: u8;
let mut r_9: Tstd_Option_19c89ba9;
t_4 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_kdafdc654();
t_5 = __nm_seq(&*{a0.clone()}, &*{t_4});
if (t_5) != 0 {
r_9 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_k8e376459();
} else {
let mut t_6: Arc<String>;
let mut t_7: u8;
let mut r_8: Tstd_Option_19c89ba9;
t_6 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc2ce1bed();
t_7 = __nm_seq(&*{a0}, &*{t_6});
if (t_7) != 0 {
r_8 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc38943f8();
} else {
r_8 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_kf39f6663();
}
r_9 = r_8;
}
r_10 = r_9;
}
r_11 = r_10;
}
return r_11;
}

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_k1d3a33f4__nm_init() -> Arc<String> {
return Arc::new(String::from("int"));
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_k1d3a33f4() -> Arc<String> { __nm_konst(10300757491093627350u64, "k_strata_kernel_blocks_ValueType_parse_8ea9a138_k1d3a33f4", k_strata_kernel_blocks_ValueType_parse_8ea9a138_k1d3a33f4__nm_init) }

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_k83d09077__nm_init() -> Arc<String> {
return Arc::new(String::from("str"));
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_k83d09077() -> Arc<String> { __nm_konst(5955091105775968987u64, "k_strata_kernel_blocks_ValueType_parse_8ea9a138_k83d09077", k_strata_kernel_blocks_ValueType_parse_8ea9a138_k83d09077__nm_init) }

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_k8e376459__nm_init() -> Tstd_Option_19c89ba9 {
let mut t_0: Tstrata_kernel_blocks_ValueType;
t_0 = Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C2) };
return Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_0)) };
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_k8e376459() -> Tstd_Option_19c89ba9 { __nm_konst(13273086941838168458u64, "k_strata_kernel_blocks_ValueType_parse_8ea9a138_k8e376459", k_strata_kernel_blocks_ValueType_parse_8ea9a138_k8e376459__nm_init) }

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc2ce1bed__nm_init() -> Arc<String> {
return Arc::new(String::from("time"));
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc2ce1bed() -> Arc<String> { __nm_konst(15921882697975675031u64, "k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc2ce1bed", k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc2ce1bed__nm_init) }

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc38943f8__nm_init() -> Tstd_Option_19c89ba9 {
let mut t_0: Tstrata_kernel_blocks_ValueType;
t_0 = Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C3) };
return Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_0)) };
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc38943f8() -> Tstd_Option_19c89ba9 { __nm_konst(12105684771876318863u64, "k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc38943f8", k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc38943f8__nm_init) }

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kd30102a1__nm_init() -> Tstd_Option_19c89ba9 {
let mut t_0: Tstrata_kernel_blocks_ValueType;
t_0 = Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C0) };
return Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_0)) };
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kd30102a1() -> Tstd_Option_19c89ba9 { __nm_konst(17781993540660953903u64, "k_strata_kernel_blocks_ValueType_parse_8ea9a138_kd30102a1", k_strata_kernel_blocks_ValueType_parse_8ea9a138_kd30102a1__nm_init) }

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kdafdc654__nm_init() -> Arc<String> {
return Arc::new(String::from("bool"));
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kdafdc654() -> Arc<String> { __nm_konst(5448131976862799728u64, "k_strata_kernel_blocks_ValueType_parse_8ea9a138_kdafdc654", k_strata_kernel_blocks_ValueType_parse_8ea9a138_kdafdc654__nm_init) }

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kf39f6663__nm_init() -> Tstd_Option_19c89ba9 {
return Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C0) };
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kf39f6663() -> Tstd_Option_19c89ba9 { __nm_konst(17373709319743387912u64, "k_strata_kernel_blocks_ValueType_parse_8ea9a138_kf39f6663", k_strata_kernel_blocks_ValueType_parse_8ea9a138_kf39f6663__nm_init) }

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kfef4daa0__nm_init() -> Tstd_Option_19c89ba9 {
let mut t_0: Tstrata_kernel_blocks_ValueType;
t_0 = Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C1) };
return Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_0)) };
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kfef4daa0() -> Tstd_Option_19c89ba9 { __nm_konst(14231441424340835336u64, "k_strata_kernel_blocks_ValueType_parse_8ea9a138_kfef4daa0", k_strata_kernel_blocks_ValueType_parse_8ea9a138_kfef4daa0__nm_init) }

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstrata_types_Json, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut r_185: Tstrata_kernel_blocks_Walk;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
v_9 = __f0;
r_185 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_o0(v_9, a0, a2, a3);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0e534e7c();
r_185 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_0);
}
}
}
return r_185;
}

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0064a324__nm_init() -> Arc<String> {
return Arc::new(String::from("code"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0064a324() -> Arc<String> { __nm_konst(12907782511305456905u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0064a324", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0064a324__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k02a83d4e__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("inlines")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k02a83d4e() -> Arc<Vec<Arc<String>>> { __nm_konst(8807567298110512239u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k02a83d4e", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k02a83d4e__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k074dd6e3__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k074dd6e3() -> Arc<String> { __nm_konst(8978386988304395549u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k074dd6e3", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k074dd6e3__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0c6d786a__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a block type"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0c6d786a() -> Arc<String> { __nm_konst(4375168044149772626u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0c6d786a", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0c6d786a__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0e534e7c__nm_init() -> Arc<String> {
return Arc::new(String::from("is not an object"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0e534e7c() -> Arc<String> { __nm_konst(14831160072015528309u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0e534e7c", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0e534e7c__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k18b8c7d7__nm_init() -> Arc<String> {
return Arc::new(String::from(".blocks"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k18b8c7d7() -> Arc<String> { __nm_konst(7693580452642822196u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k18b8c7d7", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k18b8c7d7__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k1d0d852e__nm_init() -> Arc<String> {
return Arc::new(String::from("rule"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k1d0d852e() -> Arc<String> { __nm_konst(6827404279894817548u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k1d0d852e", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k1d0d852e__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k25591b3e__nm_init() -> Arc<String> {
return Arc::new(String::from("lang has a character that is not a letter or a digit"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k25591b3e() -> Arc<String> { __nm_konst(3349121409654419677u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k25591b3e", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k25591b3e__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k27ff5303__nm_init() -> Arc<String> {
return Arc::new(String::from("paragraph"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k27ff5303() -> Arc<String> { __nm_konst(6599571302140117563u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k27ff5303", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k27ff5303__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2a447b27__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("ordered")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("items")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2a447b27() -> Arc<Vec<Arc<String>>> { __nm_konst(13577666166532748617u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2a447b27", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2a447b27__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2b4b7a23__nm_init() -> Arc<String> {
return Arc::new(String::from("alt"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2b4b7a23() -> Arc<String> { __nm_konst(13715030317205066978u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2b4b7a23", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2b4b7a23__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f10b8eb__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("blocks")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f10b8eb() -> Arc<Vec<Arc<String>>> { __nm_konst(14594972777453175625u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f10b8eb", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f10b8eb__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f5b194d__nm_init() -> Arc<String> {
return Arc::new(String::from("ordered"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f5b194d() -> Arc<String> { __nm_konst(9328433750298059277u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f5b194d", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f5b194d__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k35bffb36__nm_init() -> Arc<String> {
return Arc::new(String::from("2"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k35bffb36() -> Arc<String> { __nm_konst(10685077514934337141u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k35bffb36", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k35bffb36__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k39343541__nm_init() -> Arc<String> {
return Arc::new(String::from("has no type"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k39343541() -> Arc<String> { __nm_konst(7840001174910246713u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k39343541", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k39343541__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k3e975056__nm_init() -> Arc<String> {
return Arc::new(String::from("list"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k3e975056() -> Arc<String> { __nm_konst(15401820825148273147u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k3e975056", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k3e975056__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k592a5ff0__nm_init() -> Arc<String> {
return Arc::new(String::from("inlines"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k592a5ff0() -> Arc<String> { __nm_konst(9801297292722696346u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k592a5ff0", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k592a5ff0__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k60e1fd1c__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("lang")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("text")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k60e1fd1c() -> Arc<Vec<Arc<String>>> { __nm_konst(7650992951749650918u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k60e1fd1c", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k60e1fd1c__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k630f2575__nm_init() -> Arc<String> {
return Arc::new(String::from(".items["));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k630f2575() -> Arc<String> { __nm_konst(12852407389042237171u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k630f2575", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k630f2575__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k65a9aecd__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("src")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("alt")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
return { let mut __t = t_3; let __v = Arc::new(String::from("caption")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k65a9aecd() -> Arc<Vec<Arc<String>>> { __nm_konst(15217547790937676860u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k65a9aecd", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k65a9aecd__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k673fddb4__nm_init() -> Arc<String> {
return Arc::new(String::from(" deep"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k673fddb4() -> Arc<String> { __nm_konst(17792035019996033225u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k673fddb4", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k673fddb4__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6b72d4a3__nm_init() -> Arc<String> {
return Arc::new(String::from("caption"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6b72d4a3() -> Arc<String> { __nm_konst(13449514266131045110u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6b72d4a3", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6b72d4a3__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c21cefd__nm_init() -> Arc<String> {
return Arc::new(String::from("level"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c21cefd() -> Arc<String> { __nm_konst(14875891260999156644u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c21cefd", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c21cefd__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c7a1b89__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("level")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("inlines")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c7a1b89() -> Arc<Vec<Arc<String>>> { __nm_konst(8890430893731872558u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c7a1b89", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c7a1b89__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k72f4892c__nm_init() -> Arc<String> {
return Arc::new(String::from("type"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k72f4892c() -> Arc<String> { __nm_konst(16149355417662430423u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k72f4892c", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k72f4892c__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k74c60141__nm_init() -> Arc<String> {
return Arc::new(String::from("text"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k74c60141() -> Arc<String> { __nm_konst(14238298464510567354u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k74c60141", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k74c60141__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k88f9e37e__nm_init() -> Arc<String> {
return Arc::new(String::from("lang"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k88f9e37e() -> Arc<String> { __nm_konst(845004603570599618u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k88f9e37e", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k88f9e37e__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k91fb3726__nm_init() -> Arc<String> {
return Arc::new(String::from("figure"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k91fb3726() -> Arc<String> { __nm_konst(15767894981067140486u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k91fb3726", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k91fb3726__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k98b0f82d__nm_init() -> Arc<String> {
return Arc::new(String::from("an item is not a list of inlines"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k98b0f82d() -> Arc<String> { __nm_konst(7075420617337517699u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k98b0f82d", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k98b0f82d__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kab53a34f__nm_init() -> Arc<String> {
return Arc::new(String::from("quote"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kab53a34f() -> Arc<String> { __nm_konst(7522667005843555250u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kab53a34f", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kab53a34f__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kae8bb7a0__nm_init() -> Arc<String> {
return Arc::new(String::from("src is not a path under /media/"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kae8bb7a0() -> Arc<String> { __nm_konst(5155237637521316347u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kae8bb7a0", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kae8bb7a0__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb3c4d3ba__nm_init() -> Arc<String> {
return Arc::new(String::from("blocks"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb3c4d3ba() -> Arc<String> { __nm_konst(17659127259611279295u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb3c4d3ba", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb3c4d3ba__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb40ae3eb__nm_init() -> Arc<String> {
return Arc::new(String::from("the level of a heading is 2, 3 or 4"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb40ae3eb() -> Arc<String> { __nm_konst(12267756765967910062u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb40ae3eb", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb40ae3eb__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kbb020851__nm_init() -> Arc<String> {
return Arc::new(String::from("quotes nest more than "));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kbb020851() -> Arc<String> { __nm_konst(1877737558270759513u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kbb020851", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kbb020851__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kca140fca__nm_init() -> Arc<String> {
return Arc::new(String::from("4"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kca140fca() -> Arc<String> { __nm_konst(6253562652000519074u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kca140fca", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kca140fca__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke02bd1ca__nm_init() -> Arc<String> {
return Arc::new(String::from("ordered is not true or false"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke02bd1ca() -> Arc<String> { __nm_konst(285497188913907835u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke02bd1ca", k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke02bd1ca__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke329aa87__nm_init() -> Arc<String> {
return Arc::new(String::from("src"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke329aa87() -> Arc<String> { __nm_konst(7241123982739003559u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke329aa87", k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke329aa87__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke42a83c5__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke42a83c5() -> Arc<Vec<Arc<String>>> { __nm_konst(2180189774405626220u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke42a83c5", k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke42a83c5__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kec3385bd__nm_init() -> Arc<String> {
return Arc::new(String::from("3"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kec3385bd() -> Arc<String> { __nm_konst(6140645441740553764u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kec3385bd", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kec3385bd__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kef2ce339__nm_init() -> Arc<String> {
return Arc::new(String::from("items"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kef2ce339() -> Arc<String> { __nm_konst(18426943017090263589u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kef2ce339", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kef2ce339__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfcb60d41__nm_init() -> Arc<String> {
return Arc::new(String::from("heading"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfcb60d41() -> Arc<String> { __nm_konst(11467309867809010780u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfcb60d41", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfcb60d41__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfd64d58f__nm_init() -> Arc<String> {
return Arc::new(String::from(".inlines"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfd64d58f() -> Arc<String> { __nm_konst(9999260224431560917u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfd64d58f", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfd64d58f__nm_init) }

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_l_141(mut a0: u32) -> u8 {
return k_std_char_is_ascii_alnum_1395ebdd(a0);
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_o0(mut v_9: Tstd_Map_3e2222ea, mut a0: Tstrata_kernel_blocks_Walk, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Arc<String>;
let mut t_12: Tstd_Option_3ee93bd4;
let mut r_184: Tstrata_kernel_blocks_Walk;
let mut r_185: Tstrata_kernel_blocks_Walk;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k72f4892c();
t_12 = k_std_map_get_a108ffd7_u(t_10, v_9.clone(), t_11);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_13: Arc<String>;
t_13 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k39343541();
r_184 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_13);
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_14: Tstrata_types_Json;
v_14 = __f0;
r_184 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_o1(v_14, a0, v_9, a2, a3);
}
_ => {
__nm_trap();
}
}
}
r_185 = r_184;
return r_185;
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_o1(mut v_14: Tstrata_types_Json, mut a0: Tstrata_kernel_blocks_Walk, mut v_9: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut r_183: Tstrata_kernel_blocks_Walk;
let mut r_184: Tstrata_kernel_blocks_Walk;
{ let __nm_s = v_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_183 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_o2(v_20, a0, v_9, a2, a3);
}
_ => {
let mut t_15: Arc<String>;
t_15 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k39343541();
r_183 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_15);
}
}
}
r_184 = r_183;
return r_184;
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_o2(mut v_20: Arc<String>, mut a0: Tstrata_kernel_blocks_Walk, mut v_9: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_21: Arc<String>;
let mut t_22: u8;
let mut r_178: Tstrata_kernel_blocks_Walk;
let mut r_183: Tstrata_kernel_blocks_Walk;
t_21 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfcb60d41();
t_22 = __nm_seq(&*{v_20.clone()}, &*{t_21});
if (t_22) != 0 {
r_178 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_o3(a0, v_9, a2);
} else {
r_178 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_o4(v_20, a0, v_9, a2, a3);
}
r_183 = r_178;
return r_183;
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_o3(mut a0: Tstrata_kernel_blocks_Walk, mut v_9: Tstd_Map_3e2222ea, mut a2: Arc<String>) -> Tstrata_kernel_blocks_Walk {
let mut t_23: Arc<Vec<Arc<String>>>;
let mut x_24: Tstrata_kernel_blocks_Walk;
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_26: Arc<String>;
let mut t_27: Tstd_Option_3ee93bd4;
let mut r_42: u8;
let mut r_44: Tstrata_kernel_blocks_Walk;
let mut x_45: Tstrata_kernel_blocks_Walk;
let mut t_46: Arc<String>;
let mut t_47: Tstd_Tuple2_44eaf6ca;
let mut r_52: Tstrata_kernel_blocks_Walk;
let mut r_178: Tstrata_kernel_blocks_Walk;
t_23 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c7a1b89();
x_24 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_23, a2.clone());
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_26 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c21cefd();
t_27 = k_std_map_get_a108ffd7_u(t_25, v_9.clone(), t_26);
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_42 = 0u8;
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_28: Tstrata_types_Json;
let mut r_41: u8;
v_28 = __f0;
{ let __nm_s = v_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: u8;
let mut t_33: Arc<String>;
let mut t_34: u8;
let mut t_35: Arc<String>;
let mut t_36: u8;
let mut t_37: u8;
v_30 = __f0;
t_31 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k35bffb36();
t_32 = __nm_seq(&*{v_30.clone()}, &*{t_31});
t_33 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kec3385bd();
t_34 = __nm_seq(&*{v_30.clone()}, &*{t_33});
t_35 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kca140fca();
t_36 = __nm_seq(&*{v_30}, &*{t_35});
t_37 = ((t_34) | (t_36));
r_41 = ((t_32) | (t_37));
}
_ => {
r_41 = 0u8;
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
if (r_42) != 0 {
r_44 = x_24;
} else {
let mut t_43: Arc<String>;
t_43 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb40ae3eb();
r_44 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_24, a2.clone(), t_43);
}
x_45 = r_44;
t_46 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k592a5ff0();
t_47 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_45, v_9, t_46, a2.clone());
{ let __nm_s = t_47.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_52 = t_47.f_1;
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
let mut v_48: Arc<Vec<Tstrata_types_Json>>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Big;
v_48 = __f0;
t_49 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfd64d58f();
t_50 = __nm_cat(a2, &*{t_49});
t_51 = Big::S(0i64);
r_52 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_47.f_1, v_48, t_50, t_51);
}
_ => {
__nm_trap();
}
}
}
r_178 = r_52;
return r_178;
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_o4(mut v_20: Arc<String>, mut a0: Tstrata_kernel_blocks_Walk, mut v_9: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_53: Arc<String>;
let mut t_54: u8;
let mut r_177: Tstrata_kernel_blocks_Walk;
let mut r_178: Tstrata_kernel_blocks_Walk;
t_53 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k27ff5303();
t_54 = __nm_seq(&*{v_20.clone()}, &*{t_53});
if (t_54) != 0 {
r_177 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_o5(a0, v_9, a2);
} else {
r_177 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_o6(v_20, a0, v_9, a2, a3);
}
r_178 = r_177;
return r_178;
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_o5(mut a0: Tstrata_kernel_blocks_Walk, mut v_9: Tstd_Map_3e2222ea, mut a2: Arc<String>) -> Tstrata_kernel_blocks_Walk {
let mut t_55: Arc<Vec<Arc<String>>>;
let mut x_56: Tstrata_kernel_blocks_Walk;
let mut t_57: Arc<String>;
let mut t_58: Tstd_Tuple2_44eaf6ca;
let mut r_63: Tstrata_kernel_blocks_Walk;
let mut r_177: Tstrata_kernel_blocks_Walk;
t_55 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k02a83d4e();
x_56 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_55, a2.clone());
t_57 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k592a5ff0();
t_58 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_56, v_9, t_57, a2.clone());
{ let __nm_s = t_58.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_63 = t_58.f_1;
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
let mut v_59: Arc<Vec<Tstrata_types_Json>>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Big;
v_59 = __f0;
t_60 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfd64d58f();
t_61 = __nm_cat(a2, &*{t_60});
t_62 = Big::S(0i64);
r_63 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_58.f_1, v_59, t_61, t_62);
}
_ => {
__nm_trap();
}
}
}
r_177 = r_63;
return r_177;
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_o6(mut v_20: Arc<String>, mut a0: Tstrata_kernel_blocks_Walk, mut v_9: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_64: Arc<String>;
let mut t_65: u8;
let mut r_176: Tstrata_kernel_blocks_Walk;
let mut r_177: Tstrata_kernel_blocks_Walk;
t_64 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kab53a34f();
t_65 = __nm_seq(&*{v_20.clone()}, &*{t_64});
if (t_65) != 0 {
r_176 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_o7(a0, v_9, a2, a3);
} else {
r_176 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_o8(v_20, a0, v_9, a2);
}
r_177 = r_176;
return r_177;
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_o7(mut a0: Tstrata_kernel_blocks_Walk, mut v_9: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_66: Arc<Vec<Arc<String>>>;
let mut x_67: Tstrata_kernel_blocks_Walk;
let mut t_68: Big;
let mut t_69: u8;
let mut r_84: Tstrata_kernel_blocks_Walk;
let mut r_176: Tstrata_kernel_blocks_Walk;
t_66 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f10b8eb();
x_67 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_66, a2.clone());
t_68 = k_strata_kernel_blocks_MAX_QUOTE_DEPTH_10f00a7f(0u8);
t_69 = __nm_ble(t_68, a3.clone());
if (t_69) != 0 {
let mut t_70: Arc<String>;
let mut t_71: Big;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
t_70 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kbb020851();
t_71 = k_strata_kernel_blocks_MAX_QUOTE_DEPTH_10f00a7f(0u8);
t_72 = __nm_bdec(t_71);
t_73 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k673fddb4();
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = __nm_cat(t_70, &*{t_74});
r_84 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_67, a2, t_75);
} else {
let mut t_76: Arc<String>;
let mut t_77: Tstd_Tuple2_44eaf6ca;
let mut r_83: Tstrata_kernel_blocks_Walk;
t_76 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb3c4d3ba();
t_77 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_67, v_9, t_76, a2.clone());
{ let __nm_s = t_77.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_83 = t_77.f_1;
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
let mut v_78: Arc<Vec<Tstrata_types_Json>>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Big;
let mut t_82: Big;
v_78 = __f0;
t_79 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k18b8c7d7();
t_80 = __nm_cat(a2, &*{t_79});
t_81 = Big::S(1i64);
t_82 = __nm_badd(a3, t_81);
r_83 = k_strata_kernel_blocks_Walk_blocks_df8edcae_u(t_77.f_1, v_78, t_80, t_82);
}
_ => {
__nm_trap();
}
}
}
r_84 = r_83;
}
r_176 = r_84;
return r_176;
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_o8(mut v_20: Arc<String>, mut a0: Tstrata_kernel_blocks_Walk, mut v_9: Tstd_Map_3e2222ea, mut a2: Arc<String>) -> Tstrata_kernel_blocks_Walk {
let mut t_85: Arc<String>;
let mut t_86: u8;
let mut r_175: Tstrata_kernel_blocks_Walk;
let mut r_176: Tstrata_kernel_blocks_Walk;
t_85 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k3e975056();
t_86 = __nm_seq(&*{v_20.clone()}, &*{t_85});
if (t_86) != 0 {
let mut t_87: Arc<Vec<Arc<String>>>;
let mut x_88: Tstrata_kernel_blocks_Walk;
let mut t_89: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_90: Arc<String>;
let mut t_91: Tstd_Option_3ee93bd4;
let mut r_99: u8;
let mut r_101: Tstrata_kernel_blocks_Walk;
let mut x_102: Tstrata_kernel_blocks_Walk;
let mut t_103: Arc<String>;
let mut t_104: Tstd_Tuple2_44eaf6ca;
let mut r_133: Tstrata_kernel_blocks_Walk;
t_87 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2a447b27();
x_88 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_87, a2.clone());
t_89 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_90 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f5b194d();
t_91 = k_std_map_get_a108ffd7_u(t_89, v_9.clone(), t_90);
{ let __nm_s = t_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_99 = 0u8;
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_92: Tstrata_types_Json;
let mut r_98: u8;
v_92 = __f0;
{ let __nm_s = v_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C1(__f0) => {
r_98 = 1u8;
}
_ => {
r_98 = 0u8;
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
if (r_99) != 0 {
r_101 = x_88;
} else {
let mut t_100: Arc<String>;
t_100 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke02bd1ca();
r_101 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_88, a2.clone(), t_100);
}
x_102 = r_101;
t_103 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kef2ce339();
t_104 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_102, v_9, t_103, a2.clone());
{ let __nm_s = t_104.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_133 = t_104.f_1;
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
let mut v_105: Arc<Vec<Tstrata_types_Json>>;
let mut t_106: Big;
let mut t_107: Tstd_Tuple2_0828bfdf;
let mut t_108: Tstd_Tuple2_0828bfdf;
let mut t_110: u64;
let mut t_111: u64;
v_105 = __f0;
t_106 = Big::S(0i64);
t_107 = Tstd_Tuple2_0828bfdf { f_0: t_104.f_1, f_1: t_106 };
t_108 = t_107;
t_110 = 0u64;
t_111 = (v_105.len() as u64);
'l_L_112: loop {
__nm_tick("strata.kernel.blocks.Walk.block");
let mut t_109: Tstrata_types_Json;
let mut t_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut x_118: Arc<String>;
let mut r_130: Tstrata_kernel_blocks_Walk;
let mut t_131: Big;
let mut t_132: Big;
if ((((t_110) >= (t_111)) as u8)) != 0 {
break 'l_L_112;
} else {
}
t_109 = v_105[__nm_ix(t_110)].clone();
t_113 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k630f2575();
t_114 = __nm_bdec(t_108.f_1.clone());
t_115 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k074dd6e3();
t_116 = __nm_cat(t_114, &*{t_115});
t_117 = __nm_cat(t_113, &*{t_116});
x_118 = __nm_cat(a2.clone(), &*{t_117});
{ let __nm_s = t_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_126: Arc<Vec<Tstrata_types_Json>>;
let mut t_127: Big;
v_126 = __f0;
t_127 = Big::S(0i64);
r_130 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_108.f_0, v_126, x_118, t_127);
}
_ => {
let mut t_119: Arc<String>;
t_119 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k98b0f82d();
r_130 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_108.f_0, x_118, t_119);
}
}
}
t_131 = Big::S(1i64);
t_132 = __nm_badd(t_108.f_1, t_131);
t_108 = Tstd_Tuple2_0828bfdf { f_0: r_130, f_1: t_132 };
t_110 = (t_110).wrapping_add(1u64);
}
r_133 = t_108.f_0;
}
_ => {
__nm_trap();
}
}
}
r_175 = r_133;
} else {
let mut t_134: Arc<String>;
let mut t_135: u8;
let mut r_174: Tstrata_kernel_blocks_Walk;
t_134 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0064a324();
t_135 = __nm_seq(&*{v_20.clone()}, &*{t_134});
if (t_135) != 0 {
let mut t_136: Arc<Vec<Arc<String>>>;
let mut x_137: Tstrata_kernel_blocks_Walk;
let mut t_138: Arc<String>;
let mut t_139: Tstd_Tuple2_4ed55efb;
let mut r_146: Tstrata_kernel_blocks_Walk;
let mut x_147: Tstrata_kernel_blocks_Walk;
let mut t_148: Arc<String>;
let mut t_149: Tstd_Tuple2_4ed55efb;
t_136 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k60e1fd1c();
x_137 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_136, a2.clone());
t_138 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k88f9e37e();
t_139 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_137, v_9.clone(), t_138, a2.clone());
{ let __nm_s = t_139.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_146 = t_139.f_1;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_140: Arc<String>;
let mut t_142: Arc<dyn Fn(u32) -> u8>;
let mut t_143: u8;
let mut r_145: Tstrata_kernel_blocks_Walk;
v_140 = __f0;
t_142 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_blocks_Walk_block_bdf8931a_u_l_141(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_143 = k_std_str_all_chars_2cab6ee1_u(v_140, t_142);
if (t_143) != 0 {
r_145 = t_139.f_1;
} else {
let mut t_144: Arc<String>;
t_144 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k25591b3e();
r_145 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_139.f_1, a2.clone(), t_144);
}
r_146 = r_145;
}
_ => {
__nm_trap();
}
}
}
x_147 = r_146;
t_148 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k74c60141();
t_149 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_147, v_9, t_148, a2);
r_174 = t_149.f_1;
} else {
let mut t_150: Arc<String>;
let mut t_151: u8;
let mut r_173: Tstrata_kernel_blocks_Walk;
t_150 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k91fb3726();
t_151 = __nm_seq(&*{v_20.clone()}, &*{t_150});
if (t_151) != 0 {
let mut t_152: Arc<Vec<Arc<String>>>;
let mut x_153: Tstrata_kernel_blocks_Walk;
let mut t_154: Arc<String>;
let mut t_155: Tstd_Tuple2_4ed55efb;
let mut r_160: Tstrata_kernel_blocks_Walk;
let mut x_161: Tstrata_kernel_blocks_Walk;
let mut t_162: Arc<String>;
let mut t_163: Tstd_Tuple2_4ed55efb;
let mut t_164: Arc<String>;
let mut t_165: Tstd_Tuple2_4ed55efb;
t_152 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k65a9aecd();
x_153 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_152, a2.clone());
t_154 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke329aa87();
t_155 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_153, v_9.clone(), t_154, a2.clone());
{ let __nm_s = t_155.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_160 = t_155.f_1;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_156: Arc<String>;
let mut t_157: u8;
let mut r_159: Tstrata_kernel_blocks_Walk;
v_156 = __f0;
t_157 = k_strata_kernel_blocks_allowed_media_path_b879fa41(v_156);
if (t_157) != 0 {
r_159 = t_155.f_1;
} else {
let mut t_158: Arc<String>;
t_158 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kae8bb7a0();
r_159 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_155.f_1, a2.clone(), t_158);
}
r_160 = r_159;
}
_ => {
__nm_trap();
}
}
}
x_161 = r_160;
t_162 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2b4b7a23();
t_163 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_161, v_9.clone(), t_162, a2.clone());
t_164 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6b72d4a3();
t_165 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(t_163.f_1, v_9, t_164, a2);
r_173 = t_165.f_1;
} else {
let mut t_166: Arc<String>;
let mut t_167: u8;
let mut r_172: Tstrata_kernel_blocks_Walk;
t_166 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k1d0d852e();
t_167 = __nm_seq(&*{v_20.clone()}, &*{t_166});
if (t_167) != 0 {
let mut t_168: Arc<Vec<Arc<String>>>;
t_168 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke42a83c5();
r_172 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9, t_168, a2);
} else {
let mut t_169: Arc<String>;
let mut t_170: Arc<String>;
let mut t_171: Arc<String>;
t_169 = k_strata_kernel_debug_str_366768f8(v_20);
t_170 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0c6d786a();
t_171 = __nm_cat(t_169, &*{t_170});
r_172 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_171);
}
r_173 = r_172;
}
r_174 = r_173;
}
r_175 = r_174;
}
r_176 = r_175;
return r_176;
}

pub fn k_strata_kernel_blocks_Walk_blocks_df8edcae_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<Vec<Tstrata_types_Json>>, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Big;
let mut t_1: Tstd_Tuple2_0828bfdf;
let mut t_2: Tstd_Tuple2_0828bfdf;
let mut t_4: u64;
let mut t_5: u64;
t_0 = Big::S(0i64);
t_1 = Tstd_Tuple2_0828bfdf { f_0: a0, f_1: t_0 };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.blocks.Walk.blocks");
let mut t_3: Tstrata_types_Json;
let mut t_7: u8;
let mut r_16: Tstrata_kernel_blocks_Walk;
let mut t_17: Big;
let mut t_18: Big;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
t_7 = t_2.f_0.f_2.clone();
if (t_7) != 0 {
r_16 = t_2.f_0;
} else {
let mut t_8: Tstd_Tuple2_aaaa6434;
let mut r_15: Tstrata_kernel_blocks_Walk;
t_8 = k_strata_kernel_blocks_Walk_count_522e591e_u(t_2.f_0, a2.clone());
if (t_8.f_0) != 0 {
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_9 = k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k2fedeed9();
t_10 = __nm_bdec(t_2.f_1.clone());
t_11 = k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k12af6dfa();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = __nm_cat(t_9, &*{t_12});
t_14 = __nm_cat(a2.clone(), &*{t_13});
r_15 = k_strata_kernel_blocks_Walk_block_bdf8931a_u(t_8.f_1, t_3, t_14, a3.clone());
} else {
r_15 = t_8.f_1;
}
r_16 = r_15;
}
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_2.f_1, t_17);
t_2 = Tstd_Tuple2_0828bfdf { f_0: r_16, f_1: t_18 };
t_4 = (t_4).wrapping_add(1u64);
}
return t_2.f_0;
}

fn k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k12af6dfa__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k12af6dfa() -> Arc<String> { __nm_konst(14607774776917109705u64, "k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k12af6dfa", k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k12af6dfa__nm_init) }

fn k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k2fedeed9__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k2fedeed9() -> Arc<String> { __nm_konst(2858373380796181893u64, "k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k2fedeed9", k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k2fedeed9__nm_init) }

pub fn k_strata_kernel_blocks_Walk_count_522e591e_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<String>) -> Tstd_Tuple2_aaaa6434 {
let mut t_0: Big;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_15: Tstd_Tuple2_aaaa6434;
t_0 = Big::S(1i64);
x_1 = __nm_badd(a0.f_1, t_0);
t_2 = k_strata_kernel_blocks_MAX_NODES_e499c4f3(0u8);
t_3 = __nm_blt(t_2, x_1.clone());
if (t_3) != 0 {
let mut r_13: Tstd_Tuple2_aaaa6434;
if (a0.f_2.clone()) != 0 {
let mut t_4: Tstrata_kernel_blocks_Walk;
t_4 = Tstrata_kernel_blocks_Walk { f_0: a0.f_0, f_1: x_1, f_2: a0.f_2 };
r_13 = Tstd_Tuple2_aaaa6434 { f_0: 0u8, f_1: t_4 };
} else {
let mut t_5: Tstrata_kernel_blocks_Walk;
let mut t_6: Arc<String>;
let mut t_7: Big;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Tstrata_kernel_blocks_Walk;
t_5 = Tstrata_kernel_blocks_Walk { f_0: a0.f_0, f_1: x_1, f_2: 1u8 };
t_6 = k_strata_kernel_blocks_Walk_count_522e591e_u_k284bcab1();
t_7 = k_strata_kernel_blocks_MAX_NODES_e499c4f3(0u8);
t_8 = __nm_bdec(t_7);
t_9 = k_strata_kernel_blocks_Walk_count_522e591e_u_k450ff704();
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = __nm_cat(t_6, &*{t_10});
t_12 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_5, a1, t_11);
r_13 = Tstd_Tuple2_aaaa6434 { f_0: 0u8, f_1: t_12 };
}
r_15 = r_13;
} else {
let mut t_14: Tstrata_kernel_blocks_Walk;
t_14 = Tstrata_kernel_blocks_Walk { f_0: a0.f_0, f_1: x_1, f_2: a0.f_2 };
r_15 = Tstd_Tuple2_aaaa6434 { f_0: 1u8, f_1: t_14 };
}
return r_15;
}

fn k_strata_kernel_blocks_Walk_count_522e591e_u_k284bcab1__nm_init() -> Arc<String> {
return Arc::new(String::from("the body holds more than "));
}

pub fn k_strata_kernel_blocks_Walk_count_522e591e_u_k284bcab1() -> Arc<String> { __nm_konst(4833725800894020615u64, "k_strata_kernel_blocks_Walk_count_522e591e_u_k284bcab1", k_strata_kernel_blocks_Walk_count_522e591e_u_k284bcab1__nm_init) }

fn k_strata_kernel_blocks_Walk_count_522e591e_u_k450ff704__nm_init() -> Arc<String> {
return Arc::new(String::from(" nodes"));
}

pub fn k_strata_kernel_blocks_Walk_count_522e591e_u_k450ff704() -> Arc<String> { __nm_konst(3860983774794214692u64, "k_strata_kernel_blocks_Walk_count_522e591e_u_k450ff704", k_strata_kernel_blocks_Walk_count_522e591e_u_k450ff704__nm_init) }

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstrata_types_Json, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut r_149: Tstrata_kernel_blocks_Walk;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
v_9 = __f0;
r_149 = k_strata_kernel_blocks_Walk_inline_803234a3_u_o0(v_9, a0, a2, a3);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k047fb516();
r_149 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_0);
}
}
}
return r_149;
}

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k0016e5da__nm_init() -> Arc<String> {
return Arc::new(String::from("the value "));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k0016e5da() -> Arc<String> { __nm_konst(443992606647949290u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k0016e5da", k_strata_kernel_blocks_Walk_inline_803234a3_u_k0016e5da__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k047fb516__nm_init() -> Arc<String> {
return Arc::new(String::from("is not an object"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k047fb516() -> Arc<String> { __nm_konst(9122454274369487410u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k047fb516", k_strata_kernel_blocks_Walk_inline_803234a3_u_k047fb516__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k08fa090b__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("text")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k08fa090b() -> Arc<Vec<Arc<String>>> { __nm_konst(9956284173064190678u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k08fa090b", k_strata_kernel_blocks_Walk_inline_803234a3_u_k08fa090b__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k12812002__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k12812002() -> Arc<String> { __nm_konst(14646150565657293766u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k12812002", k_strata_kernel_blocks_Walk_inline_803234a3_u_k12812002__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k13c4c824__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("children")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k13c4c824() -> Arc<Vec<Arc<String>>> { __nm_konst(5481478892936197784u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k13c4c824", k_strata_kernel_blocks_Walk_inline_803234a3_u_k13c4c824__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k1aa2a9d4__nm_init() -> Arc<String> {
return Arc::new(String::from("value_type"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k1aa2a9d4() -> Arc<String> { __nm_konst(1759862964937149686u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k1aa2a9d4", k_strata_kernel_blocks_Walk_inline_803234a3_u_k1aa2a9d4__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k260084a2__nm_init() -> Arc<String> {
return Arc::new(String::from("code"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k260084a2() -> Arc<String> { __nm_konst(13135772024091573246u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k260084a2", k_strata_kernel_blocks_Walk_inline_803234a3_u_k260084a2__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k260ffaf8__nm_init() -> Arc<String> {
return Arc::new(String::from("the name of a value is lower-case letters, digits and underscores, beginning with a letter"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k260ffaf8() -> Arc<String> { __nm_konst(3839390378663654335u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k260ffaf8", k_strata_kernel_blocks_Walk_inline_803234a3_u_k260ffaf8__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k31199608__nm_init() -> Arc<String> {
return Arc::new(String::from(" is placed as "));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k31199608() -> Arc<String> { __nm_konst(11878483727341436143u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k31199608", k_strata_kernel_blocks_Walk_inline_803234a3_u_k31199608__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k33250cc8__nm_init() -> Arc<String> {
return Arc::new(String::from("strong"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k33250cc8() -> Arc<String> { __nm_konst(7411779776333296267u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k33250cc8", k_strata_kernel_blocks_Walk_inline_803234a3_u_k33250cc8__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k3389d047__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("href")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("children")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k3389d047() -> Arc<Vec<Arc<String>>> { __nm_konst(14952285224284770810u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k3389d047", k_strata_kernel_blocks_Walk_inline_803234a3_u_k3389d047__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k389eef7b__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("name")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("value_type")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k389eef7b() -> Arc<Vec<Arc<String>>> { __nm_konst(8137741322516312375u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k389eef7b", k_strata_kernel_blocks_Walk_inline_803234a3_u_k389eef7b__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k45a51a9a__nm_init() -> Arc<String> {
return Arc::new(String::from("link"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k45a51a9a() -> Arc<String> { __nm_konst(4294381418252095769u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k45a51a9a", k_strata_kernel_blocks_Walk_inline_803234a3_u_k45a51a9a__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k73fdc859__nm_init() -> Arc<String> {
return Arc::new(String::from("text"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k73fdc859() -> Arc<String> { __nm_konst(9872892335217357548u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k73fdc859", k_strata_kernel_blocks_Walk_inline_803234a3_u_k73fdc859__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k81b06abd__nm_init() -> Arc<String> {
return Arc::new(String::from("inline elements nest more than "));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k81b06abd() -> Arc<String> { __nm_konst(12217847007957560146u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k81b06abd", k_strata_kernel_blocks_Walk_inline_803234a3_u_k81b06abd__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k858b672e__nm_init() -> Arc<String> {
return Arc::new(String::from("the name of a token is lower-case letters, digits and underscores, beginning with a letter"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k858b672e() -> Arc<String> { __nm_konst(18341706533313638625u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k858b672e", k_strata_kernel_blocks_Walk_inline_803234a3_u_k858b672e__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k8985e3e8__nm_init() -> Arc<String> {
return Arc::new(String::from("href"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k8985e3e8() -> Arc<String> { __nm_konst(15812316226862091604u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k8985e3e8", k_strata_kernel_blocks_Walk_inline_803234a3_u_k8985e3e8__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k8a0c3f79__nm_init() -> Arc<String> {
return Arc::new(String::from("has no type"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k8a0c3f79() -> Arc<String> { __nm_konst(12216108084437926489u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k8a0c3f79", k_strata_kernel_blocks_Walk_inline_803234a3_u_k8a0c3f79__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k8eee6ff2__nm_init() -> Arc<String> {
return Arc::new(String::from(" here and as "));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k8eee6ff2() -> Arc<String> { __nm_konst(14638226231716469547u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k8eee6ff2", k_strata_kernel_blocks_Walk_inline_803234a3_u_k8eee6ff2__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k8f7cf309__nm_init() -> Arc<String> {
return Arc::new(String::from("em"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k8f7cf309() -> Arc<String> { __nm_konst(15938741810581185923u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k8f7cf309", k_strata_kernel_blocks_Walk_inline_803234a3_u_k8f7cf309__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k9775fb78__nm_init() -> Arc<String> {
return Arc::new(String::from(" before"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k9775fb78() -> Arc<String> { __nm_konst(7347067996831337861u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k9775fb78", k_strata_kernel_blocks_Walk_inline_803234a3_u_k9775fb78__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_ka06c90e9__nm_init() -> Arc<String> {
return Arc::new(String::from("type"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_ka06c90e9() -> Arc<String> { __nm_konst(14856807383613815141u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_ka06c90e9", k_strata_kernel_blocks_Walk_inline_803234a3_u_ka06c90e9__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kb3e14af1__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("name")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kb3e14af1() -> Arc<Vec<Arc<String>>> { __nm_konst(1952968245926358537u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_kb3e14af1", k_strata_kernel_blocks_Walk_inline_803234a3_u_kb3e14af1__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kc1ebed7b__nm_init() -> Arc<String> {
return Arc::new(String::from("children"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kc1ebed7b() -> Arc<String> { __nm_konst(3781404254506061926u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_kc1ebed7b", k_strata_kernel_blocks_Walk_inline_803234a3_u_kc1ebed7b__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kc5a00387__nm_init() -> Tstd_Option_19c89ba9 {
return Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C0) };
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kc5a00387() -> Tstd_Option_19c89ba9 { __nm_konst(15626296802620860609u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_kc5a00387", k_strata_kernel_blocks_Walk_inline_803234a3_u_kc5a00387__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kd9a8a022__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kd9a8a022() -> Arc<String> { __nm_konst(14254331472318555217u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_kd9a8a022", k_strata_kernel_blocks_Walk_inline_803234a3_u_kd9a8a022__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kdd580a5b__nm_init() -> Arc<String> {
return Arc::new(String::from("value_type is str, int, bool or time"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kdd580a5b() -> Arc<String> { __nm_konst(5897438109008810225u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_kdd580a5b", k_strata_kernel_blocks_Walk_inline_803234a3_u_kdd580a5b__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_ke815383b__nm_init() -> Arc<String> {
return Arc::new(String::from("token"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_ke815383b() -> Arc<String> { __nm_konst(9351050367095999914u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_ke815383b", k_strata_kernel_blocks_Walk_inline_803234a3_u_ke815383b__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kef6e696d__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not an inline type"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kef6e696d() -> Arc<String> { __nm_konst(3941868157278270058u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_kef6e696d", k_strata_kernel_blocks_Walk_inline_803234a3_u_kef6e696d__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kf95d92cb__nm_init() -> Arc<String> {
return Arc::new(String::from(".children"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kf95d92cb() -> Arc<String> { __nm_konst(9909833317287973922u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_kf95d92cb", k_strata_kernel_blocks_Walk_inline_803234a3_u_kf95d92cb__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kfa94a6c5__nm_init() -> Arc<String> {
return Arc::new(String::from(" deep"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kfa94a6c5() -> Arc<String> { __nm_konst(11620252885364539563u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_kfa94a6c5", k_strata_kernel_blocks_Walk_inline_803234a3_u_kfa94a6c5__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kff6817a4__nm_init() -> Arc<String> {
return Arc::new(String::from("a link carries a web (http, https) or mail (mailto) address, a path of the site or a fragment"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kff6817a4() -> Arc<String> { __nm_konst(6962626492525989968u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_kff6817a4", k_strata_kernel_blocks_Walk_inline_803234a3_u_kff6817a4__nm_init) }

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_o0(mut v_9: Tstd_Map_3e2222ea, mut a0: Tstrata_kernel_blocks_Walk, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Arc<String>;
let mut t_12: Tstd_Option_3ee93bd4;
let mut r_148: Tstrata_kernel_blocks_Walk;
let mut r_149: Tstrata_kernel_blocks_Walk;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_blocks_Walk_inline_803234a3_u_ka06c90e9();
t_12 = k_std_map_get_a108ffd7_u(t_10, v_9.clone(), t_11);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_13: Arc<String>;
t_13 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k8a0c3f79();
r_148 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_13);
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_14: Tstrata_types_Json;
v_14 = __f0;
r_148 = k_strata_kernel_blocks_Walk_inline_803234a3_u_o1(v_14, a0, v_9, a2, a3);
}
_ => {
__nm_trap();
}
}
}
r_149 = r_148;
return r_149;
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_o1(mut v_14: Tstrata_types_Json, mut a0: Tstrata_kernel_blocks_Walk, mut v_9: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut r_147: Tstrata_kernel_blocks_Walk;
let mut r_148: Tstrata_kernel_blocks_Walk;
{ let __nm_s = v_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_147 = k_strata_kernel_blocks_Walk_inline_803234a3_u_o2(v_20, a0, v_9, a2, a3);
}
_ => {
let mut t_15: Arc<String>;
t_15 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k8a0c3f79();
r_147 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_15);
}
}
}
r_148 = r_147;
return r_148;
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_o2(mut v_20: Arc<String>, mut a0: Tstrata_kernel_blocks_Walk, mut v_9: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_21: Arc<String>;
let mut t_22: u8;
let mut t_23: Arc<String>;
let mut t_24: u8;
let mut t_25: u8;
let mut r_142: Tstrata_kernel_blocks_Walk;
let mut r_147: Tstrata_kernel_blocks_Walk;
t_21 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k73fdc859();
t_22 = __nm_seq(&*{v_20.clone()}, &*{t_21});
t_23 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k260084a2();
t_24 = __nm_seq(&*{v_20.clone()}, &*{t_23});
t_25 = ((t_22) | (t_24));
if (t_25) != 0 {
let mut t_26: Arc<Vec<Arc<String>>>;
let mut x_27: Tstrata_kernel_blocks_Walk;
let mut t_28: Arc<String>;
let mut t_29: Tstd_Tuple2_4ed55efb;
t_26 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k08fa090b();
x_27 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_26, a2.clone());
t_28 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k73fdc859();
t_29 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_27, v_9, t_28, a2);
r_142 = t_29.f_1;
} else {
r_142 = k_strata_kernel_blocks_Walk_inline_803234a3_u_o3(v_20, a0, v_9, a2, a3);
}
r_147 = r_142;
return r_147;
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_o3(mut v_20: Arc<String>, mut a0: Tstrata_kernel_blocks_Walk, mut v_9: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_30: Arc<String>;
let mut t_31: u8;
let mut t_32: Arc<String>;
let mut t_33: u8;
let mut t_34: Arc<String>;
let mut t_35: u8;
let mut t_36: u8;
let mut t_37: u8;
let mut r_141: Tstrata_kernel_blocks_Walk;
let mut r_142: Tstrata_kernel_blocks_Walk;
t_30 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k8f7cf309();
t_31 = __nm_seq(&*{v_20.clone()}, &*{t_30});
t_32 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k33250cc8();
t_33 = __nm_seq(&*{v_20.clone()}, &*{t_32});
t_34 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k45a51a9a();
t_35 = __nm_seq(&*{v_20.clone()}, &*{t_34});
t_36 = ((t_33) | (t_35));
t_37 = ((t_31) | (t_36));
if (t_37) != 0 {
r_141 = k_strata_kernel_blocks_Walk_inline_803234a3_u_o4(v_20, a0, v_9, a2, a3);
} else {
r_141 = k_strata_kernel_blocks_Walk_inline_803234a3_u_o5(v_20, a0, v_9, a2);
}
r_142 = r_141;
return r_142;
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_o4(mut v_20: Arc<String>, mut a0: Tstrata_kernel_blocks_Walk, mut v_9: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_38: Arc<String>;
let mut t_39: u8;
let mut r_42: Tstrata_kernel_blocks_Walk;
let mut x_43: Tstrata_kernel_blocks_Walk;
let mut t_44: Arc<String>;
let mut t_45: u8;
let mut r_53: Tstrata_kernel_blocks_Walk;
let mut x_54: Tstrata_kernel_blocks_Walk;
let mut t_55: Big;
let mut t_56: u8;
let mut r_71: Tstrata_kernel_blocks_Walk;
let mut r_141: Tstrata_kernel_blocks_Walk;
t_38 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k45a51a9a();
t_39 = __nm_seq(&*{v_20.clone()}, &*{t_38});
if (t_39) != 0 {
let mut t_40: Arc<Vec<Arc<String>>>;
t_40 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k3389d047();
r_42 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_40, a2.clone());
} else {
let mut t_41: Arc<Vec<Arc<String>>>;
t_41 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k13c4c824();
r_42 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_41, a2.clone());
}
x_43 = r_42;
t_44 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k45a51a9a();
t_45 = __nm_seq(&*{v_20}, &*{t_44});
if (t_45) != 0 {
let mut t_46: Arc<String>;
let mut t_47: Tstd_Tuple2_4ed55efb;
let mut r_52: Tstrata_kernel_blocks_Walk;
t_46 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k8985e3e8();
t_47 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_43, v_9.clone(), t_46, a2.clone());
{ let __nm_s = t_47.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_52 = t_47.f_1;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_48: Arc<String>;
let mut t_49: u8;
let mut r_51: Tstrata_kernel_blocks_Walk;
v_48 = __f0;
t_49 = k_strata_kernel_blocks_allowed_href_4ab67ea3(v_48);
if (t_49) != 0 {
r_51 = t_47.f_1;
} else {
let mut t_50: Arc<String>;
t_50 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kff6817a4();
r_51 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_47.f_1, a2.clone(), t_50);
}
r_52 = r_51;
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
} else {
r_53 = x_43;
}
x_54 = r_53;
t_55 = k_strata_kernel_blocks_MAX_INLINE_DEPTH_b9715c84(0u8);
t_56 = __nm_ble(t_55, a3.clone());
if (t_56) != 0 {
let mut t_57: Arc<String>;
let mut t_58: Big;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
t_57 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k81b06abd();
t_58 = k_strata_kernel_blocks_MAX_INLINE_DEPTH_b9715c84(0u8);
t_59 = __nm_bdec(t_58);
t_60 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kfa94a6c5();
t_61 = __nm_cat(t_59, &*{t_60});
t_62 = __nm_cat(t_57, &*{t_61});
r_71 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_54, a2, t_62);
} else {
let mut t_63: Arc<String>;
let mut t_64: Tstd_Tuple2_44eaf6ca;
let mut r_70: Tstrata_kernel_blocks_Walk;
t_63 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kc1ebed7b();
t_64 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_54, v_9, t_63, a2.clone());
{ let __nm_s = t_64.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_70 = t_64.f_1;
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
let mut v_65: Arc<Vec<Tstrata_types_Json>>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Big;
let mut t_69: Big;
v_65 = __f0;
t_66 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kf95d92cb();
t_67 = __nm_cat(a2, &*{t_66});
t_68 = Big::S(1i64);
t_69 = __nm_badd(a3, t_68);
r_70 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_64.f_1, v_65, t_67, t_69);
}
_ => {
__nm_trap();
}
}
}
r_71 = r_70;
}
r_141 = r_71;
return r_141;
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_o5(mut v_20: Arc<String>, mut a0: Tstrata_kernel_blocks_Walk, mut v_9: Tstd_Map_3e2222ea, mut a2: Arc<String>) -> Tstrata_kernel_blocks_Walk {
let mut t_72: Arc<String>;
let mut t_73: u8;
let mut r_140: Tstrata_kernel_blocks_Walk;
let mut r_141: Tstrata_kernel_blocks_Walk;
t_72 = k_strata_kernel_blocks_Walk_inline_803234a3_u_ke815383b();
t_73 = __nm_seq(&*{v_20.clone()}, &*{t_72});
if (t_73) != 0 {
let mut t_74: Arc<Vec<Arc<String>>>;
let mut x_75: Tstrata_kernel_blocks_Walk;
let mut t_76: Arc<String>;
let mut t_77: Tstd_Tuple2_4ed55efb;
let mut r_88: Tstrata_kernel_blocks_Walk;
t_74 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kb3e14af1();
x_75 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_74, a2.clone());
t_76 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kd9a8a022();
t_77 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_75, v_9, t_76, a2.clone());
{ let __nm_s = t_77.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_88 = t_77.f_1;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_78: Arc<String>;
let mut t_79: u8;
let mut r_87: Tstrata_kernel_blocks_Walk;
v_78 = __f0;
t_79 = k_strata_kernel_blocks_is_name_8ec86330(v_78.clone());
if (t_79) != 0 {
let mut t_80: Tstrata_kernel_blocks_Analysis;
let mut t_81: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_82: Tstd_Set_284063f7;
let mut t_83: Tstrata_kernel_blocks_Analysis;
let mut t_84: Big;
let mut t_85: u8;
t_80 = t_77.f_1.f_0.clone();
t_81 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_82 = k_std_set_insert_9d1a40e7_u(t_81, t_80.f_1, v_78);
t_83 = Tstrata_kernel_blocks_Analysis { f_0: t_80.f_0, f_1: t_82, f_2: t_80.f_2 };
t_84 = t_77.f_1.f_1.clone();
t_85 = t_77.f_1.f_2;
r_87 = Tstrata_kernel_blocks_Walk { f_0: t_83, f_1: t_84, f_2: t_85 };
} else {
let mut t_86: Arc<String>;
t_86 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k858b672e();
r_87 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_77.f_1, a2, t_86);
}
r_88 = r_87;
}
_ => {
__nm_trap();
}
}
}
r_140 = r_88;
} else {
let mut t_89: Arc<String>;
let mut t_90: u8;
let mut r_139: Tstrata_kernel_blocks_Walk;
t_89 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k12812002();
t_90 = __nm_seq(&*{v_20.clone()}, &*{t_89});
if (t_90) != 0 {
let mut t_91: Arc<Vec<Arc<String>>>;
let mut x_92: Tstrata_kernel_blocks_Walk;
let mut t_93: Arc<String>;
let mut t_94: Tstd_Tuple2_4ed55efb;
let mut t_95: Arc<String>;
let mut t_96: Tstd_Tuple2_4ed55efb;
let mut r_103: Tstd_Tuple2_9e2e33cb;
let mut r_135: Tstrata_kernel_blocks_Walk;
t_91 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k389eef7b();
x_92 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_91, a2.clone());
t_93 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kd9a8a022();
t_94 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_92, v_9.clone(), t_93, a2.clone());
t_95 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k1aa2a9d4();
t_96 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(t_94.f_1, v_9, t_95, a2.clone());
{ let __nm_s = t_96.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_97: Tstd_Option_19c89ba9;
t_97 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kc5a00387();
r_103 = Tstd_Tuple2_9e2e33cb { f_0: t_97, f_1: t_96.f_1 };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_98: Arc<String>;
let mut x_99: Tstd_Option_19c89ba9;
let mut r_102: Tstrata_kernel_blocks_Walk;
v_98 = __f0;
x_99 = k_strata_kernel_blocks_ValueType_parse_8ea9a138(v_98);
{ let __nm_s = x_99.clone();
match &*__nm_s.v {
__nm_Tstd_Option_19c89ba9::C0 => {
let mut t_100: Arc<String>;
t_100 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kdd580a5b();
r_102 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_96.f_1, a2.clone(), t_100);
}
__nm_Tstd_Option_19c89ba9::C1(__f0) => {
r_102 = t_96.f_1;
}
_ => {
__nm_trap();
}
}
}
r_103 = Tstd_Tuple2_9e2e33cb { f_0: x_99, f_1: r_102 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = t_94.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_135 = r_103.f_1;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_104: Arc<String>;
let mut t_105: u8;
let mut r_134: Tstrata_kernel_blocks_Walk;
v_104 = __f0;
t_105 = k_strata_kernel_blocks_is_name_8ec86330(v_104.clone());
if (t_105) != 0 {
let mut r_132: Tstrata_kernel_blocks_Walk;
{ let __nm_s = r_103.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19c89ba9::C0 => {
r_132 = r_103.f_1;
}
__nm_Tstd_Option_19c89ba9::C1(__f0) => {
let mut v_106: Tstrata_kernel_blocks_ValueType;
let mut t_107: Tstrata_kernel_blocks_Analysis;
let mut t_108: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_109: Tstd_Option_19c89ba9;
let mut t_110: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_111: Tstd_Map_36675cd5;
let mut t_112: Tstrata_kernel_blocks_Analysis;
let mut t_113: Big;
let mut t_114: u8;
let mut x_115: Tstrata_kernel_blocks_Walk;
let mut r_131: Tstrata_kernel_blocks_Walk;
v_106 = __f0;
t_107 = r_103.f_1.f_0.clone();
t_108 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_109 = k_std_map_get_16f2f139_u(t_108, t_107.f_2.clone(), v_104.clone());
t_110 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_111 = k_std_map_insert_04ec931b_u(t_110, t_107.f_2, v_104.clone(), v_106.clone());
t_112 = Tstrata_kernel_blocks_Analysis { f_0: t_107.f_0, f_1: t_107.f_1, f_2: x_111 };
t_113 = r_103.f_1.f_1.clone();
t_114 = r_103.f_1.f_2;
x_115 = Tstrata_kernel_blocks_Walk { f_0: t_112, f_1: t_113, f_2: t_114 };
{ let __nm_s = x_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19c89ba9::C0 => {
r_131 = x_115;
}
__nm_Tstd_Option_19c89ba9::C1(__f0) => {
let mut v_116: Tstrata_kernel_blocks_ValueType;
let mut t_117: u8;
let mut r_130: Tstrata_kernel_blocks_Walk;
v_116 = __f0;
t_117 = k_strata_kernel_blocks_ValueType_eq_96df0bed_u(v_116.clone(), v_106.clone());
if (t_117) != 0 {
r_130 = x_115;
} else {
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
t_118 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k0016e5da();
t_119 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k31199608();
t_120 = k_strata_kernel_blocks_ValueType_as_str_72618c32(v_106);
t_121 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k8eee6ff2();
t_122 = k_strata_kernel_blocks_ValueType_as_str_72618c32(v_116);
t_123 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k9775fb78();
t_124 = __nm_cat(t_122, &*{t_123});
t_125 = __nm_cat(t_121, &*{t_124});
t_126 = __nm_cat(t_120, &*{t_125});
t_127 = __nm_cat(t_119, &*{t_126});
t_128 = __nm_cat(v_104, &*{t_127});
t_129 = __nm_cat(t_118, &*{t_128});
r_130 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_115, a2, t_129);
}
r_131 = r_130;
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
} else {
let mut t_133: Arc<String>;
t_133 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k260ffaf8();
r_134 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(r_103.f_1, a2, t_133);
}
r_135 = r_134;
}
_ => {
__nm_trap();
}
}
}
r_139 = r_135;
} else {
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
t_136 = k_strata_kernel_debug_str_366768f8(v_20);
t_137 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kef6e696d();
t_138 = __nm_cat(t_136, &*{t_137});
r_139 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_138);
}
r_140 = r_139;
}
r_141 = r_140;
return r_141;
}

pub fn k_strata_kernel_blocks_Walk_inlines_ea71072e_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<Vec<Tstrata_types_Json>>, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Big;
let mut t_1: Tstd_Tuple2_0828bfdf;
let mut t_2: Tstd_Tuple2_0828bfdf;
let mut t_4: u64;
let mut t_5: u64;
t_0 = Big::S(0i64);
t_1 = Tstd_Tuple2_0828bfdf { f_0: a0, f_1: t_0 };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.blocks.Walk.inlines");
let mut t_3: Tstrata_types_Json;
let mut t_7: u8;
let mut r_16: Tstrata_kernel_blocks_Walk;
let mut t_17: Big;
let mut t_18: Big;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
t_7 = t_2.f_0.f_2.clone();
if (t_7) != 0 {
r_16 = t_2.f_0;
} else {
let mut t_8: Tstd_Tuple2_aaaa6434;
let mut r_15: Tstrata_kernel_blocks_Walk;
t_8 = k_strata_kernel_blocks_Walk_count_522e591e_u(t_2.f_0, a2.clone());
if (t_8.f_0) != 0 {
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_9 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u_kee96b62c();
t_10 = __nm_bdec(t_2.f_1.clone());
t_11 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u_ke14f6914();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = __nm_cat(t_9, &*{t_12});
t_14 = __nm_cat(a2.clone(), &*{t_13});
r_15 = k_strata_kernel_blocks_Walk_inline_803234a3_u(t_8.f_1, t_3, t_14, a3.clone());
} else {
r_15 = t_8.f_1;
}
r_16 = r_15;
}
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_2.f_1, t_17);
t_2 = Tstd_Tuple2_0828bfdf { f_0: r_16, f_1: t_18 };
t_4 = (t_4).wrapping_add(1u64);
}
return t_2.f_0;
}

fn k_strata_kernel_blocks_Walk_inlines_ea71072e_u_ke14f6914__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_blocks_Walk_inlines_ea71072e_u_ke14f6914() -> Arc<String> { __nm_konst(14515835042720162051u64, "k_strata_kernel_blocks_Walk_inlines_ea71072e_u_ke14f6914", k_strata_kernel_blocks_Walk_inlines_ea71072e_u_ke14f6914__nm_init) }

fn k_strata_kernel_blocks_Walk_inlines_ea71072e_u_kee96b62c__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_blocks_Walk_inlines_ea71072e_u_kee96b62c() -> Arc<String> { __nm_konst(9142491416629479753u64, "k_strata_kernel_blocks_Walk_inlines_ea71072e_u_kee96b62c", k_strata_kernel_blocks_Walk_inlines_ea71072e_u_kee96b62c__nm_init) }

pub fn k_strata_kernel_blocks_Walk_list_1063085f_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstd_Tuple2_44eaf6ca {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_3ee93bd4;
let mut r_34: Tstd_Tuple2_44eaf6ca;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_a108ffd7_u(t_0, a1, a2.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_2: Tstd_Option_dd0b56c6;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Tstrata_kernel_blocks_Walk;
t_2 = k_strata_kernel_blocks_Walk_list_1063085f_u_kc360fc87();
t_3 = k_strata_kernel_blocks_Walk_list_1063085f_u_k686cfba2();
t_4 = __nm_cat(t_3, &*{a2});
t_5 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_4);
r_34 = Tstd_Tuple2_44eaf6ca { f_0: t_2, f_1: t_5 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_6: Tstrata_types_Json;
let mut r_33: Tstd_Tuple2_44eaf6ca;
v_6 = __f0;
{ let __nm_s = v_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_26: Arc<Vec<Tstrata_types_Json>>;
let mut t_27: Tstd_Option_dd0b56c6;
v_26 = __f0;
t_27 = Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C1(v_26)) };
r_33 = Tstd_Tuple2_44eaf6ca { f_0: t_27, f_1: a0 };
}
_ => {
let mut t_7: Tstd_Option_dd0b56c6;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Tstrata_kernel_blocks_Walk;
t_7 = k_strata_kernel_blocks_Walk_list_1063085f_u_kc360fc87();
t_8 = k_strata_kernel_blocks_Walk_list_1063085f_u_ka2d2eed4();
t_9 = __nm_cat(a2, &*{t_8});
t_10 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_9);
r_33 = Tstd_Tuple2_44eaf6ca { f_0: t_7, f_1: t_10 };
}
}
}
r_34 = r_33;
}
_ => {
__nm_trap();
}
}
}
return r_34;
}

fn k_strata_kernel_blocks_Walk_list_1063085f_u_k686cfba2__nm_init() -> Arc<String> {
return Arc::new(String::from("has no "));
}

pub fn k_strata_kernel_blocks_Walk_list_1063085f_u_k686cfba2() -> Arc<String> { __nm_konst(14230290864621002751u64, "k_strata_kernel_blocks_Walk_list_1063085f_u_k686cfba2", k_strata_kernel_blocks_Walk_list_1063085f_u_k686cfba2__nm_init) }

fn k_strata_kernel_blocks_Walk_list_1063085f_u_ka2d2eed4__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a list"));
}

pub fn k_strata_kernel_blocks_Walk_list_1063085f_u_ka2d2eed4() -> Arc<String> { __nm_konst(8725848898098685025u64, "k_strata_kernel_blocks_Walk_list_1063085f_u_ka2d2eed4", k_strata_kernel_blocks_Walk_list_1063085f_u_ka2d2eed4__nm_init) }

fn k_strata_kernel_blocks_Walk_list_1063085f_u_kc360fc87__nm_init() -> Tstd_Option_dd0b56c6 {
return Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C0) };
}

pub fn k_strata_kernel_blocks_Walk_list_1063085f_u_kc360fc87() -> Tstd_Option_dd0b56c6 { __nm_konst(10948413805861064957u64, "k_strata_kernel_blocks_Walk_list_1063085f_u_kc360fc87", k_strata_kernel_blocks_Walk_list_1063085f_u_kc360fc87__nm_init) }

pub fn k_strata_kernel_blocks_Walk_only_4e8a9c27_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstd_Map_3e2222ea, mut a2: Arc<Vec<Arc<String>>>, mut a3: Arc<String>) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Tstrata_kernel_blocks_Walk;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_map_keys_8a6066dc(a1);
t_1 = a0;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.blocks.Walk.only");
let mut t_2: Arc<String>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_9: u8;
let mut r_15: Tstrata_kernel_blocks_Walk;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_8 = { let __c0 = t_2.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_blocks_Walk_only_4e8a9c27_u_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_9 = k_std_array_any_2cbde623_u(t_8, a2.clone());
if (t_9) != 0 {
r_15 = t_1;
} else {
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_10 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u_k4cda0542();
t_11 = k_strata_kernel_debug_str_366768f8(t_2);
t_12 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u_kcc3c20f4();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = __nm_cat(t_10, &*{t_13});
r_15 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_1, a3.clone(), t_14);
}
t_1 = r_15;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_blocks_Walk_only_4e8a9c27_u_k4cda0542__nm_init() -> Arc<String> {
return Arc::new(String::from("has the member "));
}

pub fn k_strata_kernel_blocks_Walk_only_4e8a9c27_u_k4cda0542() -> Arc<String> { __nm_konst(1104812287001237158u64, "k_strata_kernel_blocks_Walk_only_4e8a9c27_u_k4cda0542", k_strata_kernel_blocks_Walk_only_4e8a9c27_u_k4cda0542__nm_init) }

fn k_strata_kernel_blocks_Walk_only_4e8a9c27_u_kcc3c20f4__nm_init() -> Arc<String> {
return Arc::new(String::from(", which its type does not"));
}

pub fn k_strata_kernel_blocks_Walk_only_4e8a9c27_u_kcc3c20f4() -> Arc<String> { __nm_konst(9181070830317154136u64, "k_strata_kernel_blocks_Walk_only_4e8a9c27_u_kcc3c20f4", k_strata_kernel_blocks_Walk_only_4e8a9c27_u_kcc3c20f4__nm_init) }

pub fn k_strata_kernel_blocks_Walk_only_4e8a9c27_u_l_6(mut cp_7: Arc<String>, mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{cp_7});
}

pub fn k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<String>, mut a2: Arc<String>) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_14: Tstrata_kernel_blocks_Walk;
t_0 = a0.f_0.f_0.clone();
t_1 = __nm_bofu(((({t_0}.len() as u64)) as u128));
t_2 = k_strata_kernel_blocks_MAX_PROBLEMS_8095407d(0u8);
t_3 = __nm_blt(t_1, t_2);
if (t_3) != 0 {
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<Vec<Arc<String>>>;
let mut t_11: Tstd_Set_284063f7;
let mut t_12: Tstd_Map_36675cd5;
let mut t_13: Tstrata_kernel_blocks_Analysis;
t_4 = a0.f_0.f_0.clone();
t_5 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_kdb343a12();
t_6 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_k3d6ae5b4();
t_7 = __nm_cat(t_6, &*{a2});
t_8 = __nm_cat(a1, &*{t_7});
t_9 = __nm_cat(t_5, &*{t_8});
t_10 = { let mut __t = t_4; let __v = t_9; __nm_push("strata.kernel.blocks.Walk.problem", &mut __t, __v); __t };
t_11 = a0.f_0.f_1.clone();
t_12 = a0.f_0.f_2;
t_13 = Tstrata_kernel_blocks_Analysis { f_0: t_10, f_1: t_11, f_2: t_12 };
r_14 = Tstrata_kernel_blocks_Walk { f_0: t_13, f_1: a0.f_1, f_2: a0.f_2 };
} else {
r_14 = a0;
}
return r_14;
}

fn k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_k3d6ae5b4__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_k3d6ae5b4() -> Arc<String> { __nm_konst(11695377356761409525u64, "k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_k3d6ae5b4", k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_k3d6ae5b4__nm_init) }

fn k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_kdb343a12__nm_init() -> Arc<String> {
return Arc::new(String::from("at "));
}

pub fn k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_kdb343a12() -> Arc<String> { __nm_konst(166288410910129728u64, "k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_kdb343a12", k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_kdb343a12__nm_init) }

pub fn k_strata_kernel_blocks_Walk_string_0ec854f2_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstd_Tuple2_4ed55efb {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_3ee93bd4;
let mut r_34: Tstd_Tuple2_4ed55efb;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_a108ffd7_u(t_0, a1, a2.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Tstrata_kernel_blocks_Walk;
t_2 = k_strata_kernel_blocks_Walk_string_0ec854f2_u_k92efcd16();
t_3 = k_strata_kernel_blocks_Walk_string_0ec854f2_u_kd665eecc();
t_4 = __nm_cat(t_3, &*{a2});
t_5 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_4);
r_34 = Tstd_Tuple2_4ed55efb { f_0: t_2, f_1: t_5 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_6: Tstrata_types_Json;
let mut r_33: Tstd_Tuple2_4ed55efb;
v_6 = __f0;
{ let __nm_s = v_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_21: Arc<String>;
let mut t_22: Tstd_Option_ac72a09a;
v_21 = __f0;
t_22 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_21)) };
r_33 = Tstd_Tuple2_4ed55efb { f_0: t_22, f_1: a0 };
}
_ => {
let mut t_7: Tstd_Option_ac72a09a;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Tstrata_kernel_blocks_Walk;
t_7 = k_strata_kernel_blocks_Walk_string_0ec854f2_u_k92efcd16();
t_8 = k_strata_kernel_blocks_Walk_string_0ec854f2_u_k89c76c8a();
t_9 = __nm_cat(a2, &*{t_8});
t_10 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_9);
r_33 = Tstd_Tuple2_4ed55efb { f_0: t_7, f_1: t_10 };
}
}
}
r_34 = r_33;
}
_ => {
__nm_trap();
}
}
}
return r_34;
}

fn k_strata_kernel_blocks_Walk_string_0ec854f2_u_k89c76c8a__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not text"));
}

pub fn k_strata_kernel_blocks_Walk_string_0ec854f2_u_k89c76c8a() -> Arc<String> { __nm_konst(173431532535227521u64, "k_strata_kernel_blocks_Walk_string_0ec854f2_u_k89c76c8a", k_strata_kernel_blocks_Walk_string_0ec854f2_u_k89c76c8a__nm_init) }

fn k_strata_kernel_blocks_Walk_string_0ec854f2_u_k92efcd16__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_blocks_Walk_string_0ec854f2_u_k92efcd16() -> Tstd_Option_ac72a09a { __nm_konst(9152418426292083559u64, "k_strata_kernel_blocks_Walk_string_0ec854f2_u_k92efcd16", k_strata_kernel_blocks_Walk_string_0ec854f2_u_k92efcd16__nm_init) }

fn k_strata_kernel_blocks_Walk_string_0ec854f2_u_kd665eecc__nm_init() -> Arc<String> {
return Arc::new(String::from("has no "));
}

pub fn k_strata_kernel_blocks_Walk_string_0ec854f2_u_kd665eecc() -> Arc<String> { __nm_konst(12383928561799377192u64, "k_strata_kernel_blocks_Walk_string_0ec854f2_u_kd665eecc", k_strata_kernel_blocks_Walk_string_0ec854f2_u_kd665eecc__nm_init) }

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3(mut a0: Arc<String>) -> u8 {
let mut x_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: u8;
let mut t_3: Arc<String>;
let mut t_4: u8;
let mut t_5: u8;
let mut t_6: u8;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut t_13: Arc<String>;
let mut t_14: u8;
let mut t_15: u8;
let mut t_16: u8;
let mut t_17: u8;
let mut t_18: u8;
let mut t_22: Arc<dyn Fn(u32) -> u8>;
let mut t_23: u8;
let mut t_24: u8;
x_0 = k_std_str_lower_ascii_e68674d5(a0.clone());
t_1 = k_strata_kernel_blocks_allowed_href_4ab67ea3_k8b1a5734();
t_2 = k_std_str_starts_with_27c40306_u(a0.clone(), t_1);
t_3 = k_strata_kernel_blocks_allowed_href_4ab67ea3_ke5c1b93a();
t_4 = k_std_str_starts_with_27c40306_u(a0.clone(), t_3);
t_5 = ((t_4) ^ (1u8));
t_6 = ((t_2) & (t_5));
t_7 = k_strata_kernel_blocks_allowed_href_4ab67ea3_k93e0ba4f();
t_8 = k_std_str_starts_with_27c40306_u(a0.clone(), t_7);
t_9 = k_strata_kernel_blocks_allowed_href_4ab67ea3_k86c43a3d();
t_10 = k_std_str_starts_with_27c40306_u(x_0.clone(), t_9);
t_11 = k_strata_kernel_blocks_allowed_href_4ab67ea3_k3a26938a();
t_12 = k_std_str_starts_with_27c40306_u(x_0.clone(), t_11);
t_13 = k_strata_kernel_blocks_allowed_href_4ab67ea3_k9d62714d();
t_14 = k_std_str_starts_with_27c40306_u(x_0, t_13);
t_15 = ((t_12) | (t_14));
t_16 = ((t_10) | (t_15));
t_17 = ((t_8) | (t_16));
t_18 = ((t_6) | (t_17));
t_22 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_blocks_allowed_href_4ab67ea3_l_19(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_23 = k_std_str_any_chars_0109a723_u(a0, t_22);
t_24 = ((t_23) ^ (1u8));
return ((t_18) & (t_24));
}

fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k3a26938a__nm_init() -> Arc<String> {
return Arc::new(String::from("http://"));
}

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k3a26938a() -> Arc<String> { __nm_konst(6335148728426769220u64, "k_strata_kernel_blocks_allowed_href_4ab67ea3_k3a26938a", k_strata_kernel_blocks_allowed_href_4ab67ea3_k3a26938a__nm_init) }

fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k86c43a3d__nm_init() -> Arc<String> {
return Arc::new(String::from("https://"));
}

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k86c43a3d() -> Arc<String> { __nm_konst(17034288005716884010u64, "k_strata_kernel_blocks_allowed_href_4ab67ea3_k86c43a3d", k_strata_kernel_blocks_allowed_href_4ab67ea3_k86c43a3d__nm_init) }

fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k8b1a5734__nm_init() -> Arc<String> {
return Arc::new(String::from("/"));
}

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k8b1a5734() -> Arc<String> { __nm_konst(11068906231320601406u64, "k_strata_kernel_blocks_allowed_href_4ab67ea3_k8b1a5734", k_strata_kernel_blocks_allowed_href_4ab67ea3_k8b1a5734__nm_init) }

fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k93e0ba4f__nm_init() -> Arc<String> {
return Arc::new(String::from("#"));
}

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k93e0ba4f() -> Arc<String> { __nm_konst(11262211497779956339u64, "k_strata_kernel_blocks_allowed_href_4ab67ea3_k93e0ba4f", k_strata_kernel_blocks_allowed_href_4ab67ea3_k93e0ba4f__nm_init) }

fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k9d62714d__nm_init() -> Arc<String> {
return Arc::new(String::from("mailto:"));
}

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k9d62714d() -> Arc<String> { __nm_konst(13060596573692465462u64, "k_strata_kernel_blocks_allowed_href_4ab67ea3_k9d62714d", k_strata_kernel_blocks_allowed_href_4ab67ea3_k9d62714d__nm_init) }

fn k_strata_kernel_blocks_allowed_href_4ab67ea3_ke5c1b93a__nm_init() -> Arc<String> {
return Arc::new(String::from("//"));
}

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3_ke5c1b93a() -> Arc<String> { __nm_konst(15788596310855251905u64, "k_strata_kernel_blocks_allowed_href_4ab67ea3_ke5c1b93a", k_strata_kernel_blocks_allowed_href_4ab67ea3_ke5c1b93a__nm_init) }

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3_l_19(mut a0: u32) -> u8 {
let mut t_20: u8;
let mut r_21: u8;
t_20 = k_std_char_is_control_b4631d9b(a0);
if (t_20) != 0 {
r_21 = 1u8;
} else {
r_21 = k_std_char_is_whitespace_b1bb973e(a0);
}
return r_21;
}

pub fn k_strata_kernel_blocks_allowed_media_path_b879fa41(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut t_2: Arc<String>;
let mut t_3: u8;
let mut t_4: u8;
let mut t_22: Arc<dyn Fn(u32) -> u8>;
let mut t_23: u8;
let mut t_24: u8;
t_0 = k_strata_kernel_blocks_allowed_media_path_b879fa41_k10688200();
t_1 = k_std_str_starts_with_27c40306_u(a0.clone(), t_0);
t_2 = k_strata_kernel_blocks_allowed_media_path_b879fa41_kb2012f80();
t_3 = k_std_str_contains_d3ca5232_u(a0.clone(), t_2);
t_4 = ((t_3) ^ (1u8));
t_22 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_blocks_allowed_media_path_b879fa41_l_5(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_23 = k_std_str_all_chars_2cab6ee1_u(a0, t_22);
t_24 = ((t_4) & (t_23));
return ((t_1) & (t_24));
}

fn k_strata_kernel_blocks_allowed_media_path_b879fa41_k10688200__nm_init() -> Arc<String> {
return Arc::new(String::from("/media/"));
}

pub fn k_strata_kernel_blocks_allowed_media_path_b879fa41_k10688200() -> Arc<String> { __nm_konst(18291552935928743u64, "k_strata_kernel_blocks_allowed_media_path_b879fa41_k10688200", k_strata_kernel_blocks_allowed_media_path_b879fa41_k10688200__nm_init) }

fn k_strata_kernel_blocks_allowed_media_path_b879fa41_kb2012f80__nm_init() -> Arc<String> {
return Arc::new(String::from(".."));
}

pub fn k_strata_kernel_blocks_allowed_media_path_b879fa41_kb2012f80() -> Arc<String> { __nm_konst(18402982331312382600u64, "k_strata_kernel_blocks_allowed_media_path_b879fa41_kb2012f80", k_strata_kernel_blocks_allowed_media_path_b879fa41_kb2012f80__nm_init) }

pub fn k_strata_kernel_blocks_allowed_media_path_b879fa41_l_5(mut a0: u32) -> u8 {
let mut t_6: u8;
let mut r_21: u8;
t_6 = k_std_char_is_ascii_alnum_1395ebdd(a0);
if (t_6) != 0 {
r_21 = 1u8;
} else {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: u8;
let mut r_20: u8;
t_7 = k_std_char_code_b1b749bb(a0);
t_8 = Big::S(47i64);
t_9 = __nm_beq(t_7, t_8);
if (t_9) != 0 {
r_20 = 1u8;
} else {
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: u8;
let mut r_19: u8;
t_10 = k_std_char_code_b1b749bb(a0);
t_11 = Big::S(45i64);
t_12 = __nm_beq(t_10, t_11);
if (t_12) != 0 {
r_19 = 1u8;
} else {
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: u8;
let mut r_18: u8;
t_13 = k_std_char_code_b1b749bb(a0);
t_14 = Big::S(95i64);
t_15 = __nm_beq(t_13, t_14);
if (t_15) != 0 {
r_18 = 1u8;
} else {
let mut t_16: Big;
let mut t_17: Big;
t_16 = k_std_char_code_b1b749bb(a0);
t_17 = Big::S(46i64);
r_18 = __nm_beq(t_16, t_17);
}
r_19 = r_18;
}
r_20 = r_19;
}
r_21 = r_20;
}
return r_21;
}

pub fn k_strata_kernel_blocks_analyse_7967b7b1(mut a0: Arc<String>) -> Tstrata_kernel_blocks_Analysis {
let mut x_0: Tstd_Set_284063f7;
let mut x_1: Tstd_Map_36675cd5;
let mut x_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<String>;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut x_5: Tstrata_kernel_blocks_Analysis;
let mut t_6: Tstrata_kernel_blocks_Analysis;
let mut t_7: Big;
let mut x_8: Tstrata_kernel_blocks_Walk;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: u8;
let mut r_35: Tstrata_kernel_blocks_Analysis;
x_0 = k_std_set_empty_f00da84b();
x_1 = k_std_map_empty_11ab1106();
x_2 = k_strata_kernel_blocks_analyse_7967b7b1_k2ba4f160();
t_3 = k_strata_kernel_blocks_analyse_7967b7b1_k413dcd0a();
t_4 = { let mut __t = x_2.clone(); let __v = t_3; __nm_push("strata.kernel.blocks.analyse", &mut __t, __v); __t };
x_5 = Tstrata_kernel_blocks_Analysis { f_0: t_4, f_1: x_0.clone(), f_2: x_1.clone() };
t_6 = Tstrata_kernel_blocks_Analysis { f_0: x_2.clone(), f_1: x_0.clone(), f_2: x_1.clone() };
t_7 = Big::S(0i64);
x_8 = Tstrata_kernel_blocks_Walk { f_0: t_6, f_1: t_7, f_2: 0u8 };
t_9 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_10 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_11 = __nm_blt(t_9, t_10);
if (t_11) != 0 {
let mut t_12: Arc<String>;
let mut t_13: Big;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<Vec<Arc<String>>>;
t_12 = k_strata_kernel_blocks_analyse_7967b7b1_k3ac45242();
t_13 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_14 = __nm_bdec(t_13);
t_15 = k_strata_kernel_blocks_analyse_7967b7b1_k9ad975dc();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = __nm_cat(t_12, &*{t_16});
t_18 = { let mut __t = x_2; let __v = t_17; __nm_push("strata.kernel.blocks.analyse", &mut __t, __v); __t };
r_35 = Tstrata_kernel_blocks_Analysis { f_0: t_18, f_1: x_0, f_2: x_1 };
} else {
let mut t_19: Tstrata_types_Result_9fb7268b;
let mut r_34: Tstrata_kernel_blocks_Analysis;
t_19 = k_strata_kernel_json_from_str_23ac16b2(a0);
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9fb7268b::C0(__f0) => {
let mut v_20: Tstrata_types_Json;
let mut r_29: Tstrata_kernel_blocks_Analysis;
v_20 = __f0;
{ let __nm_s = v_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_24: Arc<Vec<Tstrata_types_Json>>;
let mut t_25: Arc<String>;
let mut t_26: Big;
let mut t_27: Tstrata_kernel_blocks_Walk;
v_24 = __f0;
t_25 = k_strata_kernel_blocks_analyse_7967b7b1_kbb554519();
t_26 = Big::S(0i64);
t_27 = k_strata_kernel_blocks_Walk_blocks_df8edcae_u(x_8, v_24, t_25, t_26);
r_29 = t_27.f_0;
}
_ => {
r_29 = x_5;
}
}
}
r_34 = r_29;
}
__nm_Tstrata_types_Result_9fb7268b::C1(__f0) => {
let mut v_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<Vec<Arc<String>>>;
v_30 = __f0;
t_31 = k_strata_kernel_blocks_analyse_7967b7b1_kbe4ab03b();
t_32 = __nm_cat(t_31, &*{v_30});
t_33 = { let mut __t = x_2; let __v = t_32; __nm_push("strata.kernel.blocks.analyse", &mut __t, __v); __t };
r_34 = Tstrata_kernel_blocks_Analysis { f_0: t_33, f_1: x_0, f_2: x_1 };
}
_ => {
__nm_trap();
}
}
}
r_35 = r_34;
}
return r_35;
}

fn k_strata_kernel_blocks_analyse_7967b7b1_k2ba4f160__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_blocks_analyse_7967b7b1_k2ba4f160() -> Arc<Vec<Arc<String>>> { __nm_konst(17351151278728356932u64, "k_strata_kernel_blocks_analyse_7967b7b1_k2ba4f160", k_strata_kernel_blocks_analyse_7967b7b1_k2ba4f160__nm_init) }

fn k_strata_kernel_blocks_analyse_7967b7b1_k3ac45242__nm_init() -> Arc<String> {
return Arc::new(String::from("is longer than "));
}

pub fn k_strata_kernel_blocks_analyse_7967b7b1_k3ac45242() -> Arc<String> { __nm_konst(1828383753105310099u64, "k_strata_kernel_blocks_analyse_7967b7b1_k3ac45242", k_strata_kernel_blocks_analyse_7967b7b1_k3ac45242__nm_init) }

fn k_strata_kernel_blocks_analyse_7967b7b1_k413dcd0a__nm_init() -> Arc<String> {
return Arc::new(String::from("is not a list of blocks"));
}

pub fn k_strata_kernel_blocks_analyse_7967b7b1_k413dcd0a() -> Arc<String> { __nm_konst(1027514104753035732u64, "k_strata_kernel_blocks_analyse_7967b7b1_k413dcd0a", k_strata_kernel_blocks_analyse_7967b7b1_k413dcd0a__nm_init) }

fn k_strata_kernel_blocks_analyse_7967b7b1_k9ad975dc__nm_init() -> Arc<String> {
return Arc::new(String::from(" bytes"));
}

pub fn k_strata_kernel_blocks_analyse_7967b7b1_k9ad975dc() -> Arc<String> { __nm_konst(7039518135583995230u64, "k_strata_kernel_blocks_analyse_7967b7b1_k9ad975dc", k_strata_kernel_blocks_analyse_7967b7b1_k9ad975dc__nm_init) }

fn k_strata_kernel_blocks_analyse_7967b7b1_kbb554519__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_blocks_analyse_7967b7b1_kbb554519() -> Arc<String> { __nm_konst(2616969577596214252u64, "k_strata_kernel_blocks_analyse_7967b7b1_kbb554519", k_strata_kernel_blocks_analyse_7967b7b1_kbb554519__nm_init) }

fn k_strata_kernel_blocks_analyse_7967b7b1_kbe4ab03b__nm_init() -> Arc<String> {
return Arc::new(String::from("is not JSON text: "));
}

pub fn k_strata_kernel_blocks_analyse_7967b7b1_kbe4ab03b() -> Arc<String> { __nm_konst(982309603020145616u64, "k_strata_kernel_blocks_analyse_7967b7b1_kbe4ab03b", k_strata_kernel_blocks_analyse_7967b7b1_kbe4ab03b__nm_init) }

pub fn k_strata_kernel_blocks_is_name_8ec86330(mut a0: Arc<String>) -> u8 {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_19: u8;
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = Big::S(64i64);
t_2 = __nm_ble(t_0, t_1);
if (t_2) != 0 {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_18: u8;
t_3 = Big::S(0i64);
t_4 = k_std_str_char_len_96e96389(a0.clone());
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
let mut t_6: Big;
let mut t_7: u32;
let mut t_8: u8;
let mut r_17: u8;
t_6 = Big::S(0i64);
t_7 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_6);
t_8 = k_std_char_is_ascii_lower_bf9a6c9e(t_7);
if (t_8) != 0 {
let mut t_16: Arc<dyn Fn(u32) -> u8>;
t_16 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_blocks_is_name_8ec86330_l_9(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_17 = k_std_str_all_chars_2cab6ee1_u(a0, t_16);
} else {
r_17 = 0u8;
}
r_18 = r_17;
} else {
r_18 = 0u8;
}
r_19 = r_18;
} else {
r_19 = 0u8;
}
return r_19;
}

pub fn k_strata_kernel_blocks_is_name_8ec86330_l_9(mut a0: u32) -> u8 {
let mut t_10: u8;
let mut r_15: u8;
t_10 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_10) != 0 {
r_15 = 1u8;
} else {
let mut t_11: u8;
let mut r_14: u8;
t_11 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_11) != 0 {
r_14 = 1u8;
} else {
let mut t_12: Big;
let mut t_13: Big;
t_12 = k_std_char_code_b1b749bb(a0);
t_13 = Big::S(95i64);
r_14 = __nm_beq(t_12, t_13);
}
r_15 = r_14;
}
return r_15;
}

pub fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_47: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0.f_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_036c948e::C0 => {
r_47 = a1;
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
let mut v_0: Tstd_Map_d4f4b733;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_12: Arc<Vec<Arc<String>>>;
let mut x_13: Arc<Vec<Arc<String>>>;
let mut t_14: Arc<Vec<Tstd_Tuple2_50e573b2>>;
let mut t_15: Arc<Vec<Arc<String>>>;
let mut t_17: u64;
let mut t_18: u64;
v_0 = __f0;
x_1 = k_std_map_size_130262b0(v_0.clone());
t_2 = k_strata_kernel_limits_MAX_CAPABILITIES_0b0ce2a3(0u8);
t_3 = __nm_blt(t_2, x_1.clone());
if (t_3) != 0 {
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Big;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
t_4 = k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8589106a();
t_5 = __nm_bdec(x_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_capabilities_declaration_p_9ea03c70_u_kf76968a9();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_limits_MAX_CAPABILITIES_0b0ce2a3(0u8);
t_10 = __nm_bdec(t_9);
t_11 = __nm_cat(t_8, &*{t_10});
r_12 = { let mut __t = a1; let __v = t_11; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_12 = a1;
}
x_13 = r_12;
t_14 = k_std_map_entries_8f7f0b54(v_0);
t_15 = x_13;
t_17 = 0u64;
t_18 = (t_14.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.capabilities.declaration_problems");
let mut t_16: Tstd_Tuple2_50e573b2;
let mut x_20: Arc<String>;
let mut t_21: Tstrata_types_CapabilityName;
let mut x_22: Arc<String>;
let mut t_23: Arc<String>;
let mut x_24: Arc<String>;
let mut t_25: Tstrata_types_CapabilityName;
let mut t_26: u8;
let mut t_27: u8;
let mut r_31: Arc<Vec<Arc<String>>>;
let mut x_32: Arc<Vec<Arc<String>>>;
let mut t_33: u8;
let mut t_34: u8;
let mut r_37: Arc<Vec<Arc<String>>>;
let mut x_38: Arc<Vec<Arc<String>>>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: u8;
let mut r_45: Arc<Vec<Arc<String>>>;
let mut x_46: Arc<Vec<Arc<String>>>;
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_14[__nm_ix(t_17)].clone();
x_20 = t_16.f_0.f_0.clone();
t_21 = t_16.f_1.f_0.clone();
x_22 = t_21.f_0;
t_23 = k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k416c757b();
x_24 = __nm_cat(t_23, &*{x_22.clone()});
t_25 = t_16.f_1.f_0.clone();
t_26 = k_strata_types_CapabilityName_eq_6c4686b9_u(t_16.f_0, t_25);
t_27 = ((t_26) ^ (1u8));
if (t_27) != 0 {
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
t_28 = k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8bc09555();
t_29 = __nm_cat(x_24.clone(), &*{t_28});
t_30 = __nm_cat(t_29, &*{x_20});
r_31 = { let mut __t = t_15; let __v = t_30; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_31 = t_15;
}
x_32 = r_31;
t_33 = k_strata_kernel_capabilities_well_formed_6bff3368(x_22);
t_34 = ((t_33) ^ (1u8));
if (t_34) != 0 {
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
t_35 = k_strata_kernel_capabilities_declaration_p_9ea03c70_u_ka4780f61();
t_36 = __nm_cat(x_24.clone(), &*{t_35});
r_37 = { let mut __t = x_32; let __v = t_36; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_37 = x_32;
}
x_38 = r_37;
t_39 = t_16.f_1.f_1;
t_40 = k_std_str_trim_f3b21b62(t_39);
t_41 = k_strata_kernel_capabilities_declaration_p_9ea03c70_u_keabdc78e();
t_42 = __nm_seq(&*{t_40}, &*{t_41});
if (t_42) != 0 {
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
t_43 = k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k9c32a01b();
t_44 = __nm_cat(x_24, &*{t_43});
r_45 = { let mut __t = x_38; let __v = t_44; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_45 = x_38;
}
x_46 = r_45;
t_15 = x_46;
t_17 = (t_17).wrapping_add(1u64);
}
r_47 = t_15;
}
_ => {
__nm_trap();
}
}
}
return r_47;
}

fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k416c757b__nm_init() -> Arc<String> {
return Arc::new(String::from("capability "));
}

pub fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k416c757b() -> Arc<String> { __nm_konst(4979484514796660781u64, "k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k416c757b", k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k416c757b__nm_init) }

fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8589106a__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8589106a() -> Arc<String> { __nm_konst(9899667372288173298u64, "k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8589106a", k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8589106a__nm_init) }

fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8bc09555__nm_init() -> Arc<String> {
return Arc::new(String::from(": held under the key "));
}

pub fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8bc09555() -> Arc<String> { __nm_konst(16529882550899265835u64, "k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8bc09555", k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8bc09555__nm_init) }

fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k9c32a01b__nm_init() -> Arc<String> {
return Arc::new(String::from(": a capability needs a name"));
}

pub fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k9c32a01b() -> Arc<String> { __nm_konst(4777307737223490411u64, "k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k9c32a01b", k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k9c32a01b__nm_init) }

fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_ka4780f61__nm_init() -> Arc<String> {
return Arc::new(String::from(": an id is a namespace and a name of lower-case letters, digits and underscores, joined by two underscores"));
}

pub fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_ka4780f61() -> Arc<String> { __nm_konst(2742636756598627773u64, "k_strata_kernel_capabilities_declaration_p_9ea03c70_u_ka4780f61", k_strata_kernel_capabilities_declaration_p_9ea03c70_u_ka4780f61__nm_init) }

fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_keabdc78e__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_keabdc78e() -> Arc<String> { __nm_konst(11437217479390722715u64, "k_strata_kernel_capabilities_declaration_p_9ea03c70_u_keabdc78e", k_strata_kernel_capabilities_declaration_p_9ea03c70_u_keabdc78e__nm_init) }

fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_kf76968a9__nm_init() -> Arc<String> {
return Arc::new(String::from(" capabilities is more than the maximum of "));
}

pub fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_kf76968a9() -> Arc<String> { __nm_konst(5342161356853191067u64, "k_strata_kernel_capabilities_declaration_p_9ea03c70_u_kf76968a9", k_strata_kernel_capabilities_declaration_p_9ea03c70_u_kf76968a9__nm_init) }

pub fn k_strata_kernel_capabilities_well_formed_6bff3368(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_57: u8;
t_0 = k_strata_kernel_capabilities_well_formed_6bff3368_k598ff371();
x_1 = k_std_str_find_f01bda8b_u(a0.clone(), t_0);
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_1.clone(), t_2);
if (t_3) != 0 {
r_57 = 0u8;
} else {
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: u64;
let mut x_7: Arc<String>;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: u64;
let mut x_16: Arc<String>;
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: u8;
let mut r_32: u8;
let mut t_33: Arc<String>;
let mut t_34: u8;
let mut t_35: u8;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: u8;
let mut r_51: u8;
let mut t_52: Big;
let mut t_53: Big;
let mut t_54: u8;
let mut t_55: u8;
let mut t_56: u8;
t_4 = Big::S(0i64);
t_5 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(x_1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_5.clone(), t_4.clone()), x_1.clone())))))))) != 0 {
__nm_fail("strata.kernel.capabilities.well_formed", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_6 = (((__nm_btos(t_4.clone())) as u64)).wrapping_add(((__nm_btos(x_1.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_4.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_6)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.capabilities.well_formed", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_7 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_4)) as u64), ((__nm_btos(x_1.clone())) as u64));
t_8 = Big::S(2i64);
t_9 = __nm_badd(x_1.clone(), t_8);
t_10 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_11 = Big::S(2i64);
t_12 = __nm_badd(x_1, t_11);
t_13 = __nm_bsub(t_10, t_12);
t_14 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), t_9.clone())) | (__nm_blt(__nm_bsub(t_14.clone(), t_9.clone()), t_13.clone())))))))) != 0 {
__nm_fail("strata.kernel.capabilities.well_formed", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_15 = (((__nm_btos(t_9.clone())) as u64)).wrapping_add(((__nm_btos(t_13.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_9.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_15)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.capabilities.well_formed", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_16 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_9)) as u64), ((__nm_btos(t_13)) as u64));
t_17 = Big::S(0i64);
t_18 = __nm_bofu(((__nm_sblen(&*{x_7.clone()})) as u128));
t_19 = __nm_blt(t_17, t_18);
if (t_19) != 0 {
let mut t_20: Big;
let mut t_21: u32;
let mut t_22: u8;
let mut r_31: u8;
t_20 = Big::S(0i64);
t_21 = k_std_str_char_at_1cb2f1fd_u(x_7.clone(), t_20);
t_22 = k_std_char_is_ascii_lower_bf9a6c9e(t_21);
if (t_22) != 0 {
let mut t_30: Arc<dyn Fn(u32) -> u8>;
t_30 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_capabilities_well_formed_6bff3368_l_23(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_31 = k_std_str_all_chars_2cab6ee1_u(x_7.clone(), t_30);
} else {
r_31 = 0u8;
}
r_32 = r_31;
} else {
r_32 = 0u8;
}
t_33 = k_strata_kernel_capabilities_well_formed_6bff3368_k98a8275f();
t_34 = k_std_str_ends_with_8b272ed6_u(x_7, t_33);
t_35 = ((t_34) ^ (1u8));
t_36 = Big::S(0i64);
t_37 = __nm_bofu(((__nm_sblen(&*{x_16.clone()})) as u128));
t_38 = __nm_blt(t_36, t_37);
if (t_38) != 0 {
let mut t_39: Big;
let mut t_40: u32;
let mut t_41: u8;
let mut r_50: u8;
t_39 = Big::S(0i64);
t_40 = k_std_str_char_at_1cb2f1fd_u(x_16.clone(), t_39);
t_41 = k_std_char_is_ascii_lower_bf9a6c9e(t_40);
if (t_41) != 0 {
let mut t_49: Arc<dyn Fn(u32) -> u8>;
t_49 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_capabilities_well_formed_6bff3368_l_42(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_50 = k_std_str_all_chars_2cab6ee1_u(x_16, t_49);
} else {
r_50 = 0u8;
}
r_51 = r_50;
} else {
r_51 = 0u8;
}
t_52 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
t_53 = Big::S(128i64);
t_54 = __nm_ble(t_52, t_53);
t_55 = ((r_51) & (t_54));
t_56 = ((t_35) & (t_55));
r_57 = ((r_32) & (t_56));
}
return r_57;
}

fn k_strata_kernel_capabilities_well_formed_6bff3368_k598ff371__nm_init() -> Arc<String> {
return Arc::new(String::from("__"));
}

pub fn k_strata_kernel_capabilities_well_formed_6bff3368_k598ff371() -> Arc<String> { __nm_konst(3623061721661760311u64, "k_strata_kernel_capabilities_well_formed_6bff3368_k598ff371", k_strata_kernel_capabilities_well_formed_6bff3368_k598ff371__nm_init) }

fn k_strata_kernel_capabilities_well_formed_6bff3368_k98a8275f__nm_init() -> Arc<String> {
return Arc::new(String::from("_"));
}

pub fn k_strata_kernel_capabilities_well_formed_6bff3368_k98a8275f() -> Arc<String> { __nm_konst(13644147948163728810u64, "k_strata_kernel_capabilities_well_formed_6bff3368_k98a8275f", k_strata_kernel_capabilities_well_formed_6bff3368_k98a8275f__nm_init) }

pub fn k_strata_kernel_capabilities_well_formed_6bff3368_l_23(mut a0: u32) -> u8 {
let mut t_24: u8;
let mut r_29: u8;
t_24 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_24) != 0 {
r_29 = 1u8;
} else {
let mut t_25: u8;
let mut r_28: u8;
t_25 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_25) != 0 {
r_28 = 1u8;
} else {
let mut t_26: Big;
let mut t_27: Big;
t_26 = k_std_char_code_b1b749bb(a0);
t_27 = Big::S(95i64);
r_28 = __nm_beq(t_26, t_27);
}
r_29 = r_28;
}
return r_29;
}

pub fn k_strata_kernel_capabilities_well_formed_6bff3368_l_42(mut a0: u32) -> u8 {
let mut t_43: u8;
let mut r_48: u8;
t_43 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_43) != 0 {
r_48 = 1u8;
} else {
let mut t_44: u8;
let mut r_47: u8;
t_44 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_44) != 0 {
r_47 = 1u8;
} else {
let mut t_45: Big;
let mut t_46: Big;
t_45 = k_std_char_code_b1b749bb(a0);
t_46 = Big::S(95i64);
r_47 = __nm_beq(t_45, t_46);
}
r_48 = r_47;
}
return r_48;
}

pub fn k_strata_kernel_computed_problems_7588fade_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstd_Set_a4e5261e, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_map_values_e3472a93(a1.f_2.clone());
t_1 = a3;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.computed.problems");
let mut t_2: Tstrata_types_FieldDef;
let mut r_261: Arc<Vec<Arc<String>>>;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
{ let __nm_s = t_2.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_261 = t_1;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_6: Tstrata_types_Expr;
v_6 = __f0.clone();
r_261 = k_strata_kernel_computed_problems_7588fade_u_o0(t_2, a1.clone(), t_1, a2.clone(), a0.clone(), v_6);
}
_ => {
__nm_trap();
}
}
}
t_1 = r_261;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_computed_problems_7588fade_u_o0(mut t_2: Tstrata_types_FieldDef, mut a1: Tstrata_types_ObjectTypeDef, mut t_1: Arc<Vec<Arc<String>>>, mut a2: Tstd_Set_a4e5261e, mut a0: Tstrata_types_TenantSchema, mut v_6: Tstrata_types_Expr) -> Arc<Vec<Arc<String>>> {
let mut r_8: u8;
let mut r_16: Arc<Vec<Arc<String>>>;
let mut x_17: Arc<Vec<Arc<String>>>;
let mut r_25: Arc<Vec<Arc<String>>>;
let mut x_26: Arc<Vec<Arc<String>>>;
let mut r_34: Arc<Vec<Arc<String>>>;
let mut x_35: Arc<Vec<Arc<String>>>;
let mut t_36: Tstd_Set_284063f7;
let mut t_37: Tstrata_kernel_expr_TypeEnv;
let mut t_38: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv;
let mut t_39: Tstrata_types_Result_5281cd8e;
let mut r_63: Arc<Vec<Arc<String>>>;
let mut x_64: Arc<Vec<Arc<String>>>;
let mut t_65: Arc<Vec<Tstrata_types_Expr>>;
let mut t_66: Arc<Vec<Arc<String>>>;
let mut t_68: u64;
let mut t_69: u64;
let mut x_260: Arc<Vec<Arc<String>>>;
let mut r_261: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_2.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_8 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
r_8 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_8) != 0 {
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
t_9 = a1.f_0.f_0.clone();
t_10 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = t_2.f_0.f_0.clone();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_computed_problems_7588fade_u_kc79eb027();
t_15 = __nm_cat(t_13, &*{t_14});
r_16 = { let mut __t = t_1; let __v = t_15; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_16 = t_1;
}
x_17 = r_16;
if (t_2.f_4.clone()) != 0 {
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
t_18 = a1.f_0.f_0.clone();
t_19 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = t_2.f_0.f_0.clone();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = k_strata_kernel_computed_problems_7588fade_u_k2d902aa2();
t_24 = __nm_cat(t_22, &*{t_23});
r_25 = { let mut __t = x_17; let __v = t_24; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_25 = x_17;
}
x_26 = r_25;
if (t_2.f_3.clone()) != 0 {
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
t_27 = a1.f_0.f_0.clone();
t_28 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = t_2.f_0.f_0.clone();
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = k_strata_kernel_computed_problems_7588fade_u_k27d78a9e();
t_33 = __nm_cat(t_31, &*{t_32});
r_34 = { let mut __t = x_26; let __v = t_33; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_34 = x_26;
}
x_35 = r_34;
t_36 = k_std_set_empty_f00da84b();
t_37 = Tstrata_kernel_expr_TypeEnv { f_0: a1.f_2.clone(), f_1: t_36, f_2: a2, f_3: a0.f_1.clone() };
t_38 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(t_37);
t_39 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_6.clone(), t_38);
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_40: Tstrata_types_Shape;
v_40 = __f0;
r_63 = k_strata_kernel_computed_problems_7588fade_u_o1(v_40, t_2.clone(), x_35, a1.clone());
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
v_54 = __f0;
t_55 = a1.f_0.f_0.clone();
t_56 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_57 = __nm_cat(t_55, &*{t_56});
t_58 = t_2.f_0.f_0.clone();
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = k_strata_kernel_computed_problems_7588fade_u_k88b5bdef();
t_61 = __nm_cat(t_59, &*{t_60});
t_62 = __nm_cat(t_61, &*{v_54});
r_63 = { let mut __t = x_35; let __v = t_62; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_64 = r_63;
t_65 = k_strata_kernel_computed_nodes_bcc8bc0d(v_6);
t_66 = x_64;
t_68 = 0u64;
t_69 = (t_65.len() as u64);
'l_L_70: loop {
__nm_tick("strata.kernel.computed.problems");
let mut t_67: Tstrata_types_Expr;
let mut r_259: Arc<Vec<Arc<String>>>;
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = t_65[__nm_ix(t_68)].clone();
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_72: Tstrata_types_Scope;
let mut v_73: Arc<String>;
v_72 = __f0;
v_73 = __f1;
r_259 = k_strata_kernel_computed_problems_7588fade_u_o2(v_72, a1.clone(), t_2.clone(), t_66, v_73);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_122: Tstrata_types_Scope;
let mut v_123: Arc<String>;
let mut v_124: Arc<String>;
v_122 = __f0;
v_123 = __f1;
v_124 = __f2;
r_259 = k_strata_kernel_computed_problems_7588fade_u_o3(v_122, a1.clone(), t_2.clone(), t_66, v_124, v_123, a0.clone());
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_198: Arc<String>;
let mut t_199: Arc<String>;
let mut t_200: Arc<String>;
let mut t_201: Arc<String>;
let mut t_202: Arc<String>;
let mut t_203: Arc<String>;
let mut t_204: Arc<String>;
let mut t_205: Arc<String>;
let mut t_206: Arc<String>;
let mut t_207: Arc<String>;
let mut t_208: Arc<String>;
v_198 = __f0;
t_199 = a1.f_0.f_0.clone();
t_200 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_201 = __nm_cat(t_199, &*{t_200});
t_202 = t_2.f_0.f_0.clone();
t_203 = __nm_cat(t_201, &*{t_202});
t_204 = k_strata_kernel_computed_problems_7588fade_u_k8d005db2();
t_205 = __nm_cat(t_203, &*{t_204});
t_206 = __nm_cat(t_205, &*{v_198});
t_207 = k_strata_kernel_computed_problems_7588fade_u_k12d28a78();
t_208 = __nm_cat(t_206, &*{t_207});
r_259 = { let mut __t = t_66; let __v = t_208; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C5 => {
let mut t_209: Arc<String>;
let mut t_210: Arc<String>;
let mut t_211: Arc<String>;
let mut t_212: Arc<String>;
let mut t_213: Arc<String>;
let mut t_214: Arc<String>;
let mut t_215: Arc<String>;
t_209 = a1.f_0.f_0.clone();
t_210 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_211 = __nm_cat(t_209, &*{t_210});
t_212 = t_2.f_0.f_0.clone();
t_213 = __nm_cat(t_211, &*{t_212});
t_214 = k_strata_kernel_computed_problems_7588fade_u_k22fd1013();
t_215 = __nm_cat(t_213, &*{t_214});
r_259 = { let mut __t = t_66; let __v = t_215; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
let mut t_217: Arc<String>;
let mut t_218: Arc<String>;
let mut t_219: Arc<String>;
let mut t_220: Arc<String>;
let mut t_221: Arc<String>;
let mut t_222: Arc<String>;
let mut t_223: Arc<String>;
t_217 = a1.f_0.f_0.clone();
t_218 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_219 = __nm_cat(t_217, &*{t_218});
t_220 = t_2.f_0.f_0.clone();
t_221 = __nm_cat(t_219, &*{t_220});
t_222 = k_strata_kernel_computed_problems_7588fade_u_k22fd1013();
t_223 = __nm_cat(t_221, &*{t_222});
r_259 = { let mut __t = t_66; let __v = t_223; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
}
_ => {
r_259 = t_66;
}
}
}
t_66 = r_259;
t_68 = (t_68).wrapping_add(1u64);
}
x_260 = t_66;
r_261 = x_260;
return r_261;
}

pub fn k_strata_kernel_computed_problems_7588fade_u_o3(mut v_122: Tstrata_types_Scope, mut a1: Tstrata_types_ObjectTypeDef, mut t_2: Tstrata_types_FieldDef, mut t_66: Arc<Vec<Arc<String>>>, mut v_124: Arc<String>, mut v_123: Arc<String>, mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>> {
let mut r_125: u8;
let mut r_133: Arc<Vec<Arc<String>>>;
let mut x_134: Arc<Vec<Arc<String>>>;
let mut t_135: Big;
let mut t_136: Big;
let mut t_137: u8;
let mut t_138: Big;
let mut t_139: Big;
let mut t_140: Big;
let mut t_141: u64;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: u8;
let mut t_145: u8;
let mut r_159: Arc<Vec<Arc<String>>>;
let mut x_160: Arc<Vec<Arc<String>>>;
let mut t_161: Tstrata_types_Result_b389dc1d;
let mut r_165: Tstd_Option_0e9265c3;
let mut r_171: Tstd_Option_c840c1c2;
let mut r_182: u8;
let mut r_196: Arc<Vec<Arc<String>>>;
let mut x_197: Arc<Vec<Arc<String>>>;
let mut r_259: Arc<Vec<Arc<String>>>;
{ let __nm_s = v_122;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_125 = 0u8;
}
_ => {
r_125 = 1u8;
}
}
}
if (r_125) != 0 {
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut t_132: Arc<String>;
t_126 = a1.f_0.f_0.clone();
t_127 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_128 = __nm_cat(t_126, &*{t_127});
t_129 = t_2.f_0.f_0.clone();
t_130 = __nm_cat(t_128, &*{t_129});
t_131 = k_strata_kernel_computed_problems_7588fade_u_k8544c806();
t_132 = __nm_cat(t_130, &*{t_131});
r_133 = { let mut __t = t_66; let __v = t_132; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_133 = t_66;
}
x_134 = r_133;
t_135 = Big::S(0i64);
t_136 = __nm_bofu(((__nm_sblen(&*{v_124.clone()})) as u128));
t_137 = __nm_blt(t_135, t_136);
t_138 = Big::S(0i64);
t_139 = Big::S(1i64);
t_140 = __nm_bofu(((__nm_sblen(&*{v_124.clone()})) as u128));
if (((__nm_blt(t_138.clone(), Big::S(0i64))) | (((__nm_blt(t_139.clone(), Big::S(0i64))) | (((__nm_blt(t_140.clone(), t_138.clone())) | (__nm_blt(__nm_bsub(t_140.clone(), t_138.clone()), t_139.clone())))))))) != 0 {
__nm_fail("strata.kernel.computed.problems", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_141 = (((__nm_btos(t_138.clone())) as u64)).wrapping_add(((__nm_btos(t_139.clone())) as u64));
if ((((((__nm_sbound(&*{v_124.clone()}, ((__nm_btos(t_138.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{v_124.clone()}, t_141)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.computed.problems", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_142 = __nm_sslice(&*{v_124.clone()}, ((__nm_btos(t_138)) as u64), ((__nm_btos(t_139)) as u64));
t_143 = k_strata_kernel_computed_problems_7588fade_u_ka84b25a5();
t_144 = __nm_seq(&*{t_142}, &*{t_143});
t_145 = ((t_137) & (t_144));
if (t_145) != 0 {
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Arc<String>;
let mut t_154: Arc<String>;
let mut t_155: Arc<String>;
let mut t_156: Arc<String>;
let mut t_157: Arc<String>;
let mut t_158: Arc<String>;
t_146 = a1.f_0.f_0.clone();
t_147 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_148 = __nm_cat(t_146, &*{t_147});
t_149 = t_2.f_0.f_0.clone();
t_150 = __nm_cat(t_148, &*{t_149});
t_151 = k_strata_kernel_computed_problems_7588fade_u_kf39f9b4f();
t_152 = __nm_cat(t_150, &*{t_151});
t_153 = __nm_cat(t_152, &*{v_123.clone()});
t_154 = k_strata_kernel_computed_problems_7588fade_u_k38b5f797();
t_155 = __nm_cat(t_153, &*{t_154});
t_156 = __nm_cat(t_155, &*{v_124.clone()});
t_157 = k_strata_kernel_computed_problems_7588fade_u_k02deda05();
t_158 = __nm_cat(t_156, &*{t_157});
r_159 = { let mut __t = x_134; let __v = t_158; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_159 = x_134;
}
x_160 = r_159;
t_161 = k_strata_kernel_model_FieldId_new_e8fb91f0(v_123.clone());
{ let __nm_s = t_161;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_162: Tstrata_types_FieldId;
let mut t_163: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
v_162 = __f0;
t_163 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_165 = k_std_map_get_57f6cd71_u(t_163, a1.f_2, v_162);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
r_165 = k_strata_kernel_computed_problems_7588fade_u_k0e98e470();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_165;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_171 = k_strata_kernel_computed_problems_7588fade_u_kbf20fb80();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_166: Tstrata_types_FieldDef;
let mut t_167: Tstd_Option_7c596d00;
let mut r_170: Tstd_Option_c840c1c2;
v_166 = __f0;
t_167 = k_strata_kernel_types_FieldType_ref_target_01044950(v_166.f_2);
{ let __nm_s = t_167;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_170 = k_strata_kernel_computed_problems_7588fade_u_kbf20fb80();
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_168: Tstd_Tuple3_80823475;
let mut t_169: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
v_168 = __f0;
t_169 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_170 = k_std_map_get_72d7be2b_u(t_169, a0.f_1, v_168.f_0);
}
_ => {
__nm_trap();
}
}
}
r_171 = r_170;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_171;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_182 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_172: Tstrata_types_ObjectTypeDef;
let mut t_173: Tstrata_types_Result_b389dc1d;
let mut r_177: Tstd_Option_0e9265c3;
let mut r_181: u8;
v_172 = __f0;
t_173 = k_strata_kernel_model_FieldId_new_e8fb91f0(v_124.clone());
{ let __nm_s = t_173;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_174: Tstrata_types_FieldId;
let mut t_175: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
v_174 = __f0;
t_175 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_177 = k_std_map_get_57f6cd71_u(t_175, v_172.f_2, v_174);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
r_177 = k_strata_kernel_computed_problems_7588fade_u_k0e98e470();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_177;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_181 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_178: Tstrata_types_FieldDef;
let mut r_180: u8;
v_178 = __f0;
{ let __nm_s = v_178.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_180 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
r_180 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_181 = r_180;
}
_ => {
__nm_trap();
}
}
}
r_182 = r_181;
}
_ => {
__nm_trap();
}
}
}
if (r_182) != 0 {
let mut t_183: Arc<String>;
let mut t_184: Arc<String>;
let mut t_185: Arc<String>;
let mut t_186: Arc<String>;
let mut t_187: Arc<String>;
let mut t_188: Arc<String>;
let mut t_189: Arc<String>;
let mut t_190: Arc<String>;
let mut t_191: Arc<String>;
let mut t_192: Arc<String>;
let mut t_193: Arc<String>;
let mut t_194: Arc<String>;
let mut t_195: Arc<String>;
t_183 = a1.f_0.f_0;
t_184 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_185 = __nm_cat(t_183, &*{t_184});
t_186 = t_2.f_0.f_0;
t_187 = __nm_cat(t_185, &*{t_186});
t_188 = k_strata_kernel_computed_problems_7588fade_u_kf39f9b4f();
t_189 = __nm_cat(t_187, &*{t_188});
t_190 = __nm_cat(t_189, &*{v_123});
t_191 = k_strata_kernel_computed_problems_7588fade_u_k2588add7();
t_192 = __nm_cat(t_190, &*{t_191});
t_193 = __nm_cat(t_192, &*{v_124});
t_194 = k_strata_kernel_computed_problems_7588fade_u_kf9dc0be3();
t_195 = __nm_cat(t_193, &*{t_194});
r_196 = { let mut __t = x_160; let __v = t_195; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_196 = x_160;
}
x_197 = r_196;
r_259 = x_197;
return r_259;
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Principal, mut a4: Tstd_Set_a4e5261e, mut a5: Tstrata_types_Timestamp) -> Tstrata_types_Result_9baf6166 {
let mut t_0: Tstd_Option_f8e46209;
let mut t_1: Tstd_Option_f8e46209;
let mut t_2: Tstd_Option_f8e46209;
let mut t_3: Tstd_Map_7ba94ddd;
let mut t_4: Tstd_Option_af2ab5ca;
let mut x_5: Tstrata_kernel_expr_Env;
let mut t_6: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_7: Tstrata_types_Result_9baf6166;
let mut t_8: Tstrata_types_Result_9baf6166;
let mut t_10: u64;
let mut t_11: u64;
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
let mut t_9: Tstrata_types_FieldDef;
let mut r_54: Tstrata_types_Result_9baf6166;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_6[__nm_ix(t_10)].clone();
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
let mut v_13: Tstd_Map_53439446;
let mut r_52: Tstrata_types_Result_9baf6166;
v_13 = __f0;
{ let __nm_s = t_9.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_52 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(v_13)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_14: Tstrata_types_Expr;
let mut t_15: Tstrata_types_Result_862bda5f;
let mut r_51: Tstrata_types_Result_9baf6166;
v_14 = __f0;
t_15 = k_strata_kernel_expr_eval_1a19cd7b_u(v_14.clone(), x_5.clone());
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_16: Tstrata_types_Value;
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_18: Tstd_Map_53439446;
v_16 = __f0;
t_17 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_18 = k_std_map_insert_a112722b_u(t_17, v_13, t_9.f_0, v_16);
r_51 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(t_18)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_19: Tstrata_types_EvalError;
let mut t_20: Tstd_Option_6699705b;
let mut r_50: Tstrata_types_DomainError;
v_19 = __f0;
t_20 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_14.clone(), x_5.clone());
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
let mut t_21: Tstrata_types_ErrorKind;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Tstrata_types_DomainError;
let mut t_34: Arc<Vec<Tstrata_types_Check>>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Tstrata_types_Check;
let mut t_48: Arc<Vec<Tstrata_types_Check>>;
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
let mut v_49: Tstrata_types_DomainError;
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
let mut v_53: Tstrata_types_DomainError;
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
let mut t_0: Tstd_Map_53439446;
t_0 = k_std_map_empty_4af37d18();
return Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(t_0)) };
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u_k991953fb() -> Tstrata_types_Result_9baf6166 { __nm_konst(15577971403155862268u64, "k_strata_kernel_computed_values_d7eb0ede_u_k991953fb", k_strata_kernel_computed_values_d7eb0ede_u_k991953fb__nm_init) }

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_1: Arc<Vec<Tstd_Tuple2_cd9fd621>>;
let mut t_2: Arc<Vec<Tstrata_types_WorkflowDef>>;
let mut r_4: Arc<Vec<Tstrata_types_TenantOperationDef>>;
let mut t_5: Arc<Vec<Arc<String>>>;
let mut t_7: u64;
let mut t_8: u64;
let mut t_114: Arc<Vec<Arc<String>>>;
let mut t_116: u64;
let mut t_117: u64;
let mut t_156: Arc<Vec<Arc<String>>>;
let mut t_158: u64;
let mut t_159: u64;
{ let __nm_s = a0.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_1 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k0e9d4f40();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
let mut v_0: Tstd_Map_2d8a65c3;
v_0 = __f0.clone();
r_1 = k_std_map_entries_1ebcd521(v_0);
}
_ => {
__nm_trap();
}
}
}
t_2 = k_std_map_values_c92b1204(a0.f_7.clone());
{ let __nm_s = a0.f_12.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_4 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k78e4283a();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_3: Tstd_Map_4319e4a8;
v_3 = __f0.clone();
r_4 = k_std_map_values_bea09c15(v_3);
}
_ => {
__nm_trap();
}
}
}
t_5 = a1;
t_7 = 0u64;
t_8 = (r_4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.computed.writer_problems");
let mut t_6: Tstrata_types_TenantOperationDef;
let mut t_10: Arc<Vec<Arc<String>>>;
let mut t_12: u64;
let mut t_13: u64;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = r_4[__nm_ix(t_7)].clone();
t_10 = t_5;
t_12 = 0u64;
t_13 = (t_6.f_6.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.computed.writer_problems");
let mut t_11: Tstrata_types_TenantOperationStep;
let mut x_15: Tstrata_types_TenantOperationStep;
let mut r_113: Arc<Vec<Arc<String>>>;
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_6.f_6[__nm_ix(t_12)].clone();
x_15 = t_11;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
let mut v_17: Tstrata_types_ObjectTypeId;
let mut v_18: Tstd_Map_43abfc77;
v_17 = __f1;
v_18 = __f2;
r_113 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_o0(v_18, t_10, a0.clone(), v_17, t_6.clone());
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
let mut v_48: Tstrata_types_ObjectTypeId;
let mut v_50: Tstd_Map_43abfc77;
v_48 = __f1;
v_50 = __f3;
r_113 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_o1(v_50, t_10, a0.clone(), v_48, t_6.clone());
}
_ => {
r_113 = t_10;
}
}
}
t_10 = r_113;
t_12 = (t_12).wrapping_add(1u64);
}
t_5 = t_10;
t_7 = (t_7).wrapping_add(1u64);
}
t_114 = t_5;
t_116 = 0u64;
t_117 = (t_2.len() as u64);
'l_L_118: loop {
__nm_tick("strata.kernel.computed.writer_problems");
let mut t_115: Tstrata_types_WorkflowDef;
let mut t_119: Arc<Vec<Arc<String>>>;
let mut t_121: u64;
let mut t_122: u64;
if ((((t_116) >= (t_117)) as u8)) != 0 {
break 'l_L_118;
} else {
}
t_115 = t_2[__nm_ix(t_116)].clone();
t_119 = t_114;
t_121 = 0u64;
t_122 = (t_115.f_4.len() as u64);
'l_L_123: loop {
__nm_tick("strata.kernel.computed.writer_problems");
let mut t_120: Tstrata_types_WorkflowTransition;
let mut t_124: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_125: Arc<Vec<Arc<String>>>;
let mut t_127: u64;
let mut t_128: u64;
if ((((t_121) >= (t_122)) as u8)) != 0 {
break 'l_L_123;
} else {
}
t_120 = t_115.f_4[__nm_ix(t_121)].clone();
t_124 = k_std_map_keys_3954ef05(t_120.f_4.clone());
t_125 = t_119;
t_127 = 0u64;
t_128 = (t_124.len() as u64);
'l_L_129: loop {
__nm_tick("strata.kernel.computed.writer_problems");
let mut t_126: Tstrata_types_FieldId;
let mut t_130: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_131: Tstd_Option_c840c1c2;
let mut r_139: u8;
let mut r_155: Arc<Vec<Arc<String>>>;
if ((((t_127) >= (t_128)) as u8)) != 0 {
break 'l_L_129;
} else {
}
t_126 = t_124[__nm_ix(t_127)].clone();
t_130 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_131 = k_std_map_get_72d7be2b_u(t_130, a0.f_1.clone(), t_115.f_1.clone());
{ let __nm_s = t_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_139 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_132: Tstrata_types_ObjectTypeDef;
let mut t_133: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_134: Tstd_Option_0e9265c3;
let mut r_138: u8;
v_132 = __f0;
t_133 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_134 = k_std_map_get_57f6cd71_u(t_133, v_132.f_2, t_126.clone());
{ let __nm_s = t_134;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_138 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_135: Tstrata_types_FieldDef;
let mut r_137: u8;
v_135 = __f0;
{ let __nm_s = v_135.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_137 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
r_137 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_138 = r_137;
}
_ => {
__nm_trap();
}
}
}
r_139 = r_138;
}
_ => {
__nm_trap();
}
}
}
if (r_139) != 0 {
r_155 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_o2(t_115.clone(), t_120.clone(), t_126, t_125);
} else {
r_155 = t_125;
}
t_125 = r_155;
t_127 = (t_127).wrapping_add(1u64);
}
t_119 = t_125;
t_121 = (t_121).wrapping_add(1u64);
}
t_114 = t_119;
t_116 = (t_116).wrapping_add(1u64);
}
t_156 = t_114;
t_158 = 0u64;
t_159 = (r_1.len() as u64);
'l_L_160: loop {
__nm_tick("strata.kernel.computed.writer_problems");
let mut t_157: Tstd_Tuple2_cd9fd621;
let mut t_161: Tstd_Map_24ea284f;
let mut t_162: Arc<Vec<Tstrata_types_AutomationStepDef>>;
let mut t_163: Arc<Vec<Arc<String>>>;
let mut t_165: u64;
let mut t_166: u64;
if ((((t_158) >= (t_159)) as u8)) != 0 {
break 'l_L_160;
} else {
}
t_157 = r_1[__nm_ix(t_158)].clone();
t_161 = t_157.f_1.f_5.clone();
t_162 = k_std_map_values_f9310c84(t_161);
t_163 = t_156;
t_165 = 0u64;
t_166 = (t_162.len() as u64);
'l_L_167: loop {
__nm_tick("strata.kernel.computed.writer_problems");
let mut t_164: Tstrata_types_AutomationStepDef;
let mut r_269: Arc<Vec<Arc<String>>>;
if ((((t_165) >= (t_166)) as u8)) != 0 {
break 'l_L_167;
} else {
}
t_164 = t_162[__nm_ix(t_165)].clone();
{ let __nm_s = t_164.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
let mut v_168: Tstrata_types_ObjectTypeId;
let mut v_169: Tstd_Map_43abfc77;
v_168 = __f0;
v_169 = __f1;
r_269 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_o3(v_169, t_163, a0.clone(), v_168, t_157.clone());
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
let mut v_198: Tstrata_types_ObjectTypeId;
let mut v_200: Tstd_Map_43abfc77;
v_198 = __f0;
v_200 = __f2;
r_269 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_o4(v_200, t_163, a0.clone(), v_198, t_157.clone());
}
_ => {
r_269 = t_163;
}
}
}
t_163 = r_269;
t_165 = (t_165).wrapping_add(1u64);
}
t_156 = t_163;
t_158 = (t_158).wrapping_add(1u64);
}
return t_156;
}

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k04f0a618__nm_init() -> Arc<String> {
return Arc::new(String::from(": sets computed field "));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k04f0a618() -> Arc<String> { __nm_konst(9646809567214456211u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k04f0a618", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k04f0a618__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k0e9d4f40__nm_init() -> Arc<Vec<Tstd_Tuple2_cd9fd621>> {
return Arc::new(Vec::<Tstd_Tuple2_cd9fd621>::new());
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k0e9d4f40() -> Arc<Vec<Tstd_Tuple2_cd9fd621>> { __nm_konst(17477877268422901127u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k0e9d4f40", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k0e9d4f40__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k598e2480__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow "));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k598e2480() -> Arc<String> { __nm_konst(11897408936768284698u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k598e2480", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k598e2480__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k78e4283a__nm_init() -> Arc<Vec<Tstrata_types_TenantOperationDef>> {
return Arc::new(Vec::<Tstrata_types_TenantOperationDef>::new());
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k78e4283a() -> Arc<Vec<Tstrata_types_TenantOperationDef>> { __nm_konst(10146397051091192728u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k78e4283a", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k78e4283a__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06() -> Arc<String> { __nm_konst(9702027962762751495u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9__nm_init() -> Arc<String> {
return Arc::new(String::from(": writes computed field "));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9() -> Arc<String> { __nm_konst(13695288976794001761u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849__nm_init() -> Arc<String> {
return Arc::new(String::from(" (D-8307)"));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849() -> Arc<String> { __nm_konst(340498043660229986u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k9d73c4d3__nm_init() -> Arc<String> {
return Arc::new(String::from("operation "));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k9d73c4d3() -> Arc<String> { __nm_konst(1507472167841416294u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k9d73c4d3", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k9d73c4d3__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_kfe87175b__nm_init() -> Arc<String> {
return Arc::new(String::from("automation "));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_kfe87175b() -> Arc<String> { __nm_konst(10374558036266438186u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_kfe87175b", k_strata_kernel_computed_writer_problems_d8ad91fd_u_kfe87175b__nm_init) }

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_o0(mut v_18: Tstd_Map_43abfc77, mut t_10: Arc<Vec<Arc<String>>>, mut a0: Tstrata_types_TenantSchema, mut v_17: Tstrata_types_ObjectTypeId, mut t_6: Tstrata_types_TenantOperationDef) -> Arc<Vec<Arc<String>>> {
let mut t_19: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_20: Arc<Vec<Arc<String>>>;
let mut t_22: u64;
let mut t_23: u64;
let mut r_113: Arc<Vec<Arc<String>>>;
t_19 = k_std_map_keys_3954ef05(v_18);
t_20 = t_10;
t_22 = 0u64;
t_23 = (t_19.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.computed.writer_problems");
let mut t_21: Tstrata_types_FieldId;
let mut t_25: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_26: Tstd_Option_c840c1c2;
let mut r_34: u8;
let mut r_46: Arc<Vec<Arc<String>>>;
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = t_19[__nm_ix(t_22)].clone();
t_25 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_26 = k_std_map_get_72d7be2b_u(t_25, a0.f_1.clone(), v_17.clone());
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_34 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_27: Tstrata_types_ObjectTypeDef;
let mut t_28: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_29: Tstd_Option_0e9265c3;
let mut r_33: u8;
v_27 = __f0;
t_28 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_29 = k_std_map_get_57f6cd71_u(t_28, v_27.f_2, t_21.clone());
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_33 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_30: Tstrata_types_FieldDef;
let mut r_32: u8;
v_30 = __f0;
{ let __nm_s = v_30.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_32 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
r_32 = 1u8;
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
r_34 = r_33;
}
_ => {
__nm_trap();
}
}
}
if (r_34) != 0 {
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
t_35 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k9d73c4d3();
t_36 = t_6.f_0.f_0.clone();
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9();
t_39 = __nm_cat(t_37, &*{t_38});
t_40 = __nm_cat(t_39, &*{v_17.f_0.clone()});
t_41 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = __nm_cat(t_42, &*{t_21.f_0});
t_44 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849();
t_45 = __nm_cat(t_43, &*{t_44});
r_46 = { let mut __t = t_20; let __v = t_45; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
} else {
r_46 = t_20;
}
t_20 = r_46;
t_22 = (t_22).wrapping_add(1u64);
}
r_113 = t_20;
return r_113;
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_o1(mut v_50: Tstd_Map_43abfc77, mut t_10: Arc<Vec<Arc<String>>>, mut a0: Tstrata_types_TenantSchema, mut v_48: Tstrata_types_ObjectTypeId, mut t_6: Tstrata_types_TenantOperationDef) -> Arc<Vec<Arc<String>>> {
let mut t_51: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_52: Arc<Vec<Arc<String>>>;
let mut t_54: u64;
let mut t_55: u64;
let mut r_113: Arc<Vec<Arc<String>>>;
t_51 = k_std_map_keys_3954ef05(v_50);
t_52 = t_10;
t_54 = 0u64;
t_55 = (t_51.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.computed.writer_problems");
let mut t_53: Tstrata_types_FieldId;
let mut t_57: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_58: Tstd_Option_c840c1c2;
let mut r_66: u8;
let mut r_78: Arc<Vec<Arc<String>>>;
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = t_51[__nm_ix(t_54)].clone();
t_57 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_58 = k_std_map_get_72d7be2b_u(t_57, a0.f_1.clone(), v_48.clone());
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_66 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_59: Tstrata_types_ObjectTypeDef;
let mut t_60: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_61: Tstd_Option_0e9265c3;
let mut r_65: u8;
v_59 = __f0;
t_60 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_61 = k_std_map_get_57f6cd71_u(t_60, v_59.f_2, t_53.clone());
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_65 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_62: Tstrata_types_FieldDef;
let mut r_64: u8;
v_62 = __f0;
{ let __nm_s = v_62.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_64 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
r_64 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_65 = r_64;
}
_ => {
__nm_trap();
}
}
}
r_66 = r_65;
}
_ => {
__nm_trap();
}
}
}
if (r_66) != 0 {
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
t_67 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k9d73c4d3();
t_68 = t_6.f_0.f_0.clone();
t_69 = __nm_cat(t_67, &*{t_68});
t_70 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9();
t_71 = __nm_cat(t_69, &*{t_70});
t_72 = __nm_cat(t_71, &*{v_48.f_0.clone()});
t_73 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06();
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = __nm_cat(t_74, &*{t_53.f_0});
t_76 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849();
t_77 = __nm_cat(t_75, &*{t_76});
r_78 = { let mut __t = t_52; let __v = t_77; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
} else {
r_78 = t_52;
}
t_52 = r_78;
t_54 = (t_54).wrapping_add(1u64);
}
r_113 = t_52;
return r_113;
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_o2(mut t_115: Tstrata_types_WorkflowDef, mut t_120: Tstrata_types_WorkflowTransition, mut t_126: Tstrata_types_FieldId, mut t_125: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Arc<String>;
let mut t_154: Arc<String>;
let mut r_155: Arc<Vec<Arc<String>>>;
t_140 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k598e2480();
t_141 = t_115.f_0.f_0;
t_142 = __nm_cat(t_140, &*{t_141});
t_143 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06();
t_144 = __nm_cat(t_142, &*{t_143});
t_145 = __nm_cat(t_144, &*{t_120.f_0});
t_146 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k04f0a618();
t_147 = __nm_cat(t_145, &*{t_146});
t_148 = t_115.f_1.f_0;
t_149 = __nm_cat(t_147, &*{t_148});
t_150 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06();
t_151 = __nm_cat(t_149, &*{t_150});
t_152 = __nm_cat(t_151, &*{t_126.f_0});
t_153 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849();
t_154 = __nm_cat(t_152, &*{t_153});
r_155 = { let mut __t = t_125; let __v = t_154; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
return r_155;
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_o3(mut v_169: Tstd_Map_43abfc77, mut t_163: Arc<Vec<Arc<String>>>, mut a0: Tstrata_types_TenantSchema, mut v_168: Tstrata_types_ObjectTypeId, mut t_157: Tstd_Tuple2_cd9fd621) -> Arc<Vec<Arc<String>>> {
let mut t_170: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_171: Arc<Vec<Arc<String>>>;
let mut t_173: u64;
let mut t_174: u64;
let mut r_269: Arc<Vec<Arc<String>>>;
t_170 = k_std_map_keys_3954ef05(v_169);
t_171 = t_163;
t_173 = 0u64;
t_174 = (t_170.len() as u64);
'l_L_175: loop {
__nm_tick("strata.kernel.computed.writer_problems");
let mut t_172: Tstrata_types_FieldId;
let mut t_176: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_177: Tstd_Option_c840c1c2;
let mut r_185: u8;
let mut r_197: Arc<Vec<Arc<String>>>;
if ((((t_173) >= (t_174)) as u8)) != 0 {
break 'l_L_175;
} else {
}
t_172 = t_170[__nm_ix(t_173)].clone();
t_176 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_177 = k_std_map_get_72d7be2b_u(t_176, a0.f_1.clone(), v_168.clone());
{ let __nm_s = t_177;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_185 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_178: Tstrata_types_ObjectTypeDef;
let mut t_179: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_180: Tstd_Option_0e9265c3;
let mut r_184: u8;
v_178 = __f0;
t_179 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_180 = k_std_map_get_57f6cd71_u(t_179, v_178.f_2, t_172.clone());
{ let __nm_s = t_180;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_184 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_181: Tstrata_types_FieldDef;
let mut r_183: u8;
v_181 = __f0;
{ let __nm_s = v_181.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_183 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
r_183 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_184 = r_183;
}
_ => {
__nm_trap();
}
}
}
r_185 = r_184;
}
_ => {
__nm_trap();
}
}
}
if (r_185) != 0 {
let mut t_186: Arc<String>;
let mut t_187: Arc<String>;
let mut t_188: Arc<String>;
let mut t_189: Arc<String>;
let mut t_190: Arc<String>;
let mut t_191: Arc<String>;
let mut t_192: Arc<String>;
let mut t_193: Arc<String>;
let mut t_194: Arc<String>;
let mut t_195: Arc<String>;
let mut t_196: Arc<String>;
t_186 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_kfe87175b();
t_187 = t_157.f_0.f_0.clone();
t_188 = __nm_cat(t_186, &*{t_187});
t_189 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9();
t_190 = __nm_cat(t_188, &*{t_189});
t_191 = __nm_cat(t_190, &*{v_168.f_0.clone()});
t_192 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06();
t_193 = __nm_cat(t_191, &*{t_192});
t_194 = __nm_cat(t_193, &*{t_172.f_0});
t_195 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849();
t_196 = __nm_cat(t_194, &*{t_195});
r_197 = { let mut __t = t_171; let __v = t_196; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
} else {
r_197 = t_171;
}
t_171 = r_197;
t_173 = (t_173).wrapping_add(1u64);
}
r_269 = t_171;
return r_269;
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_o4(mut v_200: Tstd_Map_43abfc77, mut t_163: Arc<Vec<Arc<String>>>, mut a0: Tstrata_types_TenantSchema, mut v_198: Tstrata_types_ObjectTypeId, mut t_157: Tstd_Tuple2_cd9fd621) -> Arc<Vec<Arc<String>>> {
let mut t_201: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_202: Arc<Vec<Arc<String>>>;
let mut t_204: u64;
let mut t_205: u64;
let mut r_269: Arc<Vec<Arc<String>>>;
t_201 = k_std_map_keys_3954ef05(v_200);
t_202 = t_163;
t_204 = 0u64;
t_205 = (t_201.len() as u64);
'l_L_206: loop {
__nm_tick("strata.kernel.computed.writer_problems");
let mut t_203: Tstrata_types_FieldId;
let mut t_207: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_208: Tstd_Option_c840c1c2;
let mut r_216: u8;
let mut r_228: Arc<Vec<Arc<String>>>;
if ((((t_204) >= (t_205)) as u8)) != 0 {
break 'l_L_206;
} else {
}
t_203 = t_201[__nm_ix(t_204)].clone();
t_207 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_208 = k_std_map_get_72d7be2b_u(t_207, a0.f_1.clone(), v_198.clone());
{ let __nm_s = t_208;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_216 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_209: Tstrata_types_ObjectTypeDef;
let mut t_210: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_211: Tstd_Option_0e9265c3;
let mut r_215: u8;
v_209 = __f0;
t_210 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_211 = k_std_map_get_57f6cd71_u(t_210, v_209.f_2, t_203.clone());
{ let __nm_s = t_211;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_215 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_212: Tstrata_types_FieldDef;
let mut r_214: u8;
v_212 = __f0;
{ let __nm_s = v_212.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_214 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
r_214 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_215 = r_214;
}
_ => {
__nm_trap();
}
}
}
r_216 = r_215;
}
_ => {
__nm_trap();
}
}
}
if (r_216) != 0 {
let mut t_217: Arc<String>;
let mut t_218: Arc<String>;
let mut t_219: Arc<String>;
let mut t_220: Arc<String>;
let mut t_221: Arc<String>;
let mut t_222: Arc<String>;
let mut t_223: Arc<String>;
let mut t_224: Arc<String>;
let mut t_225: Arc<String>;
let mut t_226: Arc<String>;
let mut t_227: Arc<String>;
t_217 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_kfe87175b();
t_218 = t_157.f_0.f_0.clone();
t_219 = __nm_cat(t_217, &*{t_218});
t_220 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9();
t_221 = __nm_cat(t_219, &*{t_220});
t_222 = __nm_cat(t_221, &*{v_198.f_0.clone()});
t_223 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06();
t_224 = __nm_cat(t_222, &*{t_223});
t_225 = __nm_cat(t_224, &*{t_203.f_0});
t_226 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849();
t_227 = __nm_cat(t_225, &*{t_226});
r_228 = { let mut __t = t_202; let __v = t_227; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
} else {
r_228 = t_202;
}
t_202 = r_228;
t_204 = (t_204).wrapping_add(1u64);
}
r_269 = t_202;
return r_269;
}

pub fn k_strata_kernel_declared_types_DeclaredTyp_d1994882_u(mut a0: Tstrata_kernel_declared_types_DeclaredType, mut a1: Arc<String>) -> u8 {
return (&*(a0.f_2))(a1);
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e(mut a0: u8) -> Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> {
let mut t_0: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_1: Arc<String>;
let mut t_2: Tstrata_kernel_declared_types_TypeKind;
let mut t_3: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_4: Tstrata_kernel_declared_types_DeclaredType;
let mut t_5: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_kernel_declared_types_TypeKind;
let mut t_8: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_9: Tstrata_kernel_declared_types_DeclaredType;
let mut t_10: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_11: Arc<String>;
let mut t_12: Tstrata_kernel_declared_types_TypeKind;
let mut t_13: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_14: Tstrata_kernel_declared_types_DeclaredType;
let mut t_15: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_16: Arc<String>;
let mut t_17: Tstrata_kernel_declared_types_TypeKind;
let mut t_18: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_19: Tstrata_kernel_declared_types_DeclaredType;
let mut t_20: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_21: Arc<String>;
let mut t_22: Tstrata_kernel_declared_types_TypeKind;
let mut t_23: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_24: Tstrata_kernel_declared_types_DeclaredType;
let mut t_25: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_26: Arc<String>;
let mut t_27: Tstrata_kernel_declared_types_TypeKind;
let mut t_28: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_29: Tstrata_kernel_declared_types_DeclaredType;
let mut t_30: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_31: Arc<String>;
let mut t_32: Tstrata_kernel_declared_types_TypeKind;
let mut t_33: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_34: Tstrata_kernel_declared_types_DeclaredType;
let mut t_35: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_36: Arc<String>;
let mut t_37: Tstrata_kernel_declared_types_TypeKind;
let mut t_38: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_39: Tstrata_kernel_declared_types_DeclaredType;
let mut t_40: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_41: Arc<String>;
let mut t_42: Tstrata_kernel_declared_types_TypeKind;
let mut t_43: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_44: Tstrata_kernel_declared_types_DeclaredType;
let mut t_45: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_46: Arc<String>;
let mut t_47: Tstrata_kernel_declared_types_TypeKind;
let mut t_48: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_49: Tstrata_kernel_declared_types_DeclaredType;
let mut t_50: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_51: Arc<String>;
let mut t_52: Tstrata_kernel_declared_types_TypeKind;
let mut t_53: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_54: Tstrata_kernel_declared_types_DeclaredType;
let mut t_55: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_56: Arc<String>;
let mut t_57: Tstrata_kernel_declared_types_TypeKind;
let mut t_58: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_59: Tstrata_kernel_declared_types_DeclaredType;
let mut t_60: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_61: Arc<String>;
let mut t_62: Tstrata_kernel_declared_types_TypeKind;
let mut t_63: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_64: Tstrata_kernel_declared_types_DeclaredType;
let mut t_65: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_66: Arc<String>;
let mut t_67: Tstrata_kernel_declared_types_TypeKind;
let mut t_68: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_69: Tstrata_kernel_declared_types_DeclaredType;
let mut t_70: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_71: Arc<String>;
let mut t_72: Tstrata_kernel_declared_types_TypeKind;
let mut t_73: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_74: Tstrata_kernel_declared_types_DeclaredType;
let mut t_75: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_76: Arc<String>;
let mut t_77: Tstrata_kernel_declared_types_TypeKind;
let mut t_78: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_79: Tstrata_kernel_declared_types_DeclaredType;
let mut t_80: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_81: Arc<String>;
let mut t_82: Tstrata_kernel_declared_types_TypeKind;
let mut t_83: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_84: Tstrata_kernel_declared_types_DeclaredType;
let mut t_85: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_86: Arc<String>;
let mut t_87: Tstrata_kernel_declared_types_TypeKind;
let mut t_88: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_89: Tstrata_kernel_declared_types_DeclaredType;
let mut t_90: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_91: Arc<String>;
let mut t_92: Tstrata_kernel_declared_types_TypeKind;
let mut t_93: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_94: Tstrata_kernel_declared_types_DeclaredType;
let mut t_95: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_96: Arc<String>;
let mut t_97: Tstrata_kernel_declared_types_TypeKind;
let mut t_98: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_99: Tstrata_kernel_declared_types_DeclaredType;
let mut t_100: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_101: Arc<String>;
let mut t_102: Tstrata_kernel_declared_types_TypeKind;
let mut t_103: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_104: Tstrata_kernel_declared_types_DeclaredType;
let mut t_105: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_106: Arc<String>;
let mut t_107: Tstrata_kernel_declared_types_TypeKind;
let mut t_108: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_109: Tstrata_kernel_declared_types_DeclaredType;
let mut t_110: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_111: Arc<String>;
let mut t_112: Tstrata_kernel_declared_types_TypeKind;
let mut t_113: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_114: Tstrata_kernel_declared_types_DeclaredType;
let mut t_115: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_116: Arc<String>;
let mut t_117: Tstrata_kernel_declared_types_TypeKind;
let mut t_118: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_119: Tstrata_kernel_declared_types_DeclaredType;
let mut t_120: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_121: Arc<String>;
let mut t_122: Tstrata_kernel_declared_types_TypeKind;
let mut t_123: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_124: Tstrata_kernel_declared_types_DeclaredType;
let mut t_125: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_126: Arc<String>;
let mut t_127: Tstrata_kernel_declared_types_TypeKind;
let mut t_128: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_129: Tstrata_kernel_declared_types_DeclaredType;
let mut t_130: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_131: Arc<String>;
let mut t_132: Tstrata_kernel_declared_types_TypeKind;
let mut t_133: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_134: Tstrata_kernel_declared_types_DeclaredType;
t_0 = k_strata_kernel_declared_types_TYPES_a1182b4e_k9828f715();
t_1 = k_strata_kernel_declared_types_TYPES_a1182b4e_k164dd572();
t_2 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_3 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Aggrega_c54ee43a(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_4 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_1, f_1: t_2, f_2: t_3 };
t_5 = { let mut __t = t_0; let __v = t_4; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_6 = k_strata_kernel_declared_types_TYPES_a1182b4e_k72c750c0();
t_7 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_8 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Capabil_1aa9cebe(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_9 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_6, f_1: t_7, f_2: t_8 };
t_10 = { let mut __t = t_5; let __v = t_9; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_11 = k_strata_kernel_declared_types_TYPES_a1182b4e_kcf91bf0b();
t_12 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_13 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_DigestP_acf69dd7(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_14 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_11, f_1: t_12, f_2: t_13 };
t_15 = { let mut __t = t_10; let __v = t_14; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_16 = k_strata_kernel_declared_types_TYPES_a1182b4e_k6c8a1b8e();
t_17 = k_strata_kernel_declared_types_TYPES_a1182b4e_k34d6750f();
t_18 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Display_5635d1f5(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_19 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_16, f_1: t_17, f_2: t_18 };
t_20 = { let mut __t = t_15; let __v = t_19; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_21 = k_strata_kernel_declared_types_TYPES_a1182b4e_k9dc10a0a();
t_22 = k_strata_kernel_declared_types_TYPES_a1182b4e_k34d6750f();
t_23 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Domain_45012ef4(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_24 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_21, f_1: t_22, f_2: t_23 };
t_25 = { let mut __t = t_20; let __v = t_24; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_26 = k_strata_kernel_declared_types_TYPES_a1182b4e_k380b70a6();
t_27 = k_strata_kernel_declared_types_TYPES_a1182b4e_k34d6750f();
t_28 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_EmailAd_55101658(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_29 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_26, f_1: t_27, f_2: t_28 };
t_30 = { let mut __t = t_25; let __v = t_29; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_31 = k_strata_kernel_declared_types_TYPES_a1182b4e_kacf29db5();
t_32 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_33 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_34 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_31, f_1: t_32, f_2: t_33 };
t_35 = { let mut __t = t_30; let __v = t_34; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_36 = k_strata_kernel_declared_types_TYPES_a1182b4e_k72351e82();
t_37 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_38 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_LedgerP_d4142bc4(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_39 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_36, f_1: t_37, f_2: t_38 };
t_40 = { let mut __t = t_35; let __v = t_39; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_41 = k_strata_kernel_declared_types_TYPES_a1182b4e_k68172164();
t_42 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_43 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_LedgerP_cb93af77(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_44 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_41, f_1: t_42, f_2: t_43 };
t_45 = { let mut __t = t_40; let __v = t_44; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_46 = k_strata_kernel_declared_types_TYPES_a1182b4e_k382e6608();
t_47 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_48 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_LedgerU_b7cfc1ad(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_49 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_46, f_1: t_47, f_2: t_48 };
t_50 = { let mut __t = t_45; let __v = t_49; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_51 = k_strata_kernel_declared_types_TYPES_a1182b4e_k49dd36bc();
t_52 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_53 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Message_b9d39e28(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_54 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_51, f_1: t_52, f_2: t_53 };
t_55 = { let mut __t = t_50; let __v = t_54; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_56 = k_strata_kernel_declared_types_TYPES_a1182b4e_k7aec8112();
t_57 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_58 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Message_f6a1393d(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_59 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_56, f_1: t_57, f_2: t_58 };
t_60 = { let mut __t = t_55; let __v = t_59; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_61 = k_strata_kernel_declared_types_TYPES_a1182b4e_k732b2d54();
t_62 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_63 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Notific_8c60218f(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_64 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_61, f_1: t_62, f_2: t_63 };
t_65 = { let mut __t = t_60; let __v = t_64; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_66 = k_strata_kernel_declared_types_TYPES_a1182b4e_k66fc8993();
t_67 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_68 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Notific_c1e6d674(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_69 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_66, f_1: t_67, f_2: t_68 };
t_70 = { let mut __t = t_65; let __v = t_69; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_71 = k_strata_kernel_declared_types_TYPES_a1182b4e_k8482a63a();
t_72 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_73 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_ObjectA_2cc67e69(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_74 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_71, f_1: t_72, f_2: t_73 };
t_75 = { let mut __t = t_70; let __v = t_74; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_76 = k_strata_kernel_declared_types_TYPES_a1182b4e_k1b84b584();
t_77 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_78 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_ObjectT_f3e1f430(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_79 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_76, f_1: t_77, f_2: t_78 };
t_80 = { let mut __t = t_75; let __v = t_79; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_81 = k_strata_kernel_declared_types_TYPES_a1182b4e_k44a9251b();
t_82 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_83 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Persona_fff35ebf(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_84 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_81, f_1: t_82, f_2: t_83 };
t_85 = { let mut __t = t_80; let __v = t_84; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_86 = k_strata_kernel_declared_types_TYPES_a1182b4e_k558c136e();
t_87 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_88 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Princip_703f2730(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_89 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_86, f_1: t_87, f_2: t_88 };
t_90 = { let mut __t = t_85; let __v = t_89; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_91 = k_strata_kernel_declared_types_TYPES_a1182b4e_k777bb22d();
t_92 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_93 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Product_5ebed97a(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_94 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_91, f_1: t_92, f_2: t_93 };
t_95 = { let mut __t = t_90; let __v = t_94; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_96 = k_strata_kernel_declared_types_TYPES_a1182b4e_k2c09a3e5();
t_97 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_98 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Registr_e15be195(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_99 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_96, f_1: t_97, f_2: t_98 };
t_100 = { let mut __t = t_95; let __v = t_99; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_101 = k_strata_kernel_declared_types_TYPES_a1182b4e_k613d0acb();
t_102 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_103 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_RoleId_5a48a42b(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_104 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_101, f_1: t_102, f_2: t_103 };
t_105 = { let mut __t = t_100; let __v = t_104; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_106 = k_strata_kernel_declared_types_TYPES_a1182b4e_k5e8333f9();
t_107 = k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8();
t_108 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_SendCha_dc60b219(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_109 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_106, f_1: t_107, f_2: t_108 };
t_110 = { let mut __t = t_105; let __v = t_109; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_111 = k_strata_kernel_declared_types_TYPES_a1182b4e_kad353ef9();
t_112 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_113 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Setting_e79e50ce(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_114 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_111, f_1: t_112, f_2: t_113 };
t_115 = { let mut __t = t_110; let __v = t_114; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_116 = k_strata_kernel_declared_types_TYPES_a1182b4e_kf7b58db0();
t_117 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_118 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_TeamId_39487081(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_119 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_116, f_1: t_117, f_2: t_118 };
t_120 = { let mut __t = t_115; let __v = t_119; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_121 = k_strata_kernel_declared_types_TYPES_a1182b4e_kfe72f229();
t_122 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_123 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Templat_0ce7b77b(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_124 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_121, f_1: t_122, f_2: t_123 };
t_125 = { let mut __t = t_120; let __v = t_124; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_126 = k_strata_kernel_declared_types_TYPES_a1182b4e_k944dd2e2();
t_127 = k_strata_kernel_declared_types_TYPES_a1182b4e_k34d6750f();
t_128 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Url_4a415b4e(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_129 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_126, f_1: t_127, f_2: t_128 };
t_130 = { let mut __t = t_125; let __v = t_129; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
t_131 = k_strata_kernel_declared_types_TYPES_a1182b4e_kd9141e53();
t_132 = k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483();
t_133 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_json_decodes_types_Workflo_a8c3d99c(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_134 = Tstrata_kernel_declared_types_DeclaredType { f_0: t_131, f_1: t_132, f_2: t_133 };
return { let mut __t = t_130; let __v = t_134; __nm_push("strata.kernel.declared_types.TYPES", &mut __t, __v); __t };
}

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483__nm_init() -> Tstrata_kernel_declared_types_TypeKind {
return Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C1) };
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483() -> Tstrata_kernel_declared_types_TypeKind { __nm_konst(16599897532556290754u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483", k_strata_kernel_declared_types_TYPES_a1182b4e_k03959483__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k164dd572__nm_init() -> Arc<String> {
return Arc::new(String::from("aggregate-kind"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k164dd572() -> Arc<String> { __nm_konst(18344278497293933751u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k164dd572", k_strata_kernel_declared_types_TYPES_a1182b4e_k164dd572__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k1b84b584__nm_init() -> Arc<String> {
return Arc::new(String::from("object-type-id"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k1b84b584() -> Arc<String> { __nm_konst(9808481803953478182u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k1b84b584", k_strata_kernel_declared_types_TYPES_a1182b4e_k1b84b584__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k2c09a3e5__nm_init() -> Arc<String> {
return Arc::new(String::from("registration-mode"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k2c09a3e5() -> Arc<String> { __nm_konst(11939996408737843848u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k2c09a3e5", k_strata_kernel_declared_types_TYPES_a1182b4e_k2c09a3e5__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k34d6750f__nm_init() -> Tstrata_kernel_declared_types_TypeKind {
return Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C2) };
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k34d6750f() -> Tstrata_kernel_declared_types_TypeKind { __nm_konst(2234648737581169817u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k34d6750f", k_strata_kernel_declared_types_TYPES_a1182b4e_k34d6750f__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k380b70a6__nm_init() -> Arc<String> {
return Arc::new(String::from("email-address"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k380b70a6() -> Arc<String> { __nm_konst(2674775846670549317u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k380b70a6", k_strata_kernel_declared_types_TYPES_a1182b4e_k380b70a6__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k382e6608__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-unit"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k382e6608() -> Arc<String> { __nm_konst(13327787974206590663u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k382e6608", k_strata_kernel_declared_types_TYPES_a1182b4e_k382e6608__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k44a9251b__nm_init() -> Arc<String> {
return Arc::new(String::from("personal-kind"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k44a9251b() -> Arc<String> { __nm_konst(16419195994045080208u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k44a9251b", k_strata_kernel_declared_types_TYPES_a1182b4e_k44a9251b__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k49dd36bc__nm_init() -> Arc<String> {
return Arc::new(String::from("message-category-id"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k49dd36bc() -> Arc<String> { __nm_konst(7668736542332587960u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k49dd36bc", k_strata_kernel_declared_types_TYPES_a1182b4e_k49dd36bc__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k558c136e__nm_init() -> Arc<String> {
return Arc::new(String::from("principal-id"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k558c136e() -> Arc<String> { __nm_konst(5842223920982226401u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k558c136e", k_strata_kernel_declared_types_TYPES_a1182b4e_k558c136e__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k5e8333f9__nm_init() -> Arc<String> {
return Arc::new(String::from("send-channel"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k5e8333f9() -> Arc<String> { __nm_konst(1593361322857722906u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k5e8333f9", k_strata_kernel_declared_types_TYPES_a1182b4e_k5e8333f9__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k613d0acb__nm_init() -> Arc<String> {
return Arc::new(String::from("role-id"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k613d0acb() -> Arc<String> { __nm_konst(10910903266417833401u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k613d0acb", k_strata_kernel_declared_types_TYPES_a1182b4e_k613d0acb__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k66fc8993__nm_init() -> Arc<String> {
return Arc::new(String::from("notification-mode"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k66fc8993() -> Arc<String> { __nm_konst(2867276632989073232u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k66fc8993", k_strata_kernel_declared_types_TYPES_a1182b4e_k66fc8993__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k68172164__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-pool-name"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k68172164() -> Arc<String> { __nm_konst(949725298694054649u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k68172164", k_strata_kernel_declared_types_TYPES_a1182b4e_k68172164__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k6c8a1b8e__nm_init() -> Arc<String> {
return Arc::new(String::from("display-name"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k6c8a1b8e() -> Arc<String> { __nm_konst(14417129285116846797u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k6c8a1b8e", k_strata_kernel_declared_types_TYPES_a1182b4e_k6c8a1b8e__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k72351e82__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-period"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k72351e82() -> Arc<String> { __nm_konst(6832414962317222867u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k72351e82", k_strata_kernel_declared_types_TYPES_a1182b4e_k72351e82__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k72c750c0__nm_init() -> Arc<String> {
return Arc::new(String::from("capability-name"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k72c750c0() -> Arc<String> { __nm_konst(15936583495536232141u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k72c750c0", k_strata_kernel_declared_types_TYPES_a1182b4e_k72c750c0__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k732b2d54__nm_init() -> Arc<String> {
return Arc::new(String::from("notification-channel"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k732b2d54() -> Arc<String> { __nm_konst(13629129999163074321u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k732b2d54", k_strata_kernel_declared_types_TYPES_a1182b4e_k732b2d54__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k777bb22d__nm_init() -> Arc<String> {
return Arc::new(String::from("product-id"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k777bb22d() -> Arc<String> { __nm_konst(1294851517020516451u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k777bb22d", k_strata_kernel_declared_types_TYPES_a1182b4e_k777bb22d__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k7aec8112__nm_init() -> Arc<String> {
return Arc::new(String::from("message-category-purpose"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k7aec8112() -> Arc<String> { __nm_konst(18193297159739444774u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k7aec8112", k_strata_kernel_declared_types_TYPES_a1182b4e_k7aec8112__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k8482a63a__nm_init() -> Arc<String> {
return Arc::new(String::from("object-action"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k8482a63a() -> Arc<String> { __nm_konst(84168570845688336u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k8482a63a", k_strata_kernel_declared_types_TYPES_a1182b4e_k8482a63a__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k944dd2e2__nm_init() -> Arc<String> {
return Arc::new(String::from("url"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k944dd2e2() -> Arc<String> { __nm_konst(7529706121527797007u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k944dd2e2", k_strata_kernel_declared_types_TYPES_a1182b4e_k944dd2e2__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k9828f715__nm_init() -> Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> {
return Arc::new(Vec::<Tstrata_kernel_declared_types_DeclaredType>::new());
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k9828f715() -> Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>> { __nm_konst(16926034089516650120u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k9828f715", k_strata_kernel_declared_types_TYPES_a1182b4e_k9828f715__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_k9dc10a0a__nm_init() -> Arc<String> {
return Arc::new(String::from("domain"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_k9dc10a0a() -> Arc<String> { __nm_konst(10671854813539697117u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_k9dc10a0a", k_strata_kernel_declared_types_TYPES_a1182b4e_k9dc10a0a__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_kacf29db5__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-order"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_kacf29db5() -> Arc<String> { __nm_konst(18097223676107992079u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_kacf29db5", k_strata_kernel_declared_types_TYPES_a1182b4e_kacf29db5__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_kad353ef9__nm_init() -> Arc<String> {
return Arc::new(String::from("setting-id"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_kad353ef9() -> Arc<String> { __nm_konst(15338186720189907854u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_kad353ef9", k_strata_kernel_declared_types_TYPES_a1182b4e_kad353ef9__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_kcf91bf0b__nm_init() -> Arc<String> {
return Arc::new(String::from("digest-period"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_kcf91bf0b() -> Arc<String> { __nm_konst(2817147149830795631u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_kcf91bf0b", k_strata_kernel_declared_types_TYPES_a1182b4e_kcf91bf0b__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_kd9141e53__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow-id"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_kd9141e53() -> Arc<String> { __nm_konst(3866777550235103431u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_kd9141e53", k_strata_kernel_declared_types_TYPES_a1182b4e_kd9141e53__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8__nm_init() -> Tstrata_kernel_declared_types_TypeKind {
return Tstrata_kernel_declared_types_TypeKind { v: Arc::new(__nm_Tstrata_kernel_declared_types_TypeKind::C0) };
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8() -> Tstrata_kernel_declared_types_TypeKind { __nm_konst(2407123503393573680u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8", k_strata_kernel_declared_types_TYPES_a1182b4e_kec116eb8__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_kf7b58db0__nm_init() -> Arc<String> {
return Arc::new(String::from("team-id"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_kf7b58db0() -> Arc<String> { __nm_konst(17024997200504421601u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_kf7b58db0", k_strata_kernel_declared_types_TYPES_a1182b4e_kf7b58db0__nm_init) }

fn k_strata_kernel_declared_types_TYPES_a1182b4e_kfe72f229__nm_init() -> Arc<String> {
return Arc::new(String::from("template-id"));
}

pub fn k_strata_kernel_declared_types_TYPES_a1182b4e_kfe72f229() -> Arc<String> { __nm_konst(13345662752214333794u64, "k_strata_kernel_declared_types_TYPES_a1182b4e_kfe72f229", k_strata_kernel_declared_types_TYPES_a1182b4e_kfe72f229__nm_init) }

pub fn k_strata_kernel_declared_types_TypeKind_as_8b1f5239(mut a0: Tstrata_kernel_declared_types_TypeKind) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_declared_types_TypeKind::C0 => {
r_0 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc21e463f();
}
__nm_Tstrata_kernel_declared_types_TypeKind::C1 => {
r_0 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239_k3cf9c21b();
}
__nm_Tstrata_kernel_declared_types_TypeKind::C2 => {
r_0 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc2784faf();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_declared_types_TypeKind_as_8b1f5239_k3cf9c21b__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_declared_types_TypeKind_as_8b1f5239_k3cf9c21b() -> Arc<String> { __nm_konst(4156073904984106433u64, "k_strata_kernel_declared_types_TypeKind_as_8b1f5239_k3cf9c21b", k_strata_kernel_declared_types_TypeKind_as_8b1f5239_k3cf9c21b__nm_init) }

fn k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc21e463f__nm_init() -> Arc<String> {
return Arc::new(String::from("enum"));
}

pub fn k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc21e463f() -> Arc<String> { __nm_konst(16334927199027706720u64, "k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc21e463f", k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc21e463f__nm_init) }

fn k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc2784faf__nm_init() -> Arc<String> {
return Arc::new(String::from("scalar"));
}

pub fn k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc2784faf() -> Arc<String> { __nm_konst(2011350200597591186u64, "k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc2784faf", k_strata_kernel_declared_types_TypeKind_as_8b1f5239_kc2784faf__nm_init) }

pub fn k_strata_kernel_declared_types_lookup_5619b262(mut a0: Arc<String>) -> Tstd_Option_19fb4d02 {
let mut t_0: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_1: Tstd_Option_19fb4d02;
let mut t_2: Tstd_Option_19fb4d02;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_strata_kernel_declared_types_TYPES_a1182b4e(0u8);
t_1 = k_strata_kernel_declared_types_lookup_5619b262_ka545f5bd();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.declared_types.lookup");
let mut t_3: Tstrata_kernel_declared_types_DeclaredType;
let mut r_10: Tstd_Option_19fb4d02;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19fb4d02::C0 => {
let mut t_7: u8;
let mut r_8: Tstd_Option_19fb4d02;
t_7 = __nm_seq(&*{t_3.f_0.clone()}, &*{a0.clone()});
if (t_7) != 0 {
r_8 = Tstd_Option_19fb4d02 { v: Arc::new(__nm_Tstd_Option_19fb4d02::C1(t_3)) };
} else {
r_8 = k_strata_kernel_declared_types_lookup_5619b262_ka545f5bd();
}
r_10 = r_8;
}
__nm_Tstd_Option_19fb4d02::C1(__f0) => {
let mut v_9: Tstrata_kernel_declared_types_DeclaredType;
v_9 = __f0;
r_10 = Tstd_Option_19fb4d02 { v: Arc::new(__nm_Tstd_Option_19fb4d02::C1(v_9)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_10;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_declared_types_lookup_5619b262_ka545f5bd__nm_init() -> Tstd_Option_19fb4d02 {
return Tstd_Option_19fb4d02 { v: Arc::new(__nm_Tstd_Option_19fb4d02::C0) };
}

pub fn k_strata_kernel_declared_types_lookup_5619b262_ka545f5bd() -> Tstd_Option_19fb4d02 { __nm_konst(103760204133425362u64, "k_strata_kernel_declared_types_lookup_5619b262_ka545f5bd", k_strata_kernel_declared_types_lookup_5619b262_ka545f5bd__nm_init) }

pub fn k_strata_kernel_declared_types_names_c08aecaf(mut a0: u8) -> Arc<String> {
let mut t_0: Arc<Vec<Tstrata_kernel_declared_types_DeclaredType>>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_strata_kernel_declared_types_TYPES_a1182b4e(0u8);
t_1 = k_strata_kernel_declared_types_names_c08aecaf_k62fbeac5();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.declared_types.names");
let mut t_3: Tstrata_kernel_declared_types_DeclaredType;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: u8;
let mut r_12: Arc<String>;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = __nm_bofu(((__nm_slen(&*{t_2.clone()})) as u128));
t_8 = Big::S(0i64);
t_9 = __nm_beq(t_7, t_8);
if (t_9) != 0 {
r_12 = t_3.f_0;
} else {
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
t_10 = k_strata_kernel_declared_types_names_c08aecaf_kfef2e9b1();
t_11 = __nm_cat(t_2, &*{t_10});
r_12 = __nm_cat(t_11, &*{t_3.f_0});
}
t_2 = r_12;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_declared_types_names_c08aecaf_k62fbeac5__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_declared_types_names_c08aecaf_k62fbeac5() -> Arc<String> { __nm_konst(11777431194830809936u64, "k_strata_kernel_declared_types_names_c08aecaf_k62fbeac5", k_strata_kernel_declared_types_names_c08aecaf_k62fbeac5__nm_init) }

fn k_strata_kernel_declared_types_names_c08aecaf_kfef2e9b1__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_declared_types_names_c08aecaf_kfef2e9b1() -> Arc<String> { __nm_konst(48564050535733671u64, "k_strata_kernel_declared_types_names_c08aecaf_kfef2e9b1", k_strata_kernel_declared_types_names_c08aecaf_kfef2e9b1__nm_init) }

pub fn k_strata_kernel_declared_types_value_probl_ddbc156d_u(mut a0: Tstrata_kernel_declared_types_DeclaredType, mut a1: Tstrata_types_Value) -> Tstd_Option_ac72a09a {
let mut r_88: Tstd_Option_ac72a09a;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_38: Arc<String>;
let mut t_39: u8;
let mut r_48: Tstd_Option_ac72a09a;
v_38 = __f0.clone();
t_39 = k_strata_kernel_declared_types_DeclaredTyp_d1994882_u(a0.clone(), v_38.clone());
if (t_39) != 0 {
r_48 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k244603f9();
} else {
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
t_40 = k_strata_kernel_debug_str_366768f8(v_38);
t_41 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k3c5a5844();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239(a0.f_1);
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k6ffca6da();
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = __nm_cat(t_46, &*{a0.f_0});
r_48 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_47)) };
}
r_88 = r_48;
}
_ => {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
t_0 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k350b29d5();
t_1 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k3c5a5844();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_declared_types_TypeKind_as_8b1f5239(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_k6ffca6da();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = __nm_cat(t_8, &*{a0.f_0});
t_10 = k_strata_kernel_declared_types_value_probl_ddbc156d_u_kbb45aa9d();
t_11 = __nm_cat(t_9, &*{t_10});
r_88 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
}
}
}
return r_88;
}

fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_k244603f9__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_k244603f9() -> Tstd_Option_ac72a09a { __nm_konst(12528815962267680682u64, "k_strata_kernel_declared_types_value_probl_ddbc156d_u_k244603f9", k_strata_kernel_declared_types_value_probl_ddbc156d_u_k244603f9__nm_init) }

fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_k350b29d5__nm_init() -> Arc<String> {
return Arc::new(String::from("a "));
}

pub fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_k350b29d5() -> Arc<String> { __nm_konst(3595207222257575410u64, "k_strata_kernel_declared_types_value_probl_ddbc156d_u_k350b29d5", k_strata_kernel_declared_types_value_probl_ddbc156d_u_k350b29d5__nm_init) }

fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_k3c5a5844__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a value of the "));
}

pub fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_k3c5a5844() -> Arc<String> { __nm_konst(4160134337244719554u64, "k_strata_kernel_declared_types_value_probl_ddbc156d_u_k3c5a5844", k_strata_kernel_declared_types_value_probl_ddbc156d_u_k3c5a5844__nm_init) }

fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_k6ffca6da__nm_init() -> Arc<String> {
return Arc::new(String::from(" type "));
}

pub fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_k6ffca6da() -> Arc<String> { __nm_konst(13061710331869204501u64, "k_strata_kernel_declared_types_value_probl_ddbc156d_u_k6ffca6da", k_strata_kernel_declared_types_value_probl_ddbc156d_u_k6ffca6da__nm_init) }

fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_kbb45aa9d__nm_init() -> Arc<String> {
return Arc::new(String::from(", which takes text"));
}

pub fn k_strata_kernel_declared_types_value_probl_ddbc156d_u_kbb45aa9d() -> Arc<String> { __nm_konst(12412584339062334897u64, "k_strata_kernel_declared_types_value_probl_ddbc156d_u_kbb45aa9d", k_strata_kernel_declared_types_value_probl_ddbc156d_u_kbb45aa9d__nm_init) }

pub fn k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(mut a0: u8) -> Arc<Vec<Arc<String>>> {
return k_strata_kernel_definitions_COMMON_PARAMS_b057eebf_k78a89a81();
}

fn k_strata_kernel_definitions_COMMON_PARAMS_b057eebf_k78a89a81__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("seq")); __nm_push("strata.kernel.definitions.COMMON_PARAMS", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("at")); __nm_push("strata.kernel.definitions.COMMON_PARAMS", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("hop")); __nm_push("strata.kernel.definitions.COMMON_PARAMS", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_COMMON_PARAMS_b057eebf_k78a89a81() -> Arc<Vec<Arc<String>>> { __nm_konst(9256392046951843836u64, "k_strata_kernel_definitions_COMMON_PARAMS_b057eebf_k78a89a81", k_strata_kernel_definitions_COMMON_PARAMS_b057eebf_k78a89a81__nm_init) }

pub fn k_strata_kernel_definitions_LEDGER_POST_63c785e9(mut a0: u8) -> Arc<String> {
return k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc();
}

fn k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-post"));
}

pub fn k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc() -> Arc<String> { __nm_konst(5329639941731607694u64, "k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc", k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc__nm_init) }

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_AutomationStep, mut a3: Tstrata_kernel_expr_TypeEnv, mut a4: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_161: Arc<Vec<Arc<String>>>;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
let mut v_0: Tstrata_types_ObjectTypeId;
let mut v_1: Tstd_Map_43abfc77;
v_0 = __f0;
v_1 = __f1;
r_161 = k_strata_kernel_definitions_written_proble_038c54d6_u(a0, a1, v_0, v_1, a3, a4);
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
let mut v_2: Tstrata_types_ObjectTypeId;
let mut v_3: Tstrata_types_Expr;
let mut v_4: Tstd_Map_43abfc77;
let mut x_5: Arc<Vec<Arc<String>>>;
let mut t_6: Arc<String>;
v_2 = __f0;
v_3 = __f1;
v_4 = __f2;
x_5 = k_strata_kernel_definitions_written_proble_038c54d6_u(a0, a1.clone(), v_2, v_4, a3.clone(), a4);
t_6 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea();
r_161 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_5, a1, t_6, v_3, a3, 0u8);
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
let mut v_7: Tstrata_types_ObjectTypeId;
let mut v_8: Tstrata_types_Expr;
let mut t_9: Tstd_Map_43abfc77;
let mut x_10: Arc<Vec<Arc<String>>>;
let mut t_11: Arc<String>;
v_7 = __f0;
v_8 = __f1;
t_9 = k_std_map_empty_d25071cb();
x_10 = k_strata_kernel_definitions_written_proble_038c54d6_u(a0, a1.clone(), v_7, t_9, a3.clone(), a4);
t_11 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea();
r_161 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_10, a1, t_11, v_8, a3, 0u8);
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
let mut v_12: Tstrata_types_Expr;
let mut v_13: Tstrata_types_LedgerUnit;
let mut v_14: Tstrata_types_Expr;
let mut t_16: Arc<String>;
let mut x_17: Arc<Vec<Arc<String>>>;
let mut t_18: Arc<String>;
let mut x_19: Arc<Vec<Arc<String>>>;
let mut t_20: Tstrata_kernel_definitions_ReferenceCheck;
v_12 = __f0;
v_13 = __f1;
v_14 = __f2;
t_16 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke9668fab();
x_17 = k_strata_kernel_definitions_check_expr_f11bd369_u(a4, a1.clone(), t_16, v_12, a3.clone(), 0u8);
t_18 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k7f425131();
x_19 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_17, a1.clone(), t_18, v_14, a3, 0u8);
t_20 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u(a0, v_13);
r_161 = k_strata_kernel_definitions_report_85b650e6_u(t_20, a1, x_19);
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
let mut v_21: Tstrata_types_TemplateId;
let mut v_22: Tstd_Option_28e54c83;
let mut v_23: Tstd_Option_28e54c83;
let mut v_24: Tstd_Option_34f1e213;
v_21 = __f0;
v_22 = __f1;
v_23 = __f2;
v_24 = __f3;
r_161 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_o0(v_22, v_23, v_24, a4, a1, a3, a0, v_21);
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
let mut v_52: Tstrata_types_TemplateId;
let mut v_53: Tstd_Option_28e54c83;
let mut v_54: Tstd_Option_34f1e213;
let mut v_55: Tstd_Option_28e54c83;
v_52 = __f0;
v_53 = __f1;
v_54 = __f2;
v_55 = __f3;
r_161 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_o1(v_53, v_54, a4, a1, a3, a0, v_52, v_55);
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_78: Tstrata_types_TemplateId;
let mut t_84: Tstrata_kernel_definitions_ReferenceCheck;
v_78 = __f1;
t_84 = k_strata_kernel_definitions_template_refer_4c76fdfb_u(a0, v_78);
r_161 = k_strata_kernel_definitions_report_85b650e6_u(t_84, a1, a4);
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
let mut v_86: Tstd_Map_ce0fae1e;
v_86 = __f1;
r_161 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_o2(v_86, a4, a1, a3);
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
let mut v_95: Tstrata_types_DurationMs;
v_95 = __f0;
r_161 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_o3(v_95, a4);
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
let mut v_104: Tstrata_types_Expr;
let mut t_105: Arc<String>;
v_104 = __f0;
t_105 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke0b7cc98();
r_161 = k_strata_kernel_definitions_check_expr_f11bd369_u(a4, a1, t_105, v_104, a3, 0u8);
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
let mut v_106: Tstrata_types_Expr;
let mut v_107: Tstd_Option_e247e6e2;
let mut v_108: Tstd_Option_28e54c83;
v_106 = __f0;
v_107 = __f1;
v_108 = __f2;
r_161 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_o4(v_107, v_108, a4, a1, a3, a0, v_106);
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
let mut v_135: Tstrata_types_SegmentId;
let mut v_136: u32;
v_135 = __f0;
v_136 = __f1;
r_161 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_o5(a0, v_135, a1, a4, v_136);
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
let mut v_148: Tstrata_types_PolicyId;
let mut t_152: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>;
let mut t_153: u8;
let mut t_154: u8;
let mut r_158: Arc<Vec<Arc<String>>>;
v_148 = __f0;
t_152 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_153 = k_std_map_has_de378564_u(t_152, a0.f_6, v_148.clone());
t_154 = ((t_153) ^ (1u8));
if (t_154) != 0 {
let mut t_155: Arc<String>;
let mut t_156: Arc<String>;
let mut t_157: Arc<String>;
t_155 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_kc8080c01();
t_156 = __nm_cat(a1, &*{t_155});
t_157 = __nm_cat(t_156, &*{v_148.f_0});
r_158 = { let mut __t = a4; let __v = t_157; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_158 = a4;
}
r_161 = r_158;
}
_ => {
r_161 = a4;
}
}
}
return r_161;
}

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k03141995__nm_init() -> Arc<String> {
return Arc::new(String::from("a notice names exactly one of to and segment"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k03141995() -> Arc<String> { __nm_konst(3321288223270578474u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k03141995", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k03141995__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k04831d8f__nm_init() -> Arc<String> {
return Arc::new(String::from("address"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k04831d8f() -> Arc<String> { __nm_konst(10263759159228356572u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k04831d8f", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k04831d8f__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k4260cbad__nm_init() -> Arc<String> {
return Arc::new(String::from("condition"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k4260cbad() -> Arc<String> { __nm_konst(16145658527253875540u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k4260cbad", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k4260cbad__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k56931e66__nm_init() -> Arc<String> {
return Arc::new(String::from("to"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k56931e66() -> Arc<String> { __nm_konst(10748824747940089030u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k56931e66", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k56931e66__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k747810ee__nm_init() -> Arc<String> {
return Arc::new(String::from("a wait is from 1 ms to 366 days"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k747810ee() -> Arc<String> { __nm_konst(9446349287491991050u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k747810ee", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k747810ee__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k75c188e2__nm_init() -> Arc<String> {
return Arc::new(String::from("body "));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k75c188e2() -> Arc<String> { __nm_konst(16108962225237628376u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k75c188e2", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k75c188e2__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k7f425131__nm_init() -> Arc<String> {
return Arc::new(String::from("amount"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k7f425131() -> Arc<String> { __nm_konst(17478948384018913649u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k7f425131", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k7f425131__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea__nm_init() -> Arc<String> {
return Arc::new(String::from("record"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea() -> Arc<String> { __nm_konst(7667604072093240961u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kc8080c01__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown policy "));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kc8080c01() -> Arc<String> { __nm_konst(300332869380588006u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_kc8080c01", k_strata_kernel_definitions_action_problem_2aef0e8b_u_kc8080c01__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke0b7cc98__nm_init() -> Arc<String> {
return Arc::new(String::from("at"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke0b7cc98() -> Arc<String> { __nm_konst(11275658164373067501u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke0b7cc98", k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke0b7cc98__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke9668fab__nm_init() -> Arc<String> {
return Arc::new(String::from("owner"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke9668fab() -> Arc<String> { __nm_konst(4509702807240661177u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke9668fab", k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke9668fab__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kee49761a__nm_init() -> Arc<String> {
return Arc::new(String::from("a fan-out batch is from 1 to 100"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kee49761a() -> Arc<String> { __nm_konst(6154001485496140325u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_kee49761a", k_strata_kernel_definitions_action_problem_2aef0e8b_u_kee49761a__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kf0e83b25__nm_init() -> Arc<String> {
return Arc::new(String::from("a mail names exactly one of to, address and segment"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kf0e83b25() -> Arc<String> { __nm_konst(7325015665698917009u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_kf0e83b25", k_strata_kernel_definitions_action_problem_2aef0e8b_u_kf0e83b25__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kfc560dca__nm_init() -> Arc<String> {
return Arc::new(String::from("a branch names both an object type and a record, or neither"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kfc560dca() -> Arc<String> { __nm_konst(7321215060250413729u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_kfc560dca", k_strata_kernel_definitions_action_problem_2aef0e8b_u_kfc560dca__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kff4c4022__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown object type "));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kff4c4022() -> Arc<String> { __nm_konst(523236661933885619u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_kff4c4022", k_strata_kernel_definitions_action_problem_2aef0e8b_u_kff4c4022__nm_init) }

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_o0(mut v_22: Tstd_Option_28e54c83, mut v_23: Tstd_Option_28e54c83, mut v_24: Tstd_Option_34f1e213, mut a4: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a3: Tstrata_kernel_expr_TypeEnv, mut a0: Tstrata_types_TenantSchema, mut v_21: Tstrata_types_TemplateId) -> Arc<Vec<Arc<String>>> {
let mut r_27: Big;
let mut r_29: Big;
let mut t_30: Big;
let mut r_32: Big;
let mut x_33: Big;
let mut t_34: Big;
let mut t_35: u8;
let mut r_37: Arc<Vec<Arc<String>>>;
let mut x_38: Arc<Vec<Arc<String>>>;
let mut r_41: Arc<Vec<Arc<String>>>;
let mut x_42: Arc<Vec<Arc<String>>>;
let mut r_45: Arc<Vec<Arc<String>>>;
let mut x_46: Arc<Vec<Arc<String>>>;
let mut r_49: Arc<Vec<Arc<String>>>;
let mut x_50: Arc<Vec<Arc<String>>>;
let mut t_51: Tstrata_kernel_definitions_ReferenceCheck;
let mut r_161: Arc<Vec<Arc<String>>>;
{ let __nm_s = v_22.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_27 = Big::S(0i64);
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
r_27 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_23.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_29 = Big::S(0i64);
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
r_29 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
t_30 = __nm_badd(r_27, r_29);
{ let __nm_s = v_24.clone();
match &*__nm_s.v {
__nm_Tstd_Option_34f1e213::C0 => {
r_32 = Big::S(0i64);
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
r_32 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_33 = __nm_badd(t_30, r_32);
t_34 = Big::S(1i64);
t_35 = __nm_beq(x_33, t_34);
if (t_35) != 0 {
r_37 = a4;
} else {
let mut t_36: Arc<String>;
t_36 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_kf0e83b25();
r_37 = { let mut __t = a4; let __v = t_36; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
}
x_38 = r_37;
{ let __nm_s = v_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_41 = x_38;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_39: Tstrata_types_Expr;
let mut t_40: Arc<String>;
v_39 = __f0;
t_40 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k56931e66();
r_41 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_38, a1.clone(), t_40, v_39, a3.clone(), 0u8);
}
_ => {
__nm_trap();
}
}
}
x_42 = r_41;
{ let __nm_s = v_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_45 = x_42;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_43: Tstrata_types_Expr;
let mut t_44: Arc<String>;
v_43 = __f0;
t_44 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k04831d8f();
r_45 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_42, a1.clone(), t_44, v_43, a3, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
{ let __nm_s = v_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34f1e213::C0 => {
r_49 = x_46;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
let mut v_47: Tstrata_types_SegmentId;
let mut t_48: Tstrata_kernel_definitions_ReferenceCheck;
v_47 = __f0;
t_48 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0.clone(), v_47);
r_49 = k_strata_kernel_definitions_report_85b650e6_u(t_48, a1.clone(), x_46);
}
_ => {
__nm_trap();
}
}
}
x_50 = r_49;
t_51 = k_strata_kernel_definitions_template_refer_4c76fdfb_u(a0, v_21);
r_161 = k_strata_kernel_definitions_report_85b650e6_u(t_51, a1, x_50);
return r_161;
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_o1(mut v_53: Tstd_Option_28e54c83, mut v_54: Tstd_Option_34f1e213, mut a4: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a3: Tstrata_kernel_expr_TypeEnv, mut a0: Tstrata_types_TenantSchema, mut v_52: Tstrata_types_TemplateId, mut v_55: Tstd_Option_28e54c83) -> Arc<Vec<Arc<String>>> {
let mut r_57: u8;
let mut r_59: u8;
let mut t_60: u8;
let mut r_62: Arc<Vec<Arc<String>>>;
let mut x_63: Arc<Vec<Arc<String>>>;
let mut r_66: Arc<Vec<Arc<String>>>;
let mut x_67: Arc<Vec<Arc<String>>>;
let mut r_70: Arc<Vec<Arc<String>>>;
let mut x_71: Arc<Vec<Arc<String>>>;
let mut t_72: Tstrata_kernel_definitions_ReferenceCheck;
let mut x_73: Arc<Vec<Arc<String>>>;
let mut r_76: Arc<Vec<Arc<String>>>;
let mut r_161: Arc<Vec<Arc<String>>>;
{ let __nm_s = v_53.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_57 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
r_57 = 1u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_54.clone();
match &*__nm_s.v {
__nm_Tstd_Option_34f1e213::C0 => {
r_59 = 0u8;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
r_59 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_60 = (((r_57) == (r_59)) as u8);
if (t_60) != 0 {
let mut t_61: Arc<String>;
t_61 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k03141995();
r_62 = { let mut __t = a4; let __v = t_61; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_62 = a4;
}
x_63 = r_62;
{ let __nm_s = v_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_66 = x_63;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_64: Tstrata_types_Expr;
let mut t_65: Arc<String>;
v_64 = __f0;
t_65 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k56931e66();
r_66 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_63, a1.clone(), t_65, v_64, a3.clone(), 0u8);
}
_ => {
__nm_trap();
}
}
}
x_67 = r_66;
{ let __nm_s = v_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34f1e213::C0 => {
r_70 = x_67;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
let mut v_68: Tstrata_types_SegmentId;
let mut t_69: Tstrata_kernel_definitions_ReferenceCheck;
v_68 = __f0;
t_69 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0.clone(), v_68);
r_70 = k_strata_kernel_definitions_report_85b650e6_u(t_69, a1.clone(), x_67);
}
_ => {
__nm_trap();
}
}
}
x_71 = r_70;
t_72 = k_strata_kernel_definitions_template_refer_4c76fdfb_u(a0, v_52);
x_73 = k_strata_kernel_definitions_report_85b650e6_u(t_72, a1.clone(), x_71);
{ let __nm_s = v_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_76 = x_73;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_74: Tstrata_types_Expr;
let mut t_75: Arc<String>;
v_74 = __f0;
t_75 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea();
r_76 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_73, a1, t_75, v_74, a3, 0u8);
}
_ => {
__nm_trap();
}
}
}
r_161 = r_76;
return r_161;
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_o2(mut v_86: Tstd_Map_ce0fae1e, mut a4: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a3: Tstrata_kernel_expr_TypeEnv) -> Arc<Vec<Arc<String>>> {
let mut t_87: Arc<Vec<Tstd_Tuple2_f8850f8a>>;
let mut t_88: Arc<Vec<Arc<String>>>;
let mut t_90: u64;
let mut t_91: u64;
let mut r_161: Arc<Vec<Arc<String>>>;
t_87 = k_std_map_entries_4149ab7c(v_86);
t_88 = a4;
t_90 = 0u64;
t_91 = (t_87.len() as u64);
'l_L_92: loop {
__nm_tick("strata.kernel.definitions.action_problems");
let mut t_89: Tstd_Tuple2_f8850f8a;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
if ((((t_90) >= (t_91)) as u8)) != 0 {
break 'l_L_92;
} else {
}
t_89 = t_87[__nm_ix(t_90)].clone();
t_93 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k75c188e2();
t_94 = __nm_cat(t_93, &*{t_89.f_0});
t_88 = k_strata_kernel_definitions_check_expr_f11bd369_u(t_88, a1.clone(), t_94, t_89.f_1, a3.clone(), 0u8);
t_90 = (t_90).wrapping_add(1u64);
}
r_161 = t_88;
return r_161;
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_o3(mut v_95: Tstrata_types_DurationMs, mut a4: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_96: Big;
let mut t_97: u64;
let mut t_98: u8;
let mut t_99: u64;
let mut t_100: u8;
let mut t_101: u8;
let mut r_103: Arc<Vec<Arc<String>>>;
let mut r_161: Arc<Vec<Arc<String>>>;
t_96 = Big::S(0i64);
if (((__nm_blt(t_96.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_96.clone())))) != 0 {
__nm_fail("strata.kernel.definitions.action_problems", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_97 = ((__nm_btos(t_96)) as u64);
t_98 = (((v_95.f_0.clone()) == (t_97)) as u8);
t_99 = k_strata_kernel_limits_MAX_WAIT_MS_426370d3(0u8);
t_100 = (((t_99) < (v_95.f_0)) as u8);
t_101 = ((t_98) | (t_100));
if (t_101) != 0 {
let mut t_102: Arc<String>;
t_102 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k747810ee();
r_103 = { let mut __t = a4; let __v = t_102; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_103 = a4;
}
r_161 = r_103;
return r_161;
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_o4(mut v_107: Tstd_Option_e247e6e2, mut v_108: Tstd_Option_28e54c83, mut a4: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a3: Tstrata_kernel_expr_TypeEnv, mut a0: Tstrata_types_TenantSchema, mut v_106: Tstrata_types_Expr) -> Arc<Vec<Arc<String>>> {
let mut r_132: Tstd_Tuple2_4f77ba47;
let mut t_133: Arc<String>;
let mut t_134: Tstrata_kernel_expr_TypeEnv;
let mut r_161: Arc<Vec<Arc<String>>>;
{ let __nm_s = v_107;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
let mut r_116: Tstd_Tuple2_4f77ba47;
{ let __nm_s = v_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
let mut t_111: Tstd_Map_32c06dab;
t_111 = k_std_map_empty_709d5aea();
r_116 = Tstd_Tuple2_4f77ba47 { f_0: t_111, f_1: a4 };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut t_113: Tstd_Map_32c06dab;
let mut t_114: Arc<String>;
let mut t_115: Arc<Vec<Arc<String>>>;
t_113 = k_std_map_empty_709d5aea();
t_114 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_kfc560dca();
t_115 = { let mut __t = a4; let __v = t_114; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
r_116 = Tstd_Tuple2_4f77ba47 { f_0: t_113, f_1: t_115 };
}
_ => {
__nm_trap();
}
}
}
r_132 = r_116;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_117: Tstrata_types_ObjectTypeId;
let mut r_131: Tstd_Tuple2_4f77ba47;
v_117 = __f0;
{ let __nm_s = v_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
let mut t_118: Tstd_Map_32c06dab;
let mut t_119: Arc<String>;
let mut t_120: Arc<Vec<Arc<String>>>;
t_118 = k_std_map_empty_709d5aea();
t_119 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_kfc560dca();
t_120 = { let mut __t = a4; let __v = t_119; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
r_131 = Tstd_Tuple2_4f77ba47 { f_0: t_118, f_1: t_120 };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_121: Tstrata_types_Expr;
let mut t_122: Arc<String>;
let mut x_123: Arc<Vec<Arc<String>>>;
let mut t_124: Tstd_Map_32c06dab;
let mut x_125: Tstd_Tuple2_bec4c5af;
let mut t_126: u8;
let mut r_130: Arc<Vec<Arc<String>>>;
v_121 = __f0;
t_122 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea();
x_123 = k_strata_kernel_definitions_check_expr_f11bd369_u(a4, a1.clone(), t_122, v_121, a3.clone(), 0u8);
t_124 = k_std_map_empty_709d5aea();
x_125 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0, v_117.clone(), t_124);
t_126 = ((x_125.f_1) ^ (1u8));
if (t_126) != 0 {
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
t_127 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_kff4c4022();
t_128 = __nm_cat(a1.clone(), &*{t_127});
t_129 = __nm_cat(t_128, &*{v_117.f_0});
r_130 = { let mut __t = x_123; let __v = t_129; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_130 = x_123;
}
r_131 = Tstd_Tuple2_4f77ba47 { f_0: x_125.f_0, f_1: r_130 };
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
t_133 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k4260cbad();
t_134 = Tstrata_kernel_expr_TypeEnv { f_0: r_132.f_0, f_1: a3.f_1, f_2: a3.f_2, f_3: a3.f_3 };
r_161 = k_strata_kernel_definitions_check_expr_f11bd369_u(r_132.f_1, a1, t_133, v_106, t_134, 1u8);
return r_161;
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_o5(mut a0: Tstrata_types_TenantSchema, mut v_135: Tstrata_types_SegmentId, mut a1: Arc<String>, mut a4: Arc<Vec<Arc<String>>>, mut v_136: u32) -> Arc<Vec<Arc<String>>> {
let mut t_138: Tstrata_kernel_definitions_ReferenceCheck;
let mut x_139: Arc<Vec<Arc<String>>>;
let mut t_140: Big;
let mut t_141: u32;
let mut t_142: u8;
let mut t_143: u32;
let mut t_144: u8;
let mut t_145: u8;
let mut r_147: Arc<Vec<Arc<String>>>;
let mut r_161: Arc<Vec<Arc<String>>>;
t_138 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0, v_135);
x_139 = k_strata_kernel_definitions_report_85b650e6_u(t_138, a1, a4);
t_140 = Big::S(0i64);
if (((__nm_blt(t_140.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_140.clone())))) != 0 {
__nm_fail("strata.kernel.definitions.action_problems", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_141 = ((__nm_btos(t_140)) as u32);
t_142 = (((v_136) == (t_141)) as u8);
t_143 = k_strata_kernel_limits_MAX_FAN_OUT_BATCH_5533b45b(0u8);
t_144 = (((v_136) > (t_143)) as u8);
t_145 = ((t_142) | (t_144));
if (t_145) != 0 {
let mut t_146: Arc<String>;
t_146 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_kee49761a();
r_147 = { let mut __t = x_139; let __v = t_146; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_147 = x_139;
}
r_161 = r_147;
return r_161;
}

pub fn k_strata_kernel_definitions_any_event_para_de22ebc2(mut a0: u8) -> Tstd_Set_284063f7 {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_definitions_any_event_para_de22ebc2_kbcde087a();
return k_std_set_of_array_7ceb5b19_u(t_0, t_1);
}

fn k_strata_kernel_definitions_any_event_para_de22ebc2_kbcde087a__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_5: Arc<Vec<Arc<String>>>;
let mut t_6: Arc<Vec<Arc<String>>>;
let mut t_7: Arc<Vec<Arc<String>>>;
let mut t_8: Arc<Vec<Arc<String>>>;
let mut t_9: Arc<Vec<Arc<String>>>;
let mut t_10: Arc<Vec<Arc<String>>>;
let mut t_11: Arc<Vec<Arc<String>>>;
let mut t_12: Arc<Vec<Arc<String>>>;
let mut t_13: Arc<Vec<Arc<String>>>;
let mut t_14: Arc<Vec<Arc<String>>>;
let mut t_15: Arc<Vec<Arc<String>>>;
let mut t_16: Arc<Vec<Arc<String>>>;
let mut t_17: Arc<Vec<Arc<String>>>;
let mut t_18: Arc<Vec<Arc<String>>>;
let mut t_19: Arc<Vec<Arc<String>>>;
let mut t_20: Arc<Vec<Arc<String>>>;
let mut t_21: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("seq")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("at")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("hop")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::new(String::from("transition")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::new(String::from("person")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::new(String::from("segment")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = Arc::new(String::from("reason")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = Arc::new(String::from("owner")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_9 = { let mut __t = t_8; let __v = Arc::new(String::from("unit")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_10 = { let mut __t = t_9; let __v = Arc::new(String::from("amount")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_11 = { let mut __t = t_10; let __v = Arc::new(String::from("balance")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_12 = { let mut __t = t_11; let __v = Arc::new(String::from("balance_before")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_13 = { let mut __t = t_12; let __v = Arc::new(String::from("entry_sequence")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_14 = { let mut __t = t_13; let __v = Arc::new(String::from("setting")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_15 = { let mut __t = t_14; let __v = Arc::new(String::from("level")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_16 = { let mut __t = t_15; let __v = Arc::new(String::from("subject")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_17 = { let mut __t = t_16; let __v = Arc::new(String::from("schedule")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_18 = { let mut __t = t_17; let __v = Arc::new(String::from("due_at")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_19 = { let mut __t = t_18; let __v = Arc::new(String::from("endpoint")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_20 = { let mut __t = t_19; let __v = Arc::new(String::from("event_id")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_21 = { let mut __t = t_20; let __v = Arc::new(String::from("body")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
return { let mut __t = t_21; let __v = Arc::new(String::from("kind")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_any_event_para_de22ebc2_kbcde087a() -> Arc<Vec<Arc<String>>> { __nm_konst(7918036484628202781u64, "k_strata_kernel_definitions_any_event_para_de22ebc2_kbcde087a", k_strata_kernel_definitions_any_event_para_de22ebc2_kbcde087a__nm_init) }

pub fn k_strata_kernel_definitions_automation_par_baa4ee02(mut a0: Tstrata_types_AutomationDef) -> Tstd_Set_284063f7 {
let mut t_0: Arc<Vec<Tstd_Tuple2_f4f1e80d>>;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Tstd_Set_284063f7;
let mut t_6: Arc<String>;
let mut t_7: Tstd_Set_284063f7;
let mut t_8: Arc<String>;
let mut t_9: Tstd_Set_284063f7;
let mut t_10: Arc<String>;
let mut t_11: Tstd_Set_284063f7;
let mut t_12: Arc<String>;
let mut t_13: Tstd_Set_284063f7;
let mut t_14: Tstd_Set_284063f7;
let mut t_16: u64;
let mut t_17: u64;
t_0 = k_std_map_entries_34121954(a0.f_5);
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_definitions_any_event_para_de22ebc2(0u8);
t_6 = k_strata_kernel_definitions_automation_par_baa4ee02_kc1650571();
t_7 = k_std_set_insert_9d1a40e7_u(t_4, t_5, t_6);
t_8 = k_strata_kernel_definitions_automation_par_baa4ee02_k933b2fca();
t_9 = k_std_set_insert_9d1a40e7_u(t_3, t_7, t_8);
t_10 = k_strata_kernel_definitions_automation_par_baa4ee02_k6bae66ab();
t_11 = k_std_set_insert_9d1a40e7_u(t_2, t_9, t_10);
t_12 = k_strata_kernel_definitions_automation_par_baa4ee02_k745c75f0();
t_13 = k_std_set_insert_9d1a40e7_u(t_1, t_11, t_12);
t_14 = t_13;
t_16 = 0u64;
t_17 = (t_0.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.definitions.automation_params");
let mut t_15: Tstd_Tuple2_f4f1e80d;
let mut t_19: Tstrata_types_AutomationStep;
let mut t_20: Arc<Vec<Arc<String>>>;
let mut t_21: Tstd_Set_284063f7;
let mut t_23: u64;
let mut t_24: u64;
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_0[__nm_ix(t_16)].clone();
t_19 = t_15.f_1.f_0;
t_20 = k_strata_kernel_definitions_step_outputs_074a3eea(t_19);
t_21 = t_14;
t_23 = 0u64;
t_24 = (t_20.len() as u64);
'l_L_25: loop {
__nm_tick("strata.kernel.definitions.automation_params");
let mut t_22: Arc<String>;
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = t_20[__nm_ix(t_23)].clone();
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_27 = t_15.f_0.f_0.clone();
t_28 = k_strata_kernel_definitions_automation_par_baa4ee02_kd6edfeb8();
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = __nm_cat(t_29, &*{t_22});
t_21 = k_std_set_insert_9d1a40e7_u(t_26, t_21, t_30);
t_23 = (t_23).wrapping_add(1u64);
}
t_14 = t_21;
t_16 = (t_16).wrapping_add(1u64);
}
return t_14;
}

fn k_strata_kernel_definitions_automation_par_baa4ee02_k6bae66ab__nm_init() -> Arc<String> {
return Arc::new(String::from("webhook_endpoint"));
}

pub fn k_strata_kernel_definitions_automation_par_baa4ee02_k6bae66ab() -> Arc<String> { __nm_konst(8203280277503223715u64, "k_strata_kernel_definitions_automation_par_baa4ee02_k6bae66ab", k_strata_kernel_definitions_automation_par_baa4ee02_k6bae66ab__nm_init) }

fn k_strata_kernel_definitions_automation_par_baa4ee02_k745c75f0__nm_init() -> Arc<String> {
return Arc::new(String::from("webhook_body"));
}

pub fn k_strata_kernel_definitions_automation_par_baa4ee02_k745c75f0() -> Arc<String> { __nm_konst(3086484374876434835u64, "k_strata_kernel_definitions_automation_par_baa4ee02_k745c75f0", k_strata_kernel_definitions_automation_par_baa4ee02_k745c75f0__nm_init) }

fn k_strata_kernel_definitions_automation_par_baa4ee02_k933b2fca__nm_init() -> Arc<String> {
return Arc::new(String::from("webhook_event"));
}

pub fn k_strata_kernel_definitions_automation_par_baa4ee02_k933b2fca() -> Arc<String> { __nm_konst(12579918884719741134u64, "k_strata_kernel_definitions_automation_par_baa4ee02_k933b2fca", k_strata_kernel_definitions_automation_par_baa4ee02_k933b2fca__nm_init) }

fn k_strata_kernel_definitions_automation_par_baa4ee02_kc1650571__nm_init() -> Arc<String> {
return Arc::new(String::from("member"));
}

pub fn k_strata_kernel_definitions_automation_par_baa4ee02_kc1650571() -> Arc<String> { __nm_konst(2714381895426633607u64, "k_strata_kernel_definitions_automation_par_baa4ee02_kc1650571", k_strata_kernel_definitions_automation_par_baa4ee02_kc1650571__nm_init) }

fn k_strata_kernel_definitions_automation_par_baa4ee02_kd6edfeb8__nm_init() -> Arc<String> {
return Arc::new(String::from("_"));
}

pub fn k_strata_kernel_definitions_automation_par_baa4ee02_kd6edfeb8() -> Arc<String> { __nm_konst(1710657696584777651u64, "k_strata_kernel_definitions_automation_par_baa4ee02_kd6edfeb8", k_strata_kernel_definitions_automation_par_baa4ee02_kd6edfeb8__nm_init) }

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Set_a4e5261e, mut a2: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_209: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_209 = a2;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
let mut v_0: Tstd_Map_2d8a65c3;
v_0 = __f0.clone();
r_209 = k_strata_kernel_definitions_automation_pro_12d527e1_u_o0(v_0, a2, a0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_209;
}

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k07e1ae14__nm_init() -> Arc<String> {
return Arc::new(String::from(": cannot be reached from the start step"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k07e1ae14() -> Arc<String> { __nm_konst(11591846962065459470u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k07e1ae14", k_strata_kernel_definitions_automation_pro_12d527e1_u_k07e1ae14__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k0b3848f2__nm_init() -> Arc<String> {
return Arc::new(String::from("run key"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k0b3848f2() -> Arc<String> { __nm_konst(5521112660681576538u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k0b3848f2", k_strata_kernel_definitions_automation_pro_12d527e1_u_k0b3848f2__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k4ff1077f__nm_init() -> Arc<String> {
return Arc::new(String::from(": a retry delay is longer than one day"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k4ff1077f() -> Arc<String> { __nm_konst(5211673158644901505u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k4ff1077f", k_strata_kernel_definitions_automation_pro_12d527e1_u_k4ff1077f__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k5b4ccea4__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown role "));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k5b4ccea4() -> Arc<String> { __nm_konst(13370140834879480038u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k5b4ccea4", k_strata_kernel_definitions_automation_pro_12d527e1_u_k5b4ccea4__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k71721238__nm_init() -> Arc<String> {
return Arc::new(String::from(": everyone already holds public"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k71721238() -> Arc<String> { __nm_konst(15161431363034401246u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k71721238", k_strata_kernel_definitions_automation_pro_12d527e1_u_k71721238__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k80324e57__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown step "));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k80324e57() -> Arc<String> { __nm_konst(15039294551273546053u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k80324e57", k_strata_kernel_definitions_automation_pro_12d527e1_u_k80324e57__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k969eb00b__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k969eb00b() -> Arc<String> { __nm_konst(13271896590073738032u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k969eb00b", k_strata_kernel_definitions_automation_pro_12d527e1_u_k969eb00b__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kca0024dd__nm_init() -> Arc<String> {
return Arc::new(String::from(": a wait or an approval has no attempt timeout"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kca0024dd() -> Arc<String> { __nm_konst(14484237505025968936u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_kca0024dd", k_strata_kernel_definitions_automation_pro_12d527e1_u_kca0024dd__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kcf40f01a__nm_init() -> Arc<String> {
return Arc::new(String::from(": the id is taken by a field workflow"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kcf40f01a() -> Arc<String> { __nm_konst(6217261366650920641u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_kcf40f01a", k_strata_kernel_definitions_automation_pro_12d527e1_u_kcf40f01a__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kd7c79da9__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown start step "));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kd7c79da9() -> Arc<String> { __nm_konst(8487954326715596500u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_kd7c79da9", k_strata_kernel_definitions_automation_pro_12d527e1_u_kd7c79da9__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kd94710b1__nm_init() -> Arc<String> {
return Arc::new(String::from(" steps is more than the maximum of "));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kd94710b1() -> Arc<String> { __nm_konst(18321535920231533074u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_kd94710b1", k_strata_kernel_definitions_automation_pro_12d527e1_u_kd94710b1__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ke1b3c806__nm_init() -> Arc<String> {
return Arc::new(String::from(": retry attempts outside 1 to 10"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ke1b3c806() -> Arc<String> { __nm_konst(1530687906335548016u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_ke1b3c806", k_strata_kernel_definitions_automation_pro_12d527e1_u_ke1b3c806__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ke4d31c09__nm_init() -> Arc<String> {
return Arc::new(String::from("automation "));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ke4d31c09() -> Arc<String> { __nm_konst(27220085093131219u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_ke4d31c09", k_strata_kernel_definitions_automation_pro_12d527e1_u_ke4d31c09__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ke6fac0ce__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ke6fac0ce() -> Arc<String> { __nm_konst(15931126330901977450u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_ke6fac0ce", k_strata_kernel_definitions_automation_pro_12d527e1_u_ke6fac0ce__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kead36a1b__nm_init() -> Arc<String> {
return Arc::new(String::from(": a timeout is from 1 ms to 15 minutes"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kead36a1b() -> Arc<String> { __nm_konst(17078261339285046932u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_kead36a1b", k_strata_kernel_definitions_automation_pro_12d527e1_u_kead36a1b__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ked1b2a9b__nm_init() -> Arc<String> {
return Arc::new(String::from(": the first retry delay is longer than the maximum delay"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ked1b2a9b() -> Arc<String> { __nm_konst(10231687320940301153u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_ked1b2a9b", k_strata_kernel_definitions_automation_pro_12d527e1_u_ked1b2a9b__nm_init) }

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_o0(mut v_0: Tstd_Map_2d8a65c3, mut a2: Arc<Vec<Arc<String>>>, mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Set_a4e5261e) -> Arc<Vec<Arc<String>>> {
let mut t_1: Arc<Vec<Tstrata_types_AutomationDef>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_4: u64;
let mut t_5: u64;
let mut r_209: Arc<Vec<Arc<String>>>;
t_1 = k_std_map_values_e7ba4442(v_0);
t_2 = a2;
t_4 = 0u64;
t_5 = (t_1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
let mut t_3: Tstrata_types_AutomationDef;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut x_9: Arc<String>;
let mut t_10: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
let mut t_11: u8;
let mut r_14: Arc<Vec<Arc<String>>>;
let mut x_15: Arc<Vec<Arc<String>>>;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: u8;
let mut r_29: Arc<Vec<Arc<String>>>;
let mut x_30: Arc<Vec<Arc<String>>>;
let mut t_31: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>;
let mut x_32: u8;
let mut t_33: u8;
let mut r_38: Arc<Vec<Arc<String>>>;
let mut x_39: Arc<Vec<Arc<String>>>;
let mut t_40: Tstd_Set_a4e5261e;
let mut t_41: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_42: Arc<Vec<Arc<String>>>;
let mut t_44: u64;
let mut t_45: u64;
let mut x_60: Arc<Vec<Arc<String>>>;
let mut t_61: Tstd_Map_32c06dab;
let mut t_62: Tstd_Set_284063f7;
let mut x_63: Tstrata_kernel_expr_TypeEnv;
let mut r_66: Arc<Vec<Arc<String>>>;
let mut x_67: Arc<Vec<Arc<String>>>;
let mut t_68: Arc<Vec<Tstd_Tuple2_f4f1e80d>>;
let mut t_69: Arc<Vec<Arc<String>>>;
let mut t_71: u64;
let mut t_72: u64;
let mut x_190: Arc<Vec<Arc<String>>>;
let mut r_207: Arc<Vec<Arc<String>>>;
let mut x_208: Arc<Vec<Arc<String>>>;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_1[__nm_ix(t_4)].clone();
t_7 = k_strata_kernel_definitions_automation_pro_12d527e1_u_ke4d31c09();
t_8 = t_3.f_0.f_0.clone();
x_9 = __nm_cat(t_7, &*{t_8});
t_10 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_11 = k_std_map_has_7cb01060_u(t_10, a0.f_7.clone(), t_3.f_0.clone());
if (t_11) != 0 {
r_14 = k_strata_kernel_definitions_automation_pro_12d527e1_u_o4(x_9.clone(), t_2);
} else {
r_14 = t_2;
}
x_15 = r_14;
t_16 = k_strata_kernel_limits_MAX_AUTOMATION_STEP_6aa34591(0u8);
t_17 = k_std_map_size_a1607198(t_3.f_5.clone());
t_18 = __nm_blt(t_16, t_17);
if (t_18) != 0 {
r_29 = k_strata_kernel_definitions_automation_pro_12d527e1_u_o5(x_9.clone(), t_3.clone(), x_15);
} else {
r_29 = x_15;
}
x_30 = r_29;
t_31 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
x_32 = k_std_map_has_03842140_u(t_31, t_3.f_5.clone(), t_3.f_4.clone());
t_33 = ((x_32) ^ (1u8));
if (t_33) != 0 {
r_38 = k_strata_kernel_definitions_automation_pro_12d527e1_u_o6(x_9.clone(), t_3.clone(), x_30);
} else {
r_38 = x_30;
}
x_39 = r_38;
t_40 = t_3.f_2.f_0.clone();
t_41 = k_std_set_elements_7ed4fff1(t_40);
t_42 = x_39;
t_44 = 0u64;
t_45 = (t_41.len() as u64);
'l_L_46: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
let mut t_43: Tstrata_types_RoleId;
let mut t_47: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_48: u8;
let mut t_49: u8;
let mut r_53: Arc<Vec<Arc<String>>>;
let mut x_54: Arc<Vec<Arc<String>>>;
let mut t_55: Tstrata_types_RoleId;
let mut t_56: u8;
let mut r_59: Arc<Vec<Arc<String>>>;
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
t_43 = t_41[__nm_ix(t_44)].clone();
t_47 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_48 = k_std_set_has_4580e789_u(t_47, a1.clone(), t_43.clone());
t_49 = ((t_48) ^ (1u8));
if (t_49) != 0 {
r_53 = k_strata_kernel_definitions_automation_pro_12d527e1_u_o7(x_9.clone(), t_43.clone(), t_42);
} else {
r_53 = t_42;
}
x_54 = r_53;
t_55 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_56 = k_strata_types_RoleId_eq_72a603d0_u(t_43, t_55);
if (t_56) != 0 {
r_59 = k_strata_kernel_definitions_automation_pro_12d527e1_u_o8(x_9.clone(), x_54);
} else {
r_59 = x_54;
}
t_42 = r_59;
t_44 = (t_44).wrapping_add(1u64);
}
x_60 = t_42;
t_61 = k_std_map_empty_709d5aea();
t_62 = k_strata_kernel_definitions_automation_par_baa4ee02(t_3.clone());
x_63 = Tstrata_kernel_expr_TypeEnv { f_0: t_61, f_1: t_62, f_2: a1.clone(), f_3: a0.f_1.clone() };
{ let __nm_s = t_3.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_66 = x_60;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_64: Tstrata_types_Expr;
let mut t_65: Arc<String>;
v_64 = __f0.clone();
t_65 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k0b3848f2();
r_66 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_60, x_9.clone(), t_65, v_64, x_63.clone(), 0u8);
}
_ => {
__nm_trap();
}
}
}
x_67 = r_66;
t_68 = k_std_map_entries_34121954(t_3.f_5.clone());
t_69 = x_67;
t_71 = 0u64;
t_72 = (t_68.len() as u64);
'l_L_73: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
let mut t_70: Tstd_Tuple2_f4f1e80d;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut x_77: Arc<String>;
let mut t_78: Arc<Vec<Tstrata_types_StepName>>;
let mut t_79: Arc<Vec<Arc<String>>>;
let mut t_81: u64;
let mut t_82: u64;
let mut x_91: Arc<Vec<Arc<String>>>;
let mut t_92: Tstd_Option_8bec8ae4;
let mut r_122: Arc<Vec<Arc<String>>>;
let mut x_123: Arc<Vec<Arc<String>>>;
let mut t_124: Tstd_Option_a74aeb0f;
let mut r_185: Arc<Vec<Arc<String>>>;
let mut x_186: Arc<Vec<Arc<String>>>;
let mut t_187: Tstrata_types_AutomationStep;
let mut x_188: Arc<Vec<Arc<String>>>;
let mut t_189: Tstrata_types_AutomationStep;
if ((((t_71) >= (t_72)) as u8)) != 0 {
break 'l_L_73;
} else {
}
t_70 = t_68[__nm_ix(t_71)].clone();
t_74 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k969eb00b();
t_75 = __nm_cat(x_9.clone(), &*{t_74});
t_76 = t_70.f_0.f_0.clone();
x_77 = __nm_cat(t_75, &*{t_76});
t_78 = k_strata_kernel_definitions_successors_6c8b892d(t_70.f_1.clone());
t_79 = t_69;
t_81 = 0u64;
t_82 = (t_78.len() as u64);
'l_L_83: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
let mut t_80: Tstrata_types_StepName;
let mut t_84: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>;
let mut t_85: u8;
let mut t_86: u8;
let mut r_90: Arc<Vec<Arc<String>>>;
if ((((t_81) >= (t_82)) as u8)) != 0 {
break 'l_L_83;
} else {
}
t_80 = t_78[__nm_ix(t_81)].clone();
t_84 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_85 = k_std_map_has_03842140_u(t_84, t_3.f_5.clone(), t_80.clone());
t_86 = ((t_85) ^ (1u8));
if (t_86) != 0 {
r_90 = k_strata_kernel_definitions_automation_pro_12d527e1_u_o9(x_77.clone(), t_80, t_79);
} else {
r_90 = t_79;
}
t_79 = r_90;
t_81 = (t_81).wrapping_add(1u64);
}
x_91 = t_79;
t_92 = t_70.f_1.f_2.clone();
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8bec8ae4::C0 => {
r_122 = x_91;
}
__nm_Tstd_Option_8bec8ae4::C1(__f0) => {
let mut v_93: Tstrata_types_StepRetry;
v_93 = __f0;
r_122 = k_strata_kernel_definitions_automation_pro_12d527e1_u_o1(v_93, x_77.clone(), x_91);
}
_ => {
__nm_trap();
}
}
}
x_123 = r_122;
t_124 = t_70.f_1.f_3.clone();
{ let __nm_s = t_124;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_185 = x_123;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
let mut v_125: Tstrata_types_DurationMs;
v_125 = __f0;
r_185 = k_strata_kernel_definitions_automation_pro_12d527e1_u_o2(t_70.clone(), x_77.clone(), x_123, v_125);
}
_ => {
__nm_trap();
}
}
}
x_186 = r_185;
t_187 = t_70.f_1.f_0.clone();
x_188 = k_strata_kernel_definitions_action_problem_2aef0e8b_u(a0.clone(), x_77.clone(), t_187, x_63.clone(), x_186);
t_189 = t_70.f_1.f_0;
t_69 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u(a0.clone(), t_3.clone(), x_77, t_189, x_63.clone(), x_188);
t_71 = (t_71).wrapping_add(1u64);
}
x_190 = t_69;
if (x_32) != 0 {
r_207 = k_strata_kernel_definitions_automation_pro_12d527e1_u_o3(t_3, x_190, x_9);
} else {
r_207 = x_190;
}
x_208 = r_207;
t_2 = x_208;
t_4 = (t_4).wrapping_add(1u64);
}
r_209 = t_2;
return r_209;
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_o1(mut v_93: Tstrata_types_StepRetry, mut x_77: Arc<String>, mut x_91: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_94: Big;
let mut t_95: u32;
let mut t_96: u8;
let mut t_97: u32;
let mut t_98: u8;
let mut t_99: u8;
let mut r_102: Arc<Vec<Arc<String>>>;
let mut x_103: Arc<Vec<Arc<String>>>;
let mut r_106: u8;
let mut r_109: u8;
let mut t_110: u8;
let mut r_113: Arc<Vec<Arc<String>>>;
let mut x_114: Arc<Vec<Arc<String>>>;
let mut r_118: u8;
let mut r_121: Arc<Vec<Arc<String>>>;
let mut r_122: Arc<Vec<Arc<String>>>;
t_94 = Big::S(0i64);
if (((__nm_blt(t_94.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_94.clone())))) != 0 {
__nm_fail("strata.kernel.definitions.automation_problems", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_95 = ((__nm_btos(t_94)) as u32);
t_96 = (((v_93.f_0.clone()) == (t_95)) as u8);
t_97 = k_strata_kernel_limits_MAX_STEP_ATTEMPTS_43a21dcc(0u8);
t_98 = (((v_93.f_0) > (t_97)) as u8);
t_99 = ((t_96) | (t_98));
if (t_99) != 0 {
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
t_100 = k_strata_kernel_definitions_automation_pro_12d527e1_u_ke1b3c806();
t_101 = __nm_cat(x_77.clone(), &*{t_100});
r_102 = { let mut __t = x_91; let __v = t_101; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_102 = x_91;
}
x_103 = r_102;
{ let __nm_s = v_93.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_106 = 0u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
let mut v_104: Tstrata_types_DurationMs;
let mut t_105: u64;
v_104 = __f0.clone();
t_105 = k_strata_kernel_limits_MAX_STEP_DELAY_MS_5296e9fc(0u8);
r_106 = (((t_105) < (v_104.f_0)) as u8);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_93.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_109 = 0u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
let mut v_107: Tstrata_types_DurationMs;
let mut t_108: u64;
v_107 = __f0.clone();
t_108 = k_strata_kernel_limits_MAX_STEP_DELAY_MS_5296e9fc(0u8);
r_109 = (((t_108) < (v_107.f_0)) as u8);
}
_ => {
__nm_trap();
}
}
}
t_110 = ((r_106) | (r_109));
if (t_110) != 0 {
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
t_111 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k4ff1077f();
t_112 = __nm_cat(x_77.clone(), &*{t_111});
r_113 = { let mut __t = x_103; let __v = t_112; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_113 = x_103;
}
x_114 = r_113;
{ let __nm_s = v_93.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_118 = 0u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
let mut v_115: Tstrata_types_DurationMs;
let mut r_117: u8;
v_115 = __f0;
{ let __nm_s = v_93.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_117 = 0u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
let mut v_116: Tstrata_types_DurationMs;
v_116 = __f0;
r_117 = (((v_116.f_0) < (v_115.f_0)) as u8);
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
if (r_118) != 0 {
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
t_119 = k_strata_kernel_definitions_automation_pro_12d527e1_u_ked1b2a9b();
t_120 = __nm_cat(x_77, &*{t_119});
r_121 = { let mut __t = x_114; let __v = t_120; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_121 = x_114;
}
r_122 = r_121;
return r_122;
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_o2(mut t_70: Tstd_Tuple2_f4f1e80d, mut x_77: Arc<String>, mut x_123: Arc<Vec<Arc<String>>>, mut v_125: Tstrata_types_DurationMs) -> Arc<Vec<Arc<String>>> {
let mut t_126: Tstrata_types_AutomationStep;
let mut r_172: u8;
let mut r_184: Arc<Vec<Arc<String>>>;
let mut r_185: Arc<Vec<Arc<String>>>;
t_126 = t_70.f_1.f_0;
{ let __nm_s = t_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
r_172 = 1u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
r_172 = 1u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
r_172 = 1u8;
}
_ => {
r_172 = 0u8;
}
}
}
if (r_172) != 0 {
let mut t_173: Arc<String>;
let mut t_174: Arc<String>;
t_173 = k_strata_kernel_definitions_automation_pro_12d527e1_u_kca0024dd();
t_174 = __nm_cat(x_77, &*{t_173});
r_184 = { let mut __t = x_123; let __v = t_174; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
let mut t_175: Big;
let mut t_176: u64;
let mut t_177: u8;
let mut t_178: u64;
let mut t_179: u8;
let mut t_180: u8;
let mut r_183: Arc<Vec<Arc<String>>>;
t_175 = Big::S(0i64);
if (((__nm_blt(t_175.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_175.clone())))) != 0 {
__nm_fail("strata.kernel.definitions.automation_problems", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_176 = ((__nm_btos(t_175)) as u64);
t_177 = (((v_125.f_0.clone()) == (t_176)) as u8);
t_178 = k_strata_kernel_limits_MAX_STEP_TIMEOUT_MS_011e3d9e(0u8);
t_179 = (((t_178) < (v_125.f_0)) as u8);
t_180 = ((t_177) | (t_179));
if (t_180) != 0 {
let mut t_181: Arc<String>;
let mut t_182: Arc<String>;
t_181 = k_strata_kernel_definitions_automation_pro_12d527e1_u_kead36a1b();
t_182 = __nm_cat(x_77, &*{t_181});
r_183 = { let mut __t = x_123; let __v = t_182; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_183 = x_123;
}
r_184 = r_183;
}
r_185 = r_184;
return r_185;
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_o3(mut t_3: Tstrata_types_AutomationDef, mut x_190: Arc<Vec<Arc<String>>>, mut x_9: Arc<String>) -> Arc<Vec<Arc<String>>> {
let mut x_191: Tstd_Set_1f9950f9;
let mut t_192: Arc<Vec<Tstrata_types_StepName>>;
let mut t_193: Arc<Vec<Arc<String>>>;
let mut t_195: u64;
let mut t_196: u64;
let mut r_207: Arc<Vec<Arc<String>>>;
x_191 = k_strata_kernel_definitions_reachable_57415fd5(t_3.clone());
t_192 = k_std_map_keys_53488080(t_3.f_5);
t_193 = x_190;
t_195 = 0u64;
t_196 = (t_192.len() as u64);
'l_L_197: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
let mut t_194: Tstrata_types_StepName;
let mut t_198: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>;
let mut t_199: u8;
let mut t_200: u8;
let mut r_206: Arc<Vec<Arc<String>>>;
if ((((t_195) >= (t_196)) as u8)) != 0 {
break 'l_L_197;
} else {
}
t_194 = t_192[__nm_ix(t_195)].clone();
t_198 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_199 = k_std_set_has_e2a6fbc2_u(t_198, x_191.clone(), t_194.clone());
t_200 = ((t_199) ^ (1u8));
if (t_200) != 0 {
let mut t_201: Arc<String>;
let mut t_202: Arc<String>;
let mut t_203: Arc<String>;
let mut t_204: Arc<String>;
let mut t_205: Arc<String>;
t_201 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k969eb00b();
t_202 = __nm_cat(x_9.clone(), &*{t_201});
t_203 = __nm_cat(t_202, &*{t_194.f_0});
t_204 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k07e1ae14();
t_205 = __nm_cat(t_203, &*{t_204});
r_206 = { let mut __t = t_193; let __v = t_205; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_206 = t_193;
}
t_193 = r_206;
t_195 = (t_195).wrapping_add(1u64);
}
r_207 = t_193;
return r_207;
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_o4(mut x_9: Arc<String>, mut t_2: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut r_14: Arc<Vec<Arc<String>>>;
t_12 = k_strata_kernel_definitions_automation_pro_12d527e1_u_kcf40f01a();
t_13 = __nm_cat(x_9, &*{t_12});
r_14 = { let mut __t = t_2; let __v = t_13; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
return r_14;
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_o5(mut x_9: Arc<String>, mut t_3: Tstrata_types_AutomationDef, mut x_15: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Big;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Big;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut r_29: Arc<Vec<Arc<String>>>;
t_19 = k_strata_kernel_definitions_automation_pro_12d527e1_u_ke6fac0ce();
t_20 = __nm_cat(x_9, &*{t_19});
t_21 = k_std_map_size_a1607198(t_3.f_5);
t_22 = __nm_bdec(t_21);
t_23 = __nm_cat(t_20, &*{t_22});
t_24 = k_strata_kernel_definitions_automation_pro_12d527e1_u_kd94710b1();
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = k_strata_kernel_limits_MAX_AUTOMATION_STEP_6aa34591(0u8);
t_27 = __nm_bdec(t_26);
t_28 = __nm_cat(t_25, &*{t_27});
r_29 = { let mut __t = x_15; let __v = t_28; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
return r_29;
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_o6(mut x_9: Arc<String>, mut t_3: Tstrata_types_AutomationDef, mut x_30: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut r_38: Arc<Vec<Arc<String>>>;
t_34 = k_strata_kernel_definitions_automation_pro_12d527e1_u_kd7c79da9();
t_35 = __nm_cat(x_9, &*{t_34});
t_36 = t_3.f_4.f_0;
t_37 = __nm_cat(t_35, &*{t_36});
r_38 = { let mut __t = x_30; let __v = t_37; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
return r_38;
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_o7(mut x_9: Arc<String>, mut t_43: Tstrata_types_RoleId, mut t_42: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut r_53: Arc<Vec<Arc<String>>>;
t_50 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k5b4ccea4();
t_51 = __nm_cat(x_9, &*{t_50});
t_52 = __nm_cat(t_51, &*{t_43.f_0});
r_53 = { let mut __t = t_42; let __v = t_52; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
return r_53;
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_o8(mut x_9: Arc<String>, mut x_54: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut r_59: Arc<Vec<Arc<String>>>;
t_57 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k71721238();
t_58 = __nm_cat(x_9, &*{t_57});
r_59 = { let mut __t = x_54; let __v = t_58; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
return r_59;
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_o9(mut x_77: Arc<String>, mut t_80: Tstrata_types_StepName, mut t_79: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut r_90: Arc<Vec<Arc<String>>>;
t_87 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k80324e57();
t_88 = __nm_cat(x_77, &*{t_87});
t_89 = __nm_cat(t_88, &*{t_80.f_0});
r_90 = { let mut __t = t_79; let __v = t_89; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
return r_90;
}

pub fn k_strata_kernel_definitions_capability_ref_7266ebaf_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_0: u8;
let mut t_1: u8;
let mut r_2: u8;
let mut x_3: u8;
let mut t_4: u8;
let mut r_7: Tstd_Option_ac72a09a;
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
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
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

pub fn k_strata_kernel_definitions_check_expr_f11bd369_u(mut a0: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a2: Arc<String>, mut a3: Tstrata_types_Expr, mut a4: Tstrata_kernel_expr_TypeEnv, mut a5: u8) -> Arc<Vec<Arc<String>>> {
let mut t_0: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv;
let mut x_1: Tstrata_types_Result_5281cd8e;
let mut r_61: Arc<Vec<Arc<String>>>;
t_0 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(a4);
x_1 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(a3, t_0);
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_2: Tstrata_types_Shape;
let mut r_53: Arc<Vec<Arc<String>>>;
v_2 = __f0;
{ let __nm_s = v_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Shape::C0 => {
r_53 = a0;
}
__nm_Tstrata_types_Shape::C6 => {
r_53 = a0;
}
_ => {
let mut r_12: Arc<Vec<Arc<String>>>;
if (a5) != 0 {
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
t_3 = k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91();
t_4 = __nm_cat(a1, &*{t_3});
t_5 = __nm_cat(t_4, &*{a2});
t_6 = k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac();
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = k_strata_kernel_debug_types_Shape_d236c0b5(v_2);
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5();
t_11 = __nm_cat(t_9, &*{t_10});
r_12 = { let mut __t = a0; let __v = t_11; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
} else {
r_12 = a0;
}
r_53 = r_12;
}
}
}
r_61 = r_53;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
v_54 = __f0;
t_55 = k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91();
t_56 = __nm_cat(a1, &*{t_55});
t_57 = __nm_cat(t_56, &*{a2});
t_58 = k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91();
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = __nm_cat(t_59, &*{v_54});
r_61 = { let mut __t = a0; let __v = t_60; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_61;
}

fn k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5__nm_init() -> Arc<String> {
return Arc::new(String::from(", not a truth value"));
}

pub fn k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5() -> Arc<String> { __nm_konst(17366099994904520935u64, "k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5", k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5__nm_init) }

fn k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91() -> Arc<String> { __nm_konst(18325328449091558480u64, "k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91", k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91__nm_init) }

fn k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac__nm_init() -> Arc<String> {
return Arc::new(String::from(" is "));
}

pub fn k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac() -> Arc<String> { __nm_konst(9441466152090977713u64, "k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac", k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac__nm_init) }

pub fn k_strata_kernel_definitions_event_params_5bae2f93(mut a0: Tstrata_types_TriggerEvent) -> Tstd_Set_284063f7 {
let mut r_51: Tstd_Set_284063f7;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Arc<Vec<Arc<String>>>;
let mut t_9: Arc<Vec<Arc<String>>>;
let mut t_10: Arc<Vec<Arc<String>>>;
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_9 = k_strata_kernel_definitions_event_params_5bae2f93_k609ca1c1();
t_10 = k_std_array_concat_2da9cacc_u(t_8, t_9);
r_51 = k_std_set_of_array_7ceb5b19_u(t_7, t_10);
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_18: Arc<Vec<Arc<String>>>;
let mut t_19: Arc<Vec<Arc<String>>>;
let mut t_20: Arc<Vec<Arc<String>>>;
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_18 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_19 = k_strata_kernel_definitions_event_params_5bae2f93_k3709a5d5();
t_20 = k_std_array_concat_2da9cacc_u(t_18, t_19);
r_51 = k_std_set_of_array_7ceb5b19_u(t_17, t_20);
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_23: Arc<Vec<Arc<String>>>;
let mut t_24: Arc<Vec<Arc<String>>>;
let mut t_25: Arc<Vec<Arc<String>>>;
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_24 = k_strata_kernel_definitions_event_params_5bae2f93_k3709a5d5();
t_25 = k_std_array_concat_2da9cacc_u(t_23, t_24);
r_51 = k_std_set_of_array_7ceb5b19_u(t_22, t_25);
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_28: Arc<Vec<Arc<String>>>;
let mut t_29: Arc<Vec<Arc<String>>>;
let mut t_30: Arc<Vec<Arc<String>>>;
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_29 = k_strata_kernel_definitions_event_params_5bae2f93_k722deaaf();
t_30 = k_std_array_concat_2da9cacc_u(t_28, t_29);
r_51 = k_std_set_of_array_7ceb5b19_u(t_27, t_30);
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_33: Arc<Vec<Arc<String>>>;
let mut t_34: Arc<Vec<Arc<String>>>;
let mut t_35: Arc<Vec<Arc<String>>>;
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_33 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_34 = k_strata_kernel_definitions_event_params_5bae2f93_k64e78d46();
t_35 = k_std_array_concat_2da9cacc_u(t_33, t_34);
r_51 = k_std_set_of_array_7ceb5b19_u(t_32, t_35);
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
let mut t_37: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_38: Arc<Vec<Arc<String>>>;
let mut t_39: Arc<Vec<Arc<String>>>;
let mut t_40: Arc<Vec<Arc<String>>>;
t_37 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_39 = k_strata_kernel_definitions_event_params_5bae2f93_k6765fa77();
t_40 = k_std_array_concat_2da9cacc_u(t_38, t_39);
r_51 = k_std_set_of_array_7ceb5b19_u(t_37, t_40);
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
let mut t_42: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_43: Arc<Vec<Arc<String>>>;
let mut t_44: Arc<Vec<Arc<String>>>;
let mut t_45: Arc<Vec<Arc<String>>>;
t_42 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_43 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_44 = k_strata_kernel_definitions_event_params_5bae2f93_k27b9be5c();
t_45 = k_std_array_concat_2da9cacc_u(t_43, t_44);
r_51 = k_std_set_of_array_7ceb5b19_u(t_42, t_45);
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
let mut t_47: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_48: Arc<Vec<Arc<String>>>;
let mut t_49: Arc<Vec<Arc<String>>>;
let mut t_50: Arc<Vec<Arc<String>>>;
t_47 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_48 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_49 = k_strata_kernel_definitions_event_params_5bae2f93_kee29c55b();
t_50 = k_std_array_concat_2da9cacc_u(t_48, t_49);
r_51 = k_std_set_of_array_7ceb5b19_u(t_47, t_50);
}
_ => {
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_3 = k_strata_kernel_definitions_event_params_5bae2f93_kbaf64d0e();
t_4 = k_std_array_concat_2da9cacc_u(t_2, t_3);
r_51 = k_std_set_of_array_7ceb5b19_u(t_1, t_4);
}
}
}
return r_51;
}

fn k_strata_kernel_definitions_event_params_5bae2f93_k27b9be5c__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("endpoint")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("event_id")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("body")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_k27b9be5c() -> Arc<Vec<Arc<String>>> { __nm_konst(3111823293230065295u64, "k_strata_kernel_definitions_event_params_5bae2f93_k27b9be5c", k_strata_kernel_definitions_event_params_5bae2f93_k27b9be5c__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_k3709a5d5__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("person")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("segment")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("reason")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_k3709a5d5() -> Arc<Vec<Arc<String>>> { __nm_konst(4466104605429622978u64, "k_strata_kernel_definitions_event_params_5bae2f93_k3709a5d5", k_strata_kernel_definitions_event_params_5bae2f93_k3709a5d5__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_k609ca1c1__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("transition")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_k609ca1c1() -> Arc<Vec<Arc<String>>> { __nm_konst(2977206287377952170u64, "k_strata_kernel_definitions_event_params_5bae2f93_k609ca1c1", k_strata_kernel_definitions_event_params_5bae2f93_k609ca1c1__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_k64e78d46__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("setting")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("level")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("subject")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_k64e78d46() -> Arc<Vec<Arc<String>>> { __nm_konst(7243319603721636926u64, "k_strata_kernel_definitions_event_params_5bae2f93_k64e78d46", k_strata_kernel_definitions_event_params_5bae2f93_k64e78d46__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_k6765fa77__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("schedule")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("due_at")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_k6765fa77() -> Arc<Vec<Arc<String>>> { __nm_konst(9432814171250083386u64, "k_strata_kernel_definitions_event_params_5bae2f93_k6765fa77", k_strata_kernel_definitions_event_params_5bae2f93_k6765fa77__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_k722deaaf__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_5: Arc<Vec<Arc<String>>>;
let mut t_6: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("owner")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("unit")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("amount")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::new(String::from("balance")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::new(String::from("balance_before")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::new(String::from("entry_sequence")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
return { let mut __t = t_6; let __v = Arc::new(String::from("reason")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_k722deaaf() -> Arc<Vec<Arc<String>>> { __nm_konst(14352703543492719326u64, "k_strata_kernel_definitions_event_params_5bae2f93_k722deaaf", k_strata_kernel_definitions_event_params_5bae2f93_k722deaaf__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_kbaf64d0e__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_kbaf64d0e() -> Arc<Vec<Arc<String>>> { __nm_konst(15398226146435058289u64, "k_strata_kernel_definitions_event_params_5bae2f93_kbaf64d0e", k_strata_kernel_definitions_event_params_5bae2f93_kbaf64d0e__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_kee29c55b__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("kind")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_kee29c55b() -> Arc<Vec<Arc<String>>> { __nm_konst(2362251082595022076u64, "k_strata_kernel_definitions_event_params_5bae2f93_kee29c55b", k_strata_kernel_definitions_event_params_5bae2f93_kee29c55b__nm_init) }

pub fn k_strata_kernel_definitions_event_referenc_a2a1bcfd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TriggerEvent, mut a2: Arc<String>, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_21: Arc<Vec<Arc<String>>>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
let mut v_4: Tstrata_types_SegmentId;
let mut t_5: Tstrata_kernel_definitions_ReferenceCheck;
v_4 = __f0;
t_5 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0, v_4);
r_21 = k_strata_kernel_definitions_report_85b650e6_u(t_5, a2, a3);
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
let mut v_6: Tstrata_types_SegmentId;
let mut t_7: Tstrata_kernel_definitions_ReferenceCheck;
v_6 = __f0;
t_7 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0, v_6);
r_21 = k_strata_kernel_definitions_report_85b650e6_u(t_7, a2, a3);
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
let mut v_8: Tstrata_types_LedgerUnit;
let mut t_9: Tstrata_kernel_definitions_ReferenceCheck;
v_8 = __f0;
t_9 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u(a0, v_8);
r_21 = k_strata_kernel_definitions_report_85b650e6_u(t_9, a2, a3);
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
let mut v_10: Tstrata_types_SettingId;
let mut t_11: Tstd_Option_ac72a09a;
let mut r_16: Arc<Vec<Arc<String>>>;
v_10 = __f0;
t_11 = k_strata_kernel_definitions_setting_refere_52ff3485_u(a0, v_10);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_16 = a3;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
v_12 = __f0;
t_13 = k_strata_kernel_definitions_event_referenc_a2a1bcfd_u_k97788f8a();
t_14 = __nm_cat(a2, &*{t_13});
t_15 = __nm_cat(t_14, &*{v_12});
r_16 = { let mut __t = a3; let __v = t_15; __nm_push("strata.kernel.definitions.event_reference_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_16;
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
let mut v_17: Tstrata_types_ScheduleId;
let mut t_18: Tstrata_kernel_definitions_ReferenceCheck;
v_17 = __f0;
t_18 = k_strata_kernel_definitions_schedule_refer_46dec1a6_u(a0, v_17);
r_21 = k_strata_kernel_definitions_report_85b650e6_u(t_18, a2, a3);
}
_ => {
r_21 = a3;
}
}
}
return r_21;
}

fn k_strata_kernel_definitions_event_referenc_a2a1bcfd_u_k97788f8a__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_event_referenc_a2a1bcfd_u_k97788f8a() -> Arc<String> { __nm_konst(1351129102250362872u64, "k_strata_kernel_definitions_event_referenc_a2a1bcfd_u_k97788f8a", k_strata_kernel_definitions_event_referenc_a2a1bcfd_u_k97788f8a__nm_init) }

pub fn k_strata_kernel_definitions_expr_nodes_9ca76adc(mut a0: Tstrata_types_Expr) -> Big {
let mut r_119: Big;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_8: Tstrata_types_Expr;
let mut t_9: Big;
let mut t_10: Big;
v_8 = __f0;
t_9 = Big::S(1i64);
t_10 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_8);
r_119 = __nm_badd(t_9, t_10);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_11: Arc<Vec<Tstrata_types_Expr>>;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: Big;
let mut t_16: u64;
let mut t_17: u64;
v_11 = __f0;
t_12 = Big::S(1i64);
t_13 = Big::S(0i64);
t_14 = t_13;
t_16 = 0u64;
t_17 = (v_11.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.definitions.expr_nodes");
let mut t_15: Tstrata_types_Expr;
let mut t_19: Big;
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = v_11[__nm_ix(t_16)].clone();
t_19 = k_strata_kernel_definitions_expr_nodes_9ca76adc(t_15);
t_14 = __nm_badd(t_14, t_19);
t_16 = (t_16).wrapping_add(1u64);
}
r_119 = __nm_badd(t_12, t_14);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_20: Arc<Vec<Tstrata_types_Expr>>;
let mut t_21: Big;
let mut t_22: Big;
let mut t_23: Big;
let mut t_25: u64;
let mut t_26: u64;
v_20 = __f0;
t_21 = Big::S(1i64);
t_22 = Big::S(0i64);
t_23 = t_22;
t_25 = 0u64;
t_26 = (v_20.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.definitions.expr_nodes");
let mut t_24: Tstrata_types_Expr;
let mut t_28: Big;
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = v_20[__nm_ix(t_25)].clone();
t_28 = k_strata_kernel_definitions_expr_nodes_9ca76adc(t_24);
t_23 = __nm_badd(t_23, t_28);
t_25 = (t_25).wrapping_add(1u64);
}
r_119 = __nm_badd(t_21, t_23);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_30: Tstrata_types_Expr;
let mut v_31: Tstrata_types_Expr;
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: Big;
v_30 = __f1;
v_31 = __f2;
t_32 = Big::S(1i64);
t_33 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_30);
t_34 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_31);
t_35 = __nm_badd(t_33, t_34);
r_119 = __nm_badd(t_32, t_35);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_36: Tstrata_types_Expr;
let mut v_37: Tstrata_types_Expr;
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: Big;
let mut t_41: Big;
v_36 = __f0;
v_37 = __f1;
t_38 = Big::S(1i64);
t_39 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_36);
t_40 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_37);
t_41 = __nm_badd(t_39, t_40);
r_119 = __nm_badd(t_38, t_41);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_42: Tstrata_types_Expr;
let mut t_43: Big;
let mut t_44: Big;
v_42 = __f0;
t_43 = Big::S(1i64);
t_44 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_42);
r_119 = __nm_badd(t_43, t_44);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_45: Tstrata_types_Expr;
let mut t_46: Big;
let mut t_47: Big;
v_45 = __f0;
t_46 = Big::S(1i64);
t_47 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_45);
r_119 = __nm_badd(t_46, t_47);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_48: Tstrata_types_Expr;
let mut t_49: Big;
let mut t_50: Big;
v_48 = __f0;
t_49 = Big::S(1i64);
t_50 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_48);
r_119 = __nm_badd(t_49, t_50);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_51: Tstrata_types_Expr;
let mut v_52: Tstrata_types_Expr;
let mut t_53: Big;
let mut t_54: Big;
let mut t_55: Big;
let mut t_56: Big;
v_51 = __f0;
v_52 = __f1;
t_53 = Big::S(1i64);
t_54 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_51);
t_55 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_52);
t_56 = __nm_badd(t_54, t_55);
r_119 = __nm_badd(t_53, t_56);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_57: Tstrata_types_Expr;
let mut v_58: Tstrata_types_Expr;
let mut t_59: Big;
let mut t_60: Big;
let mut t_61: Big;
let mut t_62: Big;
v_57 = __f0;
v_58 = __f1;
t_59 = Big::S(1i64);
t_60 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_57);
t_61 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_58);
t_62 = __nm_badd(t_60, t_61);
r_119 = __nm_badd(t_59, t_62);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_63: Tstrata_types_Expr;
let mut t_64: Big;
let mut t_65: Big;
v_63 = __f0;
t_64 = Big::S(1i64);
t_65 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_63);
r_119 = __nm_badd(t_64, t_65);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_66: Tstrata_types_Expr;
let mut t_67: Big;
let mut t_68: Big;
v_66 = __f0;
t_67 = Big::S(1i64);
t_68 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_66);
r_119 = __nm_badd(t_67, t_68);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_69: Tstrata_types_Expr;
let mut t_70: Big;
let mut t_71: Big;
v_69 = __f0;
t_70 = Big::S(1i64);
t_71 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_69);
r_119 = __nm_badd(t_70, t_71);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_72: Tstrata_types_Expr;
let mut v_73: Tstrata_types_Expr;
let mut v_74: Tstrata_types_Expr;
let mut v_75: Tstrata_types_Expr;
let mut t_76: Big;
let mut t_77: Big;
let mut t_78: Big;
let mut t_79: Big;
let mut t_80: Big;
let mut t_81: Big;
let mut t_82: Big;
let mut t_83: Big;
v_72 = __f0;
v_73 = __f1;
v_74 = __f2;
v_75 = __f3;
t_76 = Big::S(1i64);
t_77 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_72);
t_78 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_73);
t_79 = __nm_badd(t_77, t_78);
t_80 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_74);
t_81 = __nm_badd(t_79, t_80);
t_82 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_75);
t_83 = __nm_badd(t_81, t_82);
r_119 = __nm_badd(t_76, t_83);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_84: Tstrata_types_Expr;
let mut v_85: Tstrata_types_Expr;
let mut v_86: Tstrata_types_Expr;
let mut t_87: Big;
let mut t_88: Big;
let mut t_89: Big;
let mut t_90: Big;
let mut t_91: Big;
let mut t_92: Big;
v_84 = __f0;
v_85 = __f1;
v_86 = __f2;
t_87 = Big::S(1i64);
t_88 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_84);
t_89 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_85);
t_90 = __nm_badd(t_88, t_89);
t_91 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_86);
t_92 = __nm_badd(t_90, t_91);
r_119 = __nm_badd(t_87, t_92);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_94: Tstrata_types_Expr;
let mut v_95: Tstrata_types_Expr;
let mut t_96: Big;
let mut t_97: Big;
let mut t_98: Big;
let mut t_99: Big;
v_94 = __f1;
v_95 = __f2;
t_96 = Big::S(1i64);
t_97 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_94);
t_98 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_95);
t_99 = __nm_badd(t_97, t_98);
r_119 = __nm_badd(t_96, t_99);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_100: Tstrata_types_Expr;
let mut v_101: Tstrata_types_Expr;
let mut t_102: Big;
let mut t_103: Big;
let mut t_104: Big;
let mut t_105: Big;
v_100 = __f0;
v_101 = __f1;
t_102 = Big::S(1i64);
t_103 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_100);
t_104 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_101);
t_105 = __nm_badd(t_103, t_104);
r_119 = __nm_badd(t_102, t_105);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_107: Tstrata_types_Expr;
let mut t_108: Big;
let mut t_109: Big;
v_107 = __f1;
t_108 = Big::S(1i64);
t_109 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_107);
r_119 = __nm_badd(t_108, t_109);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_110: Tstrata_types_Expr;
let mut v_111: Tstrata_types_Expr;
let mut t_112: Big;
let mut t_113: Big;
let mut t_114: Big;
let mut t_115: Big;
v_110 = __f0;
v_111 = __f1;
t_112 = Big::S(1i64);
t_113 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_110);
t_114 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_111);
t_115 = __nm_badd(t_113, t_114);
r_119 = __nm_badd(t_112, t_115);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_116: Tstrata_types_Expr;
let mut t_117: Big;
let mut t_118: Big;
v_116 = __f0;
t_117 = Big::S(1i64);
t_118 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_116);
r_119 = __nm_badd(t_117, t_118);
}
_ => {
r_119 = Big::S(1i64);
}
}
}
return r_119;
}

pub fn k_strata_kernel_definitions_find_problems_47705862_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_Expr, mut a4: Arc<String>, mut a5: Tstd_Set_284063f7, mut a6: Tstd_Set_a4e5261e, mut a7: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_c840c1c2;
let mut r_31: Arc<Vec<Arc<String>>>;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1.clone(), a2.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
t_2 = k_strata_kernel_definitions_find_problems_47705862_u_kd7de6e2c();
t_3 = __nm_cat(t_2, &*{a2.f_0});
t_4 = __nm_cat(a1, &*{t_3});
r_31 = { let mut __t = a7; let __v = t_4; __nm_push("strata.kernel.definitions.find_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_5: Tstrata_types_ObjectTypeDef;
let mut x_6: Big;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: u8;
let mut r_13: Arc<Vec<Arc<String>>>;
let mut t_14: Arc<Vec<Arc<String>>>;
let mut t_15: Big;
let mut t_16: u8;
let mut r_27: Arc<Vec<Arc<String>>>;
let mut t_28: Arc<Vec<Arc<String>>>;
let mut t_29: Arc<String>;
let mut t_30: Tstrata_kernel_expr_TypeEnv;
v_5 = __f0;
x_6 = k_strata_kernel_definitions_expr_nodes_9ca76adc(a3.clone());
t_7 = k_std_str_trim_f3b21b62(a4);
t_8 = k_strata_kernel_definitions_find_problems_47705862_u_k093f9570();
t_9 = k_std_eq_str_3d2bf7a2_u(t_7, t_8);
if (t_9) != 0 {
let mut t_10: Arc<Vec<Arc<String>>>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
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
let mut t_17: Arc<Vec<Arc<String>>>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Big;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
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

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_AutomationDef, mut a2: Arc<String>, mut a3: Tstrata_types_AutomationStep, mut a4: Tstrata_kernel_expr_TypeEnv, mut a5: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_144: Arc<Vec<Arc<String>>>;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
let mut v_43: Tstrata_types_TenantOperationId;
let mut v_44: Tstd_Map_ce0fae1e;
v_43 = __f0;
v_44 = __f1;
r_144 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_o0(a0, v_43, a2, a5, a1, v_44, a4);
}
_ => {
r_144 = a5;
}
}
}
return r_144;
}

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k04148a6a__nm_init() -> Arc<String> {
return Arc::new(String::from(" may invoke operation "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k04148a6a() -> Arc<String> { __nm_konst(15797378985232590924u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k04148a6a", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k04148a6a__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k34aafcca__nm_init() -> Arc<String> {
return Arc::new(String::from(" is "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k34aafcca() -> Arc<String> { __nm_konst(11923896161752529053u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k34aafcca", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k34aafcca__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k422e3b55__nm_init() -> Arc<String> {
return Arc::new(String::from(" expects "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k422e3b55() -> Arc<String> { __nm_konst(10683350115146116439u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k422e3b55", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k422e3b55__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k4868a442__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k4868a442() -> Arc<String> { __nm_konst(12537499811439353434u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k4868a442", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k4868a442__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k5a9031a5__nm_init() -> Arc<String> {
return Arc::new(String::from(": operation "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k5a9031a5() -> Arc<String> { __nm_konst(11339258203453329771u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k5a9031a5", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k5a9031a5__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k78fdcc86__nm_init() -> Arc<String> {
return Arc::new(String::from(", but operation "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k78fdcc86() -> Arc<String> { __nm_konst(109655458104483313u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k78fdcc86", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k78fdcc86__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k7f77a3dd__nm_init() -> Arc<String> {
return Arc::new(String::from(" needs the input "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k7f77a3dd() -> Arc<String> { __nm_konst(11443795683372891721u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k7f77a3dd", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k7f77a3dd__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k8c2e8cdf__nm_init() -> Tstd_Option_1c5f5630 {
return Tstd_Option_1c5f5630 { v: Arc::new(__nm_Tstd_Option_1c5f5630::C0) };
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k8c2e8cdf() -> Tstd_Option_1c5f5630 { __nm_konst(4955314840644685005u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k8c2e8cdf", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k8c2e8cdf__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k9a597ac0__nm_init() -> Arc<String> {
return Arc::new(String::from(": no run-as role of automation "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k9a597ac0() -> Arc<String> { __nm_konst(9083852445042357230u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k9a597ac0", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k9a597ac0__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_kd246e123__nm_init() -> Arc<String> {
return Arc::new(String::from(": input "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_kd246e123() -> Arc<String> { __nm_konst(7972299625918436870u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_kd246e123", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_kd246e123__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke4ca54f8__nm_init() -> Tstd_Option_113152d7 {
return Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) };
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke4ca54f8() -> Tstd_Option_113152d7 { __nm_konst(16993539449119990541u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke4ca54f8", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke4ca54f8__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke7742c1f__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no input "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke7742c1f() -> Arc<String> { __nm_konst(6950203507900597249u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke7742c1f", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke7742c1f__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke9f179b3__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown operation "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke9f179b3() -> Arc<String> { __nm_konst(7400823455789121175u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke9f179b3", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke9f179b3__nm_init) }

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_o0(mut a0: Tstrata_types_TenantSchema, mut v_43: Tstrata_types_TenantOperationId, mut a2: Arc<String>, mut a5: Arc<Vec<Arc<String>>>, mut a1: Tstrata_types_AutomationDef, mut v_44: Tstd_Map_ce0fae1e, mut a4: Tstrata_kernel_expr_TypeEnv) -> Arc<Vec<Arc<String>>> {
let mut r_47: Tstd_Option_113152d7;
let mut x_48: Tstd_Option_113152d7;
let mut r_143: Arc<Vec<Arc<String>>>;
let mut r_144: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_47 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke4ca54f8();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_45: Tstd_Map_4319e4a8;
let mut t_46: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
v_45 = __f0;
t_46 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_47 = k_std_map_get_086d788b_u(t_46, v_45, v_43.clone());
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
{ let __nm_s = x_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
t_49 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke9f179b3();
t_50 = __nm_cat(a2, &*{t_49});
t_51 = __nm_cat(t_50, &*{v_43.f_0});
r_143 = { let mut __t = a5; let __v = t_51; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
let mut v_52: Tstrata_types_TenantOperationDef;
v_52 = __f0;
r_143 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_o1(v_52, a1, a2, v_43, a5, v_44, a4);
}
_ => {
__nm_trap();
}
}
}
r_144 = r_143;
return r_144;
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_o1(mut v_52: Tstrata_types_TenantOperationDef, mut a1: Tstrata_types_AutomationDef, mut a2: Arc<String>, mut v_43: Tstrata_types_TenantOperationId, mut a5: Arc<Vec<Arc<String>>>, mut v_44: Tstd_Map_ce0fae1e, mut a4: Tstrata_kernel_expr_TypeEnv) -> Arc<Vec<Arc<String>>> {
let mut t_53: u8;
let mut t_54: u8;
let mut t_55: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_56: Tstd_Set_a4e5261e;
let mut t_57: Tstd_Set_a4e5261e;
let mut t_58: Tstd_Set_a4e5261e;
let mut t_59: Big;
let mut t_60: Big;
let mut t_61: u8;
let mut t_62: u8;
let mut r_70: Arc<Vec<Arc<String>>>;
let mut x_71: Arc<Vec<Arc<String>>>;
let mut t_72: Arc<Vec<Tstd_Tuple2_f8850f8a>>;
let mut t_73: Arc<Vec<Arc<String>>>;
let mut t_75: u64;
let mut t_76: u64;
let mut x_125: Arc<Vec<Arc<String>>>;
let mut t_126: Arc<Vec<Arc<String>>>;
let mut t_128: u64;
let mut t_129: u64;
let mut x_142: Arc<Vec<Arc<String>>>;
let mut r_143: Arc<Vec<Arc<String>>>;
t_53 = v_52.f_3.f_0.clone();
t_54 = ((t_53) ^ (1u8));
t_55 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_56 = v_52.f_3.f_1;
t_57 = a1.f_2.f_0;
t_58 = k_std_set_inter_a80d9909_u(t_55, t_56, t_57);
t_59 = k_std_set_size_906a4d9b(t_58);
t_60 = Big::S(0i64);
t_61 = __nm_beq(t_59, t_60);
t_62 = ((t_54) & (t_61));
if (t_62) != 0 {
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
t_63 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k9a597ac0();
t_64 = __nm_cat(a2.clone(), &*{t_63});
t_65 = a1.f_0.f_0;
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k04148a6a();
t_68 = __nm_cat(t_66, &*{t_67});
t_69 = __nm_cat(t_68, &*{v_43.f_0.clone()});
r_70 = { let mut __t = a5; let __v = t_69; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
} else {
r_70 = a5;
}
x_71 = r_70;
t_72 = k_std_map_entries_4149ab7c(v_44.clone());
t_73 = x_71;
t_75 = 0u64;
t_76 = (t_72.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.definitions.invoke_operation_problems");
let mut t_74: Tstd_Tuple2_f8850f8a;
let mut t_78: Tstd_Option_1c5f5630;
let mut t_79: Tstd_Option_1c5f5630;
let mut t_81: u64;
let mut t_82: u64;
let mut x_88: Tstd_Option_1c5f5630;
let mut r_124: Arc<Vec<Arc<String>>>;
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = t_72[__nm_ix(t_75)].clone();
t_78 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k8c2e8cdf();
t_79 = t_78;
t_81 = 0u64;
t_82 = (v_52.f_2.len() as u64);
'l_L_83: loop {
__nm_tick("strata.kernel.definitions.invoke_operation_problems");
let mut t_80: Tstrata_types_TenantOperationInput;
let mut r_87: Tstd_Option_1c5f5630;
if ((((t_81) >= (t_82)) as u8)) != 0 {
break 'l_L_83;
} else {
}
t_80 = v_52.f_2[__nm_ix(t_81)].clone();
{ let __nm_s = t_79.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1c5f5630::C0 => {
let mut t_84: u8;
let mut r_85: Tstd_Option_1c5f5630;
t_84 = __nm_seq(&*{t_80.f_0.clone()}, &*{t_74.f_0.clone()});
if (t_84) != 0 {
r_85 = Tstd_Option_1c5f5630 { v: Arc::new(__nm_Tstd_Option_1c5f5630::C1(t_80)) };
} else {
r_85 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k8c2e8cdf();
}
r_87 = r_85;
}
__nm_Tstd_Option_1c5f5630::C1(__f0) => {
r_87 = t_79;
}
_ => {
__nm_trap();
}
}
}
t_79 = r_87;
t_81 = (t_81).wrapping_add(1u64);
}
x_88 = t_79;
{ let __nm_s = x_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1c5f5630::C0 => {
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
t_89 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k5a9031a5();
t_90 = __nm_cat(a2.clone(), &*{t_89});
t_91 = __nm_cat(t_90, &*{v_43.f_0.clone()});
t_92 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke7742c1f();
t_93 = __nm_cat(t_91, &*{t_92});
t_94 = __nm_cat(t_93, &*{t_74.f_0});
r_124 = { let mut __t = t_73; let __v = t_94; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_1c5f5630::C1(__f0) => {
let mut v_95: Tstrata_types_TenantOperationInput;
let mut t_96: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv;
let mut x_97: Tstrata_types_Result_5281cd8e;
let mut r_123: Arc<Vec<Arc<String>>>;
v_95 = __f0;
t_96 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(a4.clone());
x_97 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_74.f_1, t_96);
{ let __nm_s = x_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_98: Tstrata_types_Shape;
let mut t_99: u8;
let mut t_100: u8;
let mut r_115: Arc<Vec<Arc<String>>>;
v_98 = __f0;
t_99 = k_strata_kernel_definitions_shape_fits_821e5d4e_u(v_98.clone(), v_95.f_1.clone());
t_100 = ((t_99) ^ (1u8));
if (t_100) != 0 {
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
let mut t_113: Arc<String>;
let mut t_114: Arc<String>;
t_101 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_kd246e123();
t_102 = __nm_cat(a2.clone(), &*{t_101});
t_103 = __nm_cat(t_102, &*{t_74.f_0});
t_104 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k34aafcca();
t_105 = __nm_cat(t_103, &*{t_104});
t_106 = k_strata_kernel_debug_types_Shape_d236c0b5(v_98);
t_107 = __nm_cat(t_105, &*{t_106});
t_108 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k78fdcc86();
t_109 = __nm_cat(t_107, &*{t_108});
t_110 = __nm_cat(t_109, &*{v_43.f_0.clone()});
t_111 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k422e3b55();
t_112 = __nm_cat(t_110, &*{t_111});
t_113 = k_strata_kernel_types_FieldType_name_f8696b0f(v_95.f_1);
t_114 = __nm_cat(t_112, &*{t_113});
r_115 = { let mut __t = t_73; let __v = t_114; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
} else {
r_115 = t_73;
}
r_123 = r_115;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
v_116 = __f0;
t_117 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_kd246e123();
t_118 = __nm_cat(a2.clone(), &*{t_117});
t_119 = __nm_cat(t_118, &*{t_74.f_0});
t_120 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k4868a442();
t_121 = __nm_cat(t_119, &*{t_120});
t_122 = __nm_cat(t_121, &*{v_116});
r_123 = { let mut __t = t_73; let __v = t_122; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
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
t_73 = r_124;
t_75 = (t_75).wrapping_add(1u64);
}
x_125 = t_73;
t_126 = x_125;
t_128 = 0u64;
t_129 = (v_52.f_2.len() as u64);
'l_L_130: loop {
__nm_tick("strata.kernel.definitions.invoke_operation_problems");
let mut t_127: Tstrata_types_TenantOperationInput;
let mut t_131: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_132: u8;
let mut t_133: u8;
let mut t_134: u8;
let mut r_141: Arc<Vec<Arc<String>>>;
if ((((t_128) >= (t_129)) as u8)) != 0 {
break 'l_L_130;
} else {
}
t_127 = v_52.f_2[__nm_ix(t_128)].clone();
t_131 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_132 = k_std_map_has_5e05b866_u(t_131, v_44.clone(), t_127.f_0.clone());
t_133 = ((t_132) ^ (1u8));
t_134 = ((t_127.f_2) & (t_133));
if (t_134) != 0 {
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Arc<String>;
t_135 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k5a9031a5();
t_136 = __nm_cat(a2.clone(), &*{t_135});
t_137 = __nm_cat(t_136, &*{v_43.f_0.clone()});
t_138 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k7f77a3dd();
t_139 = __nm_cat(t_137, &*{t_138});
t_140 = __nm_cat(t_139, &*{t_127.f_0});
r_141 = { let mut __t = t_126; let __v = t_140; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
} else {
r_141 = t_126;
}
t_126 = r_141;
t_128 = (t_128).wrapping_add(1u64);
}
x_142 = t_126;
r_143 = x_142;
return r_143;
}

pub fn k_strata_kernel_definitions_is_param_name_3394175b(mut a0: Arc<String>) -> u8 {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_15: u8;
t_0 = k_std_str_char_len_96e96389(a0.clone());
t_1 = Big::S(1i64);
t_2 = __nm_blt(t_0, t_1);
if (t_2) != 0 {
r_15 = 0u8;
} else {
let mut t_3: Big;
let mut t_4: u32;
let mut t_5: u8;
let mut r_14: u8;
t_3 = Big::S(0i64);
t_4 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_3);
t_5 = k_std_char_is_ascii_lower_bf9a6c9e(t_4);
if (t_5) != 0 {
let mut t_13: Arc<dyn Fn(u32) -> u8>;
t_13 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_definitions_is_param_name_3394175b_l_6(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_14 = k_std_str_all_chars_2cab6ee1_u(a0, t_13);
} else {
r_14 = 0u8;
}
r_15 = r_14;
}
return r_15;
}

pub fn k_strata_kernel_definitions_is_param_name_3394175b_l_6(mut a0: u32) -> u8 {
let mut t_7: u8;
let mut r_12: u8;
t_7 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_7) != 0 {
r_12 = 1u8;
} else {
let mut t_8: u8;
let mut r_11: u8;
t_8 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_8) != 0 {
r_11 = 1u8;
} else {
let mut t_9: Big;
let mut t_10: Big;
t_9 = k_std_char_code_b1b749bb(a0);
t_10 = Big::S(95i64);
r_11 = __nm_beq(t_9, t_10);
}
r_12 = r_11;
}
return r_12;
}

pub fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerUnit) -> Tstrata_kernel_definitions_ReferenceCheck {
let mut r_2: u8;
let mut x_3: u8;
let mut t_4: u8;
let mut r_9: Tstd_Option_ac72a09a;
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_2 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerDeclarations;
let mut t_1: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
r_2 = k_std_map_has_cccebae6_u(t_1, v_0.f_0, a1.clone());
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = ((x_3) ^ (1u8));
if (t_4) != 0 {
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
t_5 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k137a39a2();
t_6 = __nm_cat(t_5, &*{a1.f_0});
t_7 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_kfffd46e4();
t_8 = __nm_cat(t_6, &*{t_7});
r_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_8)) };
} else {
r_9 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k6c885e9f();
}
return Tstrata_kernel_definitions_ReferenceCheck { v: Arc::new(__nm_Tstrata_kernel_definitions_ReferenceCheck::C0(r_9)) };
}

fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k137a39a2__nm_init() -> Arc<String> {
return Arc::new(String::from("names ledger unit "));
}

pub fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k137a39a2() -> Arc<String> { __nm_konst(1061860333686641826u64, "k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k137a39a2", k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k137a39a2__nm_init) }

fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k6c885e9f__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k6c885e9f() -> Tstd_Option_ac72a09a { __nm_konst(1199864788183555038u64, "k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k6c885e9f", k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k6c885e9f__nm_init) }

fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_kfffd46e4__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the tenant does not declare"));
}

pub fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_kfffd46e4() -> Arc<String> { __nm_konst(10457348182637473608u64, "k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_kfffd46e4", k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_kfffd46e4__nm_init) }

pub fn k_strata_kernel_definitions_object_fields_e3479ef6_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Map_32c06dab) -> Tstd_Tuple2_bec4c5af {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_c840c1c2;
let mut r_3: Tstd_Tuple2_bec4c5af;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_3 = Tstd_Tuple2_bec4c5af { f_0: a2, f_1: 0u8 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_2: Tstrata_types_ObjectTypeDef;
v_2 = __f0;
r_3 = Tstd_Tuple2_bec4c5af { f_0: v_2.f_2, f_1: 1u8 };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e(mut a0: Tstrata_types_TenantOperationDef) -> Tstd_Tuple2_6f51de83 {
let mut t_0: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_1: Tstd_Tuple2_6f51de83;
let mut t_2: Tstd_Tuple2_6f51de83;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_strata_kernel_definitions_all_steps_a0492d2e(a0.f_6);
t_1 = k_strata_kernel_definitions_operation_powe_04f6f68e_ke7e1d1f6();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.definitions.operation_powers");
let mut t_3: Tstrata_types_TenantOperationStep;
let mut r_57: Tstd_Option_28706086;
let mut x_58: Tstd_Option_28706086;
let mut r_100: u8;
let mut x_101: u8;
let mut r_110: Arc<Vec<Tstd_Tuple2_33a57399>>;
let mut x_111: Arc<Vec<Tstd_Tuple2_33a57399>>;
let mut r_114: Tstd_Set_284063f7;
let mut x_115: Tstd_Set_284063f7;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
let mut v_8: Tstrata_types_ObjectTypeId;
let mut t_10: Tstrata_types_Action;
let mut t_11: Tstrata_types_Resource;
let mut t_12: Tstd_Tuple2_33a57399;
v_8 = __f1.clone();
t_10 = k_strata_kernel_definitions_operation_powe_04f6f68e_kf64a7da3();
t_11 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_8)) };
t_12 = Tstd_Tuple2_33a57399 { f_0: t_10, f_1: t_11 };
r_57 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C1(t_12)) };
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
let mut v_14: Tstrata_types_ObjectTypeId;
let mut t_17: Tstrata_types_Action;
let mut t_18: Tstrata_types_Resource;
let mut t_19: Tstd_Tuple2_33a57399;
v_14 = __f1.clone();
t_17 = k_strata_kernel_definitions_operation_powe_04f6f68e_k91957dee();
t_18 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_14)) };
t_19 = Tstd_Tuple2_33a57399 { f_0: t_17, f_1: t_18 };
r_57 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C1(t_19)) };
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
let mut v_21: Tstrata_types_ObjectTypeId;
let mut t_23: Tstrata_types_Action;
let mut t_24: Tstrata_types_Resource;
let mut t_25: Tstd_Tuple2_33a57399;
v_21 = __f1.clone();
t_23 = k_strata_kernel_definitions_operation_powe_04f6f68e_ke10219b3();
t_24 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_21)) };
t_25 = Tstd_Tuple2_33a57399 { f_0: t_23, f_1: t_24 };
r_57 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C1(t_25)) };
}
_ => {
r_57 = k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76();
}
}
}
x_58 = r_57;
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
r_100 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
r_100 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
r_100 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
r_100 = 1u8;
}
_ => {
r_100 = 0u8;
}
}
}
x_101 = r_100;
{ let __nm_s = x_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28706086::C0 => {
r_110 = t_2.f_0;
}
__nm_Tstd_Option_28706086::C1(__f0) => {
let mut v_102: Tstd_Tuple2_33a57399;
let mut t_107: Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8>;
let mut t_108: u8;
let mut r_109: Arc<Vec<Tstd_Tuple2_33a57399>>;
v_102 = __f0;
t_107 = { let __c0 = v_102.clone(); (Arc::new(move |_a0: Tstd_Tuple2_33a57399| -> u8 { k_strata_kernel_definitions_operation_powe_04f6f68e_l_103(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8>) };
t_108 = k_std_array_any_91142356_u(t_107, t_2.f_0.clone());
if (t_108) != 0 {
r_109 = t_2.f_0;
} else {
r_109 = { let mut __t = t_2.f_0; let __v = v_102; __nm_push("strata.kernel.definitions.operation_powers", &mut __t, __v); __t };
}
r_110 = r_109;
}
_ => {
__nm_trap();
}
}
}
x_111 = r_110;
if (x_101) != 0 {
let mut t_112: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_113: Arc<String>;
t_112 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_113 = k_strata_kernel_definitions_LEDGER_POST_63c785e9(0u8);
r_114 = k_std_set_insert_9d1a40e7_u(t_112, t_2.f_1, t_113);
} else {
r_114 = t_2.f_1;
}
x_115 = r_114;
t_2 = Tstd_Tuple2_6f51de83 { f_0: x_111, f_1: x_115 };
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76__nm_init() -> Tstd_Option_28706086 {
return Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C0) };
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76() -> Tstd_Option_28706086 { __nm_konst(889901449550667066u64, "k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76", k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76__nm_init) }

fn k_strata_kernel_definitions_operation_powe_04f6f68e_k91957dee__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_k91957dee() -> Tstrata_types_Action { __nm_konst(4585583795523140213u64, "k_strata_kernel_definitions_operation_powe_04f6f68e_k91957dee", k_strata_kernel_definitions_operation_powe_04f6f68e_k91957dee__nm_init) }

fn k_strata_kernel_definitions_operation_powe_04f6f68e_ke10219b3__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) };
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_ke10219b3() -> Tstrata_types_Action { __nm_konst(4604268476683345642u64, "k_strata_kernel_definitions_operation_powe_04f6f68e_ke10219b3", k_strata_kernel_definitions_operation_powe_04f6f68e_ke10219b3__nm_init) }

fn k_strata_kernel_definitions_operation_powe_04f6f68e_ke7e1d1f6__nm_init() -> Tstd_Tuple2_6f51de83 {
let mut t_0: Arc<Vec<Tstd_Tuple2_33a57399>>;
let mut t_1: Tstd_Set_284063f7;
t_0 = Arc::new(Vec::<Tstd_Tuple2_33a57399>::new());
t_1 = k_std_set_empty_f00da84b();
return Tstd_Tuple2_6f51de83 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_ke7e1d1f6() -> Tstd_Tuple2_6f51de83 { __nm_konst(3441829778685813478u64, "k_strata_kernel_definitions_operation_powe_04f6f68e_ke7e1d1f6", k_strata_kernel_definitions_operation_powe_04f6f68e_ke7e1d1f6__nm_init) }

fn k_strata_kernel_definitions_operation_powe_04f6f68e_kf64a7da3__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_kf64a7da3() -> Tstrata_types_Action { __nm_konst(1185786886876609344u64, "k_strata_kernel_definitions_operation_powe_04f6f68e_kf64a7da3", k_strata_kernel_definitions_operation_powe_04f6f68e_kf64a7da3__nm_init) }

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_l_103(mut cp_106: Tstd_Tuple2_33a57399, mut a0: Tstd_Tuple2_33a57399) -> u8 {
let mut t_104: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> u8>>;
let mut t_105: Arc<dyn Fn(Tstrata_types_Resource) -> Arc<dyn Fn(Tstrata_types_Resource) -> u8>>;
t_104 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> u8> { k_strata_types_Action_eq_8bce0108(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> u8>>) };
t_105 = { (Arc::new(move |_a0: Tstrata_types_Resource| -> Arc<dyn Fn(Tstrata_types_Resource) -> u8> { k_strata_types_Resource_eq_ea274497(_a0) }) as Arc<dyn Fn(Tstrata_types_Resource) -> Arc<dyn Fn(Tstrata_types_Resource) -> u8>>) };
return k_std_Tuple2_eq_7298701e_u(t_104, t_105, a0, cp_106);
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Set_a4e5261e, mut a2: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_1: Arc<Vec<Tstrata_types_TenantOperationDef>>;
let mut x_2: Arc<Vec<Tstrata_types_TenantOperationDef>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_5: u64;
let mut t_6: u64;
{ let __nm_s = a0.f_12.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_1 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k0bfd7326();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_0: Tstd_Map_4319e4a8;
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
let mut t_4: Tstrata_types_TenantOperationDef;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut x_10: Arc<String>;
let mut x_11: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut r_25: Arc<Vec<Arc<String>>>;
let mut x_26: Arc<Vec<Arc<String>>>;
let mut t_70: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>;
let mut t_71: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut x_72: Big;
let mut t_73: Arc<Vec<Arc<String>>>;
let mut t_75: u64;
let mut t_76: u64;
let mut x_232: Arc<Vec<Arc<String>>>;
let mut t_233: Big;
let mut t_234: u8;
let mut r_244: Arc<Vec<Arc<String>>>;
let mut x_245: Arc<Vec<Arc<String>>>;
let mut t_246: u8;
let mut t_247: u8;
let mut t_248: Tstd_Set_a4e5261e;
let mut t_249: Big;
let mut t_250: Big;
let mut t_251: u8;
let mut t_252: u8;
let mut r_255: Arc<Vec<Arc<String>>>;
let mut x_256: Arc<Vec<Arc<String>>>;
let mut t_257: Tstd_Set_a4e5261e;
let mut t_258: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_259: Arc<Vec<Arc<String>>>;
let mut t_261: u64;
let mut t_262: u64;
let mut x_271: Arc<Vec<Arc<String>>>;
let mut t_272: Arc<Vec<Arc<String>>>;
let mut t_274: u64;
let mut t_275: u64;
let mut x_301: Arc<Vec<Arc<String>>>;
let mut t_303: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>>;
let mut t_304: Arc<Vec<Arc<String>>>;
let mut t_305: u64;
let mut t_306: u64;
let mut x_308: Arc<Vec<Arc<String>>>;
let mut t_309: Arc<Vec<Arc<String>>>;
let mut t_310: Arc<Vec<Arc<String>>>;
let mut t_312: u64;
let mut t_313: u64;
let mut x_320: Arc<Vec<Arc<String>>>;
let mut t_321: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_323: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_324: Arc<Vec<Arc<String>>>;
let mut x_325: Tstd_Set_284063f7;
let mut r_386: Tstd_Tuple2_4f77ba47;
let mut x_387: Tstd_Tuple2_4f77ba47;
let mut x_388: Tstd_Map_32c06dab;
let mut x_389: Arc<Vec<Arc<String>>>;
let mut t_390: Arc<Vec<Arc<String>>>;
let mut t_392: u64;
let mut t_393: u64;
let mut x_425: Arc<Vec<Arc<String>>>;
let mut t_427: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<String>>;
let mut t_428: Arc<Vec<Arc<String>>>;
let mut t_429: u64;
let mut t_430: u64;
let mut x_432: Arc<Vec<Arc<String>>>;
let mut t_433: Arc<Vec<Arc<String>>>;
let mut t_434: Arc<Vec<Arc<String>>>;
let mut t_436: u64;
let mut t_437: u64;
let mut x_444: Arc<Vec<Arc<String>>>;
let mut t_445: Tstrata_kernel_definitions_StepCheck;
let mut t_446: Tstd_Set_284063f7;
let mut t_447: Tstd_Tuple3_c152ec2d;
let mut x_448: Arc<Vec<Arc<String>>>;
let mut t_450: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>>;
let mut t_451: Arc<Vec<Arc<String>>>;
let mut t_452: u64;
let mut t_453: u64;
let mut x_455: Arc<Vec<Arc<String>>>;
let mut t_456: Arc<Vec<Arc<String>>>;
let mut t_457: Arc<Vec<Arc<String>>>;
let mut t_459: u64;
let mut t_460: u64;
let mut x_467: Arc<Vec<Arc<String>>>;
let mut t_468: Tstd_Tuple2_6f51de83;
let mut t_469: Arc<Vec<Arc<String>>>;
let mut t_470: Arc<Vec<Arc<String>>>;
let mut t_472: u64;
let mut t_473: u64;
let mut x_481: Arc<Vec<Arc<String>>>;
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
r_25 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_o5(x_10.clone(), x_11.clone(), t_3);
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
let mut t_74: Tstrata_types_TenantOperationStep;
let mut r_231: Arc<Vec<Arc<String>>>;
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = x_11[__nm_ix(t_75)].clone();
{ let __nm_s = t_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
let mut v_95: Arc<String>;
let mut v_96: Arc<String>;
v_95 = __f0;
v_96 = __f1;
r_231 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_o0(v_96, x_11.clone(), x_10.clone(), v_95, t_73);
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
let mut v_159: Arc<String>;
let mut v_160: Arc<String>;
v_159 = __f0;
v_160 = __f1;
r_231 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_o1(v_160, x_11.clone(), x_10.clone(), v_159, t_73);
}
_ => {
r_231 = t_73;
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
r_244 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_o6(x_10.clone(), x_72, x_232);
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
r_255 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_o7(x_10.clone(), x_245);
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
let mut t_260: Tstrata_types_RoleId;
let mut t_264: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_265: u8;
let mut t_266: u8;
let mut r_270: Arc<Vec<Arc<String>>>;
if ((((t_261) >= (t_262)) as u8)) != 0 {
break 'l_L_263;
} else {
}
t_260 = t_258[__nm_ix(t_261)].clone();
t_264 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_265 = k_std_set_has_4580e789_u(t_264, a1.clone(), t_260.clone());
t_266 = ((t_265) ^ (1u8));
if (t_266) != 0 {
r_270 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_o8(x_10.clone(), t_260, t_259);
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
let mut t_273: Tstrata_types_TenantOperationInput;
let mut t_277: u8;
let mut t_278: u8;
let mut r_285: Arc<Vec<Arc<String>>>;
let mut x_286: Arc<Vec<Arc<String>>>;
let mut t_287: Tstd_Option_7c596d00;
let mut r_300: Arc<Vec<Arc<String>>>;
if ((((t_274) >= (t_275)) as u8)) != 0 {
break 'l_L_276;
} else {
}
t_273 = t_4.f_2[__nm_ix(t_274)].clone();
t_277 = k_strata_kernel_definitions_is_param_name_3394175b(t_273.f_0.clone());
t_278 = ((t_277) ^ (1u8));
if (t_278) != 0 {
r_285 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_o9(x_10.clone(), t_273.clone(), t_272);
} else {
r_285 = t_272;
}
x_286 = r_285;
t_287 = k_strata_kernel_types_FieldType_ref_target_01044950(t_273.f_1.clone());
{ let __nm_s = t_287;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_300 = x_286;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_288: Tstd_Tuple3_80823475;
v_288 = __f0;
r_300 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_o2(a0.clone(), v_288, x_10.clone(), t_273, x_286);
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
let mut t_311: Arc<String>;
let mut t_315: Arc<String>;
let mut t_316: Arc<String>;
let mut t_317: Arc<String>;
let mut t_318: Arc<String>;
let mut t_319: Arc<String>;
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
let mut t_326: Tstd_Map_32c06dab;
t_326 = k_std_map_empty_709d5aea();
r_386 = Tstd_Tuple2_4f77ba47 { f_0: t_326, f_1: x_320 };
}
__nm_Tstd_Option_36a743c9::C1(__f0) => {
let mut v_327: Tstrata_types_TenantOperationSubject;
v_327 = __f0.clone();
r_386 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_o3(a0.clone(), v_327, x_10.clone(), x_320, t_4.clone());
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
let mut t_391: Tstrata_types_TenantOperationCondition;
let mut t_395: Arc<String>;
let mut x_396: Arc<String>;
let mut t_397: Arc<String>;
let mut t_398: Arc<String>;
let mut t_399: u8;
let mut r_405: Arc<Vec<Arc<String>>>;
let mut x_406: Arc<Vec<Arc<String>>>;
let mut x_407: Big;
let mut t_408: Big;
let mut t_409: u8;
let mut r_422: Arc<Vec<Arc<String>>>;
let mut x_423: Arc<Vec<Arc<String>>>;
let mut t_424: Tstrata_kernel_expr_TypeEnv;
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
r_405 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_o10(x_10.clone(), x_396.clone(), t_390);
} else {
r_405 = t_390;
}
x_406 = r_405;
x_407 = k_strata_kernel_definitions_expr_nodes_9ca76adc(t_391.f_1.clone());
t_408 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_409 = __nm_blt(t_408, x_407.clone());
if (t_409) != 0 {
r_422 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_o4(x_10.clone(), x_396.clone(), x_407, x_406);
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
let mut t_435: Arc<String>;
let mut t_439: Arc<String>;
let mut t_440: Arc<String>;
let mut t_441: Arc<String>;
let mut t_442: Arc<String>;
let mut t_443: Arc<String>;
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
let mut t_458: Arc<String>;
let mut t_462: Arc<String>;
let mut t_463: Arc<String>;
let mut t_464: Arc<String>;
let mut t_465: Arc<String>;
let mut t_466: Arc<String>;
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
let mut t_471: Arc<String>;
let mut t_475: Tstd_Option_ac72a09a;
let mut r_480: Arc<Vec<Arc<String>>>;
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
let mut v_476: Arc<String>;
v_476 = __f0;
r_480 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_o11(x_10.clone(), v_476, t_470);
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

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k04fa2831__nm_init() -> Arc<String> {
return Arc::new(String::from(" of "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k04fa2831() -> Arc<String> { __nm_konst(5915381571360711935u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k04fa2831", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k04fa2831__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k0bfd7326__nm_init() -> Arc<Vec<Tstrata_types_TenantOperationDef>> {
return Arc::new(Vec::<Tstrata_types_TenantOperationDef>::new());
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k0bfd7326() -> Arc<Vec<Tstrata_types_TenantOperationDef>> { __nm_konst(9025380344401379856u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k0bfd7326", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k0bfd7326__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k12c4b1bc__nm_init() -> Arc<String> {
return Arc::new(String::from("condition "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k12c4b1bc() -> Arc<String> { __nm_konst(7607580132909347157u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k12c4b1bc", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k12c4b1bc__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k1972efaa__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is no post-ledger-transaction step of the operation"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k1972efaa() -> Arc<String> { __nm_konst(16407654519802915093u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k1972efaa", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k1972efaa__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k2711f1d8__nm_init() -> Arc<String> {
return Arc::new(String::from(": names no invoker"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k2711f1d8() -> Arc<String> { __nm_konst(6224781042511405048u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k2711f1d8", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k2711f1d8__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28497bdf__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown role "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28497bdf() -> Arc<String> { __nm_konst(12838654333037708112u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28497bdf", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28497bdf__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28ede48a__nm_init() -> Arc<String> {
return Arc::new(String::from(": reverses "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28ede48a() -> Arc<String> { __nm_konst(16108365096464005602u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28ede48a", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28ede48a__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k351cd20a__nm_init() -> Arc<String> {
return Arc::new(String::from(" has "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k351cd20a() -> Arc<String> { __nm_konst(2389770957968330135u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k351cd20a", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k351cd20a__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k36b0888e__nm_init() -> Arc<String> {
return Arc::new(String::from(" names no error code"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k36b0888e() -> Arc<String> { __nm_konst(10590038044902001965u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k36b0888e", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k36b0888e__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0__nm_init() -> Arc<String> {
return Arc::new(String::from(": input "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0() -> Arc<String> { __nm_konst(13347287853941835080u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3ea811df__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown subject object type "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3ea811df() -> Arc<String> { __nm_konst(15587751877423475614u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3ea811df", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3ea811df__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k405bb5d3__nm_init() -> Arc<String> {
return Arc::new(String::from(": condition "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k405bb5d3() -> Arc<String> { __nm_konst(9275046611032541334u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k405bb5d3", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k405bb5d3__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4511b4c9__nm_init() -> Arc<String> {
return Arc::new(String::from(" is declared twice"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4511b4c9() -> Arc<String> { __nm_konst(3247589750317187208u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4511b4c9", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4511b4c9__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k487c22ad__nm_init() -> Arc<String> {
return Arc::new(String::from("operation "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k487c22ad() -> Arc<String> { __nm_konst(5886505905249414316u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k487c22ad", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k487c22ad__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4a3bf9d1__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4a3bf9d1() -> Arc<String> { __nm_konst(3833593636773770522u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4a3bf9d1", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4a3bf9d1__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4e6f2d55__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not text"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4e6f2d55() -> Arc<String> { __nm_konst(3325155613053885481u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4e6f2d55", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4e6f2d55__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a() -> Arc<String> { __nm_konst(11871431637798755087u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k668fa4d6__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is no posting step of the operation"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k668fa4d6() -> Arc<String> { __nm_konst(5998789712097856118u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k668fa4d6", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k668fa4d6__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k67c9a6ea__nm_init() -> Arc<String> {
return Arc::new(String::from(" refers to unknown object type "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k67c9a6ea() -> Arc<String> { __nm_konst(3696333719300092043u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k67c9a6ea", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k67c9a6ea__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k70c26378__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k70c26378() -> Tstrata_types_FieldType { __nm_konst(1554760229663663497u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k70c26378", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k70c26378__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k71e5771f__nm_init() -> Arc<String> {
return Arc::new(String::from(": subject input "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k71e5771f() -> Arc<String> { __nm_konst(10952420000210934806u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k71e5771f", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k71e5771f__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k7921fe7f__nm_init() -> Arc<String> {
return Arc::new(String::from(": step "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k7921fe7f() -> Arc<String> { __nm_konst(11735334355264138044u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k7921fe7f", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k7921fe7f__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k91fc8847__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a reference to "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k91fc8847() -> Arc<String> { __nm_konst(3964839490405086254u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k91fc8847", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k91fc8847__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_ka72e3328__nm_init() -> Arc<String> {
return Arc::new(String::from(" steps is more than the maximum of "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_ka72e3328() -> Arc<String> { __nm_konst(17731557657823898800u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_ka72e3328", k_strata_kernel_definitions_operation_prob_0777cbb4_u_ka72e3328__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb05eb4c0__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a name"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb05eb4c0() -> Arc<String> { __nm_konst(7707690949511370022u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb05eb4c0", k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb05eb4c0__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb715ebf9__nm_init() -> Arc<String> {
return Arc::new(String::from(": self-action field "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb715ebf9() -> Arc<String> { __nm_konst(7520370434821467893u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb715ebf9", k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb715ebf9__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kbbd6ef48__nm_init() -> Arc<String> {
return Arc::new(String::from(" nodes, more than the maximum of "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kbbd6ef48() -> Arc<String> { __nm_konst(1296143545298966965u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_kbbd6ef48", k_strata_kernel_definitions_operation_prob_0777cbb4_u_kbbd6ef48__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke076ccf8__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke076ccf8() -> Arc<String> { __nm_konst(14331390266628137804u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke076ccf8", k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke076ccf8__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke302945a__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a field of "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke302945a() -> Arc<String> { __nm_konst(3660564936701641356u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke302945a", k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke302945a__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kf4a36f3d__nm_init() -> Arc<String> {
return Arc::new(String::from(" posting steps is more than the maximum of "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kf4a36f3d() -> Arc<String> { __nm_konst(9794300830598419223u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_kf4a36f3d", k_strata_kernel_definitions_operation_prob_0777cbb4_u_kf4a36f3d__nm_init) }

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_163(mut cp_189: Arc<String>, mut a0: Tstrata_types_TenantOperationStep) -> u8 {
let mut r_206: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
let mut v_185: Arc<String>;
v_185 = __f0;
r_206 = __nm_seq(&*{v_185}, &*{cp_189});
}
_ => {
r_206 = 0u8;
}
}
}
return r_206;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_27(mut a0: Tstrata_types_TenantOperationStep) -> u8 {
let mut r_69: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
r_69 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
r_69 = 1u8;
}
_ => {
r_69 = 0u8;
}
}
}
return r_69;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_302(mut a0: Tstrata_types_TenantOperationInput) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_322(mut a0: Arc<String>) -> u8 {
return k_strata_kernel_definitions_is_param_name_3394175b(a0);
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_337(mut cp_338: Arc<String>, mut cp_342: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_TenantOperationInput) -> u8 {
let mut t_339: u8;
let mut r_347: u8;
t_339 = __nm_seq(&*{a0.f_0}, &*{cp_338});
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
let mut v_340: Tstrata_types_ObjectTypeId;
v_340 = __f0;
r_347 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_340, cp_342);
}
_ => {
r_347 = 0u8;
}
}
}
return ((t_339) & (r_347));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_426(mut a0: Tstrata_types_TenantOperationCondition) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_449(mut a0: Tstrata_types_TenantOperationStep) -> Arc<String> {
return k_strata_kernel_definitions_step_id_65e9c68b(a0);
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_99(mut cp_117: Arc<String>, mut a0: Tstrata_types_TenantOperationStep) -> u8 {
let mut r_142: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_110: Arc<String>;
v_110 = __f0;
r_142 = __nm_seq(&*{v_110}, &*{cp_117});
}
_ => {
r_142 = 0u8;
}
}
}
return r_142;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_o0(mut v_96: Arc<String>, mut x_11: Arc<Vec<Tstrata_types_TenantOperationStep>>, mut x_10: Arc<String>, mut v_95: Arc<String>, mut t_73: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_143: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>;
let mut t_144: u8;
let mut t_145: u8;
let mut r_154: Arc<Vec<Arc<String>>>;
let mut r_231: Arc<Vec<Arc<String>>>;
t_143 = { let __c0 = v_96.clone(); (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> u8 { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_99(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>) };
t_144 = k_std_array_any_ffc70134_u(t_143, x_11);
t_145 = ((t_144) ^ (1u8));
if (t_145) != 0 {
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Arc<String>;
t_146 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke076ccf8();
t_147 = __nm_cat(x_10, &*{t_146});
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
return r_231;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_o1(mut v_160: Arc<String>, mut x_11: Arc<Vec<Tstrata_types_TenantOperationStep>>, mut x_10: Arc<String>, mut v_159: Arc<String>, mut t_73: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_207: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>;
let mut t_208: u8;
let mut t_209: u8;
let mut r_218: Arc<Vec<Arc<String>>>;
let mut r_231: Arc<Vec<Arc<String>>>;
t_207 = { let __c0 = v_160.clone(); (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> u8 { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_163(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>) };
t_208 = k_std_array_any_ffc70134_u(t_207, x_11);
t_209 = ((t_208) ^ (1u8));
if (t_209) != 0 {
let mut t_210: Arc<String>;
let mut t_211: Arc<String>;
let mut t_212: Arc<String>;
let mut t_213: Arc<String>;
let mut t_214: Arc<String>;
let mut t_215: Arc<String>;
let mut t_216: Arc<String>;
let mut t_217: Arc<String>;
t_210 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke076ccf8();
t_211 = __nm_cat(x_10, &*{t_210});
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
return r_231;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_o10(mut x_10: Arc<String>, mut x_396: Arc<String>, mut t_390: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_400: Arc<String>;
let mut t_401: Arc<String>;
let mut t_402: Arc<String>;
let mut t_403: Arc<String>;
let mut t_404: Arc<String>;
let mut r_405: Arc<Vec<Arc<String>>>;
t_400 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a();
t_401 = __nm_cat(x_10, &*{t_400});
t_402 = __nm_cat(t_401, &*{x_396});
t_403 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k36b0888e();
t_404 = __nm_cat(t_402, &*{t_403});
r_405 = { let mut __t = t_390; let __v = t_404; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
return r_405;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_o11(mut x_10: Arc<String>, mut v_476: Arc<String>, mut t_470: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_477: Arc<String>;
let mut t_478: Arc<String>;
let mut t_479: Arc<String>;
let mut r_480: Arc<Vec<Arc<String>>>;
t_477 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a();
t_478 = __nm_cat(x_10, &*{t_477});
t_479 = __nm_cat(t_478, &*{v_476});
r_480 = { let mut __t = t_470; let __v = t_479; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
return r_480;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_o2(mut a0: Tstrata_types_TenantSchema, mut v_288: Tstd_Tuple3_80823475, mut x_10: Arc<String>, mut t_273: Tstrata_types_TenantOperationInput, mut x_286: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_289: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_290: u8;
let mut t_291: u8;
let mut r_299: Arc<Vec<Arc<String>>>;
let mut r_300: Arc<Vec<Arc<String>>>;
t_289 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_290 = k_std_map_has_603daa88_u(t_289, a0.f_1, v_288.f_0.clone());
t_291 = ((t_290) ^ (1u8));
if (t_291) != 0 {
let mut t_292: Arc<String>;
let mut t_293: Arc<String>;
let mut t_294: Arc<String>;
let mut t_295: Arc<String>;
let mut t_296: Arc<String>;
let mut t_297: Arc<String>;
let mut t_298: Arc<String>;
t_292 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0();
t_293 = __nm_cat(x_10, &*{t_292});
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
return r_300;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_o3(mut a0: Tstrata_types_TenantSchema, mut v_327: Tstrata_types_TenantOperationSubject, mut x_10: Arc<String>, mut x_320: Arc<Vec<Arc<String>>>, mut t_4: Tstrata_types_TenantOperationDef) -> Tstd_Tuple2_4f77ba47 {
let mut t_328: Tstd_Map_32c06dab;
let mut x_329: Tstd_Tuple2_bec4c5af;
let mut t_330: u8;
let mut r_335: Arc<Vec<Arc<String>>>;
let mut x_336: Arc<Vec<Arc<String>>>;
let mut t_348: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> u8>;
let mut t_349: u8;
let mut t_350: u8;
let mut r_358: Arc<Vec<Arc<String>>>;
let mut x_359: Arc<Vec<Arc<String>>>;
let mut r_384: Arc<Vec<Arc<String>>>;
let mut x_385: Arc<Vec<Arc<String>>>;
let mut r_386: Tstd_Tuple2_4f77ba47;
t_328 = k_std_map_empty_709d5aea();
x_329 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0, v_327.f_0.clone(), t_328);
t_330 = ((x_329.f_1) ^ (1u8));
if (t_330) != 0 {
let mut t_331: Arc<String>;
let mut t_332: Arc<String>;
let mut t_333: Arc<String>;
let mut t_334: Arc<String>;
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
t_349 = k_std_array_any_294fa619_u(t_348, t_4.f_2);
t_350 = ((t_349) ^ (1u8));
if (t_350) != 0 {
let mut t_351: Arc<String>;
let mut t_352: Arc<String>;
let mut t_353: Arc<String>;
let mut t_354: Arc<String>;
let mut t_355: Arc<String>;
let mut t_356: Arc<String>;
let mut t_357: Arc<String>;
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
let mut v_360: Tstrata_types_FieldId;
let mut t_361: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_362: Tstd_Option_0e9265c3;
let mut r_383: Arc<Vec<Arc<String>>>;
v_360 = __f0;
t_361 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_362 = k_std_map_get_57f6cd71_u(t_361, x_329.f_0.clone(), v_360.clone());
{ let __nm_s = t_362;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_363: Arc<String>;
let mut t_364: Arc<String>;
let mut t_365: Arc<String>;
let mut t_366: Arc<String>;
let mut t_367: Arc<String>;
let mut t_368: Arc<String>;
let mut t_369: Arc<String>;
t_363 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb715ebf9();
t_364 = __nm_cat(x_10, &*{t_363});
t_365 = __nm_cat(t_364, &*{v_360.f_0});
t_366 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke302945a();
t_367 = __nm_cat(t_365, &*{t_366});
t_368 = v_327.f_0.f_0;
t_369 = __nm_cat(t_367, &*{t_368});
r_383 = { let mut __t = x_359; let __v = t_369; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_370: Tstrata_types_FieldDef;
let mut t_371: Tstrata_types_FieldType;
let mut t_372: u8;
let mut r_382: Arc<Vec<Arc<String>>>;
v_370 = __f0;
t_371 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k70c26378();
t_372 = k_strata_types_FieldType_eq_ed28b960_u(v_370.f_2, t_371);
if (t_372) != 0 {
r_382 = x_359;
} else {
let mut t_373: Arc<String>;
let mut t_374: Arc<String>;
let mut t_375: Arc<String>;
let mut t_376: Arc<String>;
let mut t_377: Arc<String>;
let mut t_378: Arc<String>;
let mut t_379: Arc<String>;
let mut t_380: Arc<String>;
let mut t_381: Arc<String>;
t_373 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb715ebf9();
t_374 = __nm_cat(x_10, &*{t_373});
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
return r_386;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_o4(mut x_10: Arc<String>, mut x_396: Arc<String>, mut x_407: Big, mut x_406: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_410: Arc<String>;
let mut t_411: Arc<String>;
let mut t_412: Arc<String>;
let mut t_413: Arc<String>;
let mut t_414: Arc<String>;
let mut t_415: Arc<String>;
let mut t_416: Arc<String>;
let mut t_417: Arc<String>;
let mut t_418: Arc<String>;
let mut t_419: Big;
let mut t_420: Arc<String>;
let mut t_421: Arc<String>;
let mut r_422: Arc<Vec<Arc<String>>>;
t_410 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a();
t_411 = __nm_cat(x_10, &*{t_410});
t_412 = __nm_cat(t_411, &*{x_396});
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
return r_422;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_o5(mut x_10: Arc<String>, mut x_11: Arc<Vec<Tstrata_types_TenantOperationStep>>, mut t_3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Big;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Big;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut r_25: Arc<Vec<Arc<String>>>;
t_15 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a();
t_16 = __nm_cat(x_10, &*{t_15});
t_17 = __nm_bofu(((({x_11}.len() as u64)) as u128));
t_18 = __nm_bdec(t_17);
t_19 = __nm_cat(t_16, &*{t_18});
t_20 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_ka72e3328();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_limits_MAX_OPERATION_STEPS_e9265882(0u8);
t_23 = __nm_bdec(t_22);
t_24 = __nm_cat(t_21, &*{t_23});
r_25 = { let mut __t = t_3; let __v = t_24; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
return r_25;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_o6(mut x_10: Arc<String>, mut x_72: Big, mut x_232: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_235: Arc<String>;
let mut t_236: Arc<String>;
let mut t_237: Arc<String>;
let mut t_238: Arc<String>;
let mut t_239: Arc<String>;
let mut t_240: Arc<String>;
let mut t_241: Big;
let mut t_242: Arc<String>;
let mut t_243: Arc<String>;
let mut r_244: Arc<Vec<Arc<String>>>;
t_235 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a();
t_236 = __nm_cat(x_10, &*{t_235});
t_237 = __nm_bdec(x_72);
t_238 = __nm_cat(t_236, &*{t_237});
t_239 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_kf4a36f3d();
t_240 = __nm_cat(t_238, &*{t_239});
t_241 = k_strata_kernel_limits_MAX_OPERATION_POSTI_9cef5e1b(0u8);
t_242 = __nm_bdec(t_241);
t_243 = __nm_cat(t_240, &*{t_242});
r_244 = { let mut __t = x_232; let __v = t_243; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
return r_244;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_o7(mut x_10: Arc<String>, mut x_245: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_253: Arc<String>;
let mut t_254: Arc<String>;
let mut r_255: Arc<Vec<Arc<String>>>;
t_253 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k2711f1d8();
t_254 = __nm_cat(x_10, &*{t_253});
r_255 = { let mut __t = x_245; let __v = t_254; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
return r_255;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_o8(mut x_10: Arc<String>, mut t_260: Tstrata_types_RoleId, mut t_259: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_267: Arc<String>;
let mut t_268: Arc<String>;
let mut t_269: Arc<String>;
let mut r_270: Arc<Vec<Arc<String>>>;
t_267 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28497bdf();
t_268 = __nm_cat(x_10, &*{t_267});
t_269 = __nm_cat(t_268, &*{t_260.f_0});
r_270 = { let mut __t = t_259; let __v = t_269; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
return r_270;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_o9(mut x_10: Arc<String>, mut t_273: Tstrata_types_TenantOperationInput, mut t_272: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_279: Arc<String>;
let mut t_280: Arc<String>;
let mut t_281: Arc<String>;
let mut t_282: Arc<String>;
let mut t_283: Arc<String>;
let mut t_284: Arc<String>;
let mut r_285: Arc<Vec<Arc<String>>>;
t_279 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0();
t_280 = __nm_cat(x_10, &*{t_279});
t_281 = k_strata_kernel_debug_str_366768f8(t_273.f_0);
t_282 = __nm_cat(t_280, &*{t_281});
t_283 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb05eb4c0();
t_284 = __nm_cat(t_282, &*{t_283});
r_285 = { let mut __t = t_272; let __v = t_284; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
return r_285;
}

pub fn k_strata_kernel_definitions_reachable_57415fd5(mut a0: Tstrata_types_AutomationDef) -> Tstd_Set_1f9950f9 {
let mut t_0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>;
let mut t_1: u8;
let mut r_4: Tstd_Set_1f9950f9;
let mut x_5: Tstd_Set_1f9950f9;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Arc<Vec<Big>>;
let mut t_11: Tstd_Set_1f9950f9;
let mut t_12: Tstd_Set_1f9950f9;
let mut t_14: u64;
let mut t_15: u64;
t_0 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_1 = k_std_map_has_03842140_u(t_0, a0.f_5.clone(), a0.f_4.clone());
if (t_1) != 0 {
let mut t_2: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>;
let mut t_3: Tstd_Set_1f9950f9;
t_2 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_3 = k_std_set_empty_fc792955();
r_4 = k_std_set_insert_e9a3b042_u(t_2, t_3, a0.f_4);
} else {
r_4 = k_std_set_empty_fc792955();
}
x_5 = r_4;
t_6 = Big::S(0i64);
t_7 = k_std_map_size_a1607198(a0.f_5.clone());
t_8 = Big::S(1i64);
t_9 = __nm_badd(t_7, t_8);
t_10 = k_std_array_range_b5e8a0dd_u(t_6, t_9);
t_11 = k_std_set_empty_fc792955();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.definitions.reachable");
let mut t_13: Big;
let mut t_17: Arc<Vec<Tstrata_types_StepName>>;
let mut t_18: Tstd_Set_1f9950f9;
let mut t_20: u64;
let mut t_21: u64;
let mut x_37: Tstd_Set_1f9950f9;
let mut t_38: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
t_17 = k_std_set_elements_5042d8cf(t_12.clone());
t_18 = x_5.clone();
t_20 = 0u64;
t_21 = (t_17.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.definitions.reachable");
let mut t_19: Tstrata_types_StepName;
let mut t_23: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>;
let mut t_24: Tstd_Option_f1785a97;
let mut r_36: Tstd_Set_1f9950f9;
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = t_17[__nm_ix(t_20)].clone();
t_23 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_24 = k_std_map_get_23246807_u(t_23, a0.f_5.clone(), t_19);
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1785a97::C0 => {
r_36 = t_18;
}
__nm_Tstd_Option_f1785a97::C1(__f0) => {
let mut v_25: Tstrata_types_AutomationStepDef;
let mut t_26: Arc<Vec<Tstrata_types_StepName>>;
let mut t_27: Tstd_Set_1f9950f9;
let mut t_29: u64;
let mut t_30: u64;
v_25 = __f0;
t_26 = k_strata_kernel_definitions_successors_6c8b892d(v_25);
t_27 = t_18;
t_29 = 0u64;
t_30 = (t_26.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.definitions.reachable");
let mut t_28: Tstrata_types_StepName;
let mut t_32: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>;
let mut t_33: u8;
let mut r_35: Tstd_Set_1f9950f9;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_26[__nm_ix(t_29)].clone();
t_32 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_33 = k_std_map_has_03842140_u(t_32, a0.f_5.clone(), t_28.clone());
if (t_33) != 0 {
let mut t_34: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>;
t_34 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
r_35 = k_std_set_insert_e9a3b042_u(t_34, t_27, t_28);
} else {
r_35 = t_27;
}
t_27 = r_35;
t_29 = (t_29).wrapping_add(1u64);
}
r_36 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_18 = r_36;
t_20 = (t_20).wrapping_add(1u64);
}
x_37 = t_18;
t_38 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_12 = k_std_set_union_e15d46f0_u(t_38, t_12, x_37);
t_14 = (t_14).wrapping_add(1u64);
}
return t_12;
}

pub fn k_strata_kernel_definitions_repeated_65409d39(mut a0: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_strata_kernel_definitions_repeated_65409d39_k56ce12d8();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.definitions.repeated");
let mut t_2: Arc<String>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_9: u8;
let mut t_10: u8;
let mut t_11: Big;
let mut t_14: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_15: Arc<Vec<Arc<String>>>;
let mut t_16: Big;
let mut t_17: u8;
let mut t_18: u8;
let mut r_19: Arc<Vec<Arc<String>>>;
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

pub fn k_strata_kernel_definitions_report_85b650e6_u(mut a0: Tstrata_kernel_definitions_ReferenceCheck, mut a1: Arc<String>, mut a2: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_6: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_definitions_ReferenceCheck::C0(__f0) => {
let mut v_0: Tstd_Option_ac72a09a;
let mut r_5: Arc<Vec<Arc<String>>>;
v_0 = __f0;
{ let __nm_s = v_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_5 = a2;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_1 = __f0;
t_2 = k_strata_kernel_definitions_report_85b650e6_u_ke3fb3ad0();
t_3 = __nm_cat(a1, &*{t_2});
t_4 = __nm_cat(t_3, &*{v_1});
r_5 = { let mut __t = a2; let __v = t_4; __nm_push("strata.kernel.definitions.report", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
}
__nm_Tstrata_kernel_definitions_ReferenceCheck::C1 => {
r_6 = a2;
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

fn k_strata_kernel_definitions_report_85b650e6_u_ke3fb3ad0__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_report_85b650e6_u_ke3fb3ad0() -> Arc<String> { __nm_konst(11371427359922502659u64, "k_strata_kernel_definitions_report_85b650e6_u_ke3fb3ad0", k_strata_kernel_definitions_report_85b650e6_u_ke3fb3ad0__nm_init) }

pub fn k_strata_kernel_definitions_schedule_refer_46dec1a6_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ScheduleId) -> Tstrata_kernel_definitions_ReferenceCheck {
return k_strata_kernel_definitions_schedule_refer_46dec1a6_u_k31bcbef9();
}

fn k_strata_kernel_definitions_schedule_refer_46dec1a6_u_k31bcbef9__nm_init() -> Tstrata_kernel_definitions_ReferenceCheck {
return Tstrata_kernel_definitions_ReferenceCheck { v: Arc::new(__nm_Tstrata_kernel_definitions_ReferenceCheck::C1) };
}

pub fn k_strata_kernel_definitions_schedule_refer_46dec1a6_u_k31bcbef9() -> Tstrata_kernel_definitions_ReferenceCheck { __nm_konst(2773955724745355383u64, "k_strata_kernel_definitions_schedule_refer_46dec1a6_u_k31bcbef9", k_strata_kernel_definitions_schedule_refer_46dec1a6_u_k31bcbef9__nm_init) }

pub fn k_strata_kernel_definitions_segment_refere_274e1197_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SegmentId) -> Tstrata_kernel_definitions_ReferenceCheck {
return k_strata_kernel_definitions_segment_refere_274e1197_u_kec123bc2();
}

fn k_strata_kernel_definitions_segment_refere_274e1197_u_kec123bc2__nm_init() -> Tstrata_kernel_definitions_ReferenceCheck {
return Tstrata_kernel_definitions_ReferenceCheck { v: Arc::new(__nm_Tstrata_kernel_definitions_ReferenceCheck::C1) };
}

pub fn k_strata_kernel_definitions_segment_refere_274e1197_u_kec123bc2() -> Tstrata_kernel_definitions_ReferenceCheck { __nm_konst(16493517209121257318u64, "k_strata_kernel_definitions_segment_refere_274e1197_u_kec123bc2", k_strata_kernel_definitions_segment_refere_274e1197_u_kec123bc2__nm_init) }

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_OperationSettingLevel, mut a4: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Tstd_Option_81423e43;
let mut r_20: Arc<Vec<Arc<String>>>;
t_0 = k_strata_kernel_settings_definition_4873b07d_u(a0, a2.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_1 = k_strata_kernel_definitions_setting_write__5434f66c_u_kb9a0cb61();
t_2 = k_strata_kernel_definitions_setting_write__5434f66c_u_k29a51eb2();
t_3 = __nm_cat(a2.f_0, &*{t_2});
t_4 = __nm_cat(t_1, &*{t_3});
t_5 = __nm_cat(a1, &*{t_4});
r_20 = { let mut __t = a4; let __v = t_5; __nm_push("strata.kernel.definitions.setting_write_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
let mut v_6: Tstrata_types_SettingDef;
let mut r_7: Tstrata_types_SettingLevel;
let mut t_8: u8;
let mut t_9: u8;
let mut r_19: Arc<Vec<Arc<String>>>;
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
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut r_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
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

pub fn k_strata_kernel_definitions_shape_fits_821e5d4e_u(mut a0: Tstrata_types_Shape, mut a1: Tstrata_types_FieldType) -> u8 {
let mut r_42: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Shape::C0 => {
let mut r_6: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C2 => {
r_6 = 1u8;
}
_ => {
r_6 = 0u8;
}
}
}
r_42 = r_6;
}
__nm_Tstrata_types_Shape::C1 => {
let mut r_13: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
r_13 = 1u8;
}
_ => {
r_13 = 0u8;
}
}
}
r_42 = r_13;
}
__nm_Tstrata_types_Shape::C2 => {
let mut r_20: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_20 = 1u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
r_20 = 1u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_20 = 1u8;
}
_ => {
r_20 = 0u8;
}
}
}
r_42 = r_20;
}
__nm_Tstrata_types_Shape::C3 => {
let mut r_27: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C3 => {
r_27 = 1u8;
}
_ => {
r_27 = 0u8;
}
}
}
r_42 = r_27;
}
__nm_Tstrata_types_Shape::C4 => {
let mut r_34: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
r_34 = 1u8;
}
_ => {
r_34 = 0u8;
}
}
}
r_42 = r_34;
}
__nm_Tstrata_types_Shape::C5 => {
let mut r_41: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C5(__f0) => {
r_41 = 1u8;
}
_ => {
r_41 = 0u8;
}
}
}
r_42 = r_41;
}
__nm_Tstrata_types_Shape::C6 => {
r_42 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_42;
}

pub fn k_strata_kernel_definitions_step_id_65e9c68b(mut a0: Tstrata_types_TenantOperationStep) -> Arc<String> {
let mut r_41: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
let mut v_0: Arc<String>;
v_0 = __f0;
r_41 = v_0;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
let mut v_3: Arc<String>;
v_3 = __f0;
r_41 = v_3;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
let mut v_7: Arc<String>;
v_7 = __f0;
r_41 = v_7;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_10: Arc<String>;
v_10 = __f0;
r_41 = v_10;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
let mut v_17: Arc<String>;
v_17 = __f0;
r_41 = v_17;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
let mut v_21: Arc<String>;
v_21 = __f0;
r_41 = v_21;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_41 = v_25;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
let mut v_29: Arc<String>;
v_29 = __f0;
r_41 = v_29;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
let mut v_33: Arc<String>;
v_33 = __f0;
r_41 = v_33;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
let mut v_37: Arc<String>;
v_37 = __f0;
r_41 = v_37;
}
_ => {
__nm_trap();
}
}
}
return r_41;
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea(mut a0: Tstrata_types_AutomationStep) -> Arc<Vec<Arc<String>>> {
let mut r_45: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_k50fda5f5();
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kc739a5c2();
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kd4dce70d();
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kc25674d9();
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_k9f2620e1();
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_k2a91b011();
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kab5d1a3f();
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kaa865d40();
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_k83d0c7d1();
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kc38f723e();
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_k79895f47();
}
_ => {
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7();
}
}
}
return r_45;
}

fn k_strata_kernel_definitions_step_outputs_074a3eea_k2a91b011__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("messages")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_k2a91b011() -> Arc<Vec<Arc<String>>> { __nm_konst(6522194745922580820u64, "k_strata_kernel_definitions_step_outputs_074a3eea_k2a91b011", k_strata_kernel_definitions_step_outputs_074a3eea_k2a91b011__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_k50fda5f5__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("record")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("version")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_k50fda5f5() -> Arc<Vec<Arc<String>>> { __nm_konst(16344642432594559791u64, "k_strata_kernel_definitions_step_outputs_074a3eea_k50fda5f5", k_strata_kernel_definitions_step_outputs_074a3eea_k50fda5f5__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_k79895f47__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("created")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("changed")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("deleted")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_k79895f47() -> Arc<Vec<Arc<String>>> { __nm_konst(15873262421272340556u64, "k_strata_kernel_definitions_step_outputs_074a3eea_k79895f47", k_strata_kernel_definitions_step_outputs_074a3eea_k79895f47__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_k83d0c7d1__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("members")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("batches")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_k83d0c7d1() -> Arc<Vec<Arc<String>>> { __nm_konst(12895384521725938335u64, "k_strata_kernel_definitions_step_outputs_074a3eea_k83d0c7d1", k_strata_kernel_definitions_step_outputs_074a3eea_k83d0c7d1__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_k9f2620e1__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("item")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_k9f2620e1() -> Arc<Vec<Arc<String>>> { __nm_konst(10111240062403117877u64, "k_strata_kernel_definitions_step_outputs_074a3eea_k9f2620e1", k_strata_kernel_definitions_step_outputs_074a3eea_k9f2620e1__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kaa865d40__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("taken")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kaa865d40() -> Arc<Vec<Arc<String>>> { __nm_konst(17655590703610492075u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kaa865d40", k_strata_kernel_definitions_step_outputs_074a3eea_kaa865d40__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kab5d1a3f__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("delivery")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("status")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kab5d1a3f() -> Arc<Vec<Arc<String>>> { __nm_konst(5547108695968106357u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kab5d1a3f", k_strata_kernel_definitions_step_outputs_074a3eea_kab5d1a3f__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7() -> Arc<Vec<Arc<String>>> { __nm_konst(7304549282510830754u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7", k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kc25674d9__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("message")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kc25674d9() -> Arc<Vec<Arc<String>>> { __nm_konst(7340072779417162310u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kc25674d9", k_strata_kernel_definitions_step_outputs_074a3eea_kc25674d9__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kc38f723e__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("approved")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("by")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kc38f723e() -> Arc<Vec<Arc<String>>> { __nm_konst(12166030955393884118u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kc38f723e", k_strata_kernel_definitions_step_outputs_074a3eea_kc38f723e__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kc739a5c2__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("version")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kc739a5c2() -> Arc<Vec<Arc<String>>> { __nm_konst(11521065738097465807u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kc739a5c2", k_strata_kernel_definitions_step_outputs_074a3eea_kc739a5c2__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kd4dce70d__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("entry_sequence")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("balance")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kd4dce70d() -> Arc<Vec<Arc<String>>> { __nm_konst(8062049867708565522u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kd4dce70d", k_strata_kernel_definitions_step_outputs_074a3eea_kd4dce70d__nm_init) }

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u(mut a0: Tstrata_kernel_definitions_StepCheck, mut a1: Arc<Vec<Tstrata_types_TenantOperationStep>>, mut a2: Tstd_Set_284063f7, mut a3: Tstd_Set_284063f7, mut a4: Arc<Vec<Arc<String>>>) -> Tstd_Tuple3_c152ec2d {
let mut t_0: Tstd_Tuple3_c152ec2d;
let mut t_1: Tstd_Tuple3_c152ec2d;
let mut t_3: u64;
let mut t_4: u64;
t_0 = Tstd_Tuple3_c152ec2d { f_0: a2, f_1: a3, f_2: a4 };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.definitions.steps_problems");
let mut t_2: Tstrata_types_TenantOperationStep;
let mut x_6: Arc<String>;
let mut t_7: u8;
let mut t_8: u8;
let mut r_15: Arc<Vec<Arc<String>>>;
let mut x_16: Arc<Vec<Arc<String>>>;
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_18: u8;
let mut r_24: Arc<Vec<Arc<String>>>;
let mut x_25: Arc<Vec<Arc<String>>>;
let mut r_303: Tstd_Tuple3_c152ec2d;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
x_6 = k_strata_kernel_definitions_step_id_65e9c68b(t_2.clone());
t_7 = k_strata_kernel_definitions_is_param_name_3394175b(x_6.clone());
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_9 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k73e520b8();
t_10 = __nm_cat(a0.f_3.clone(), &*{t_9});
t_11 = k_strata_kernel_debug_str_366768f8(x_6.clone());
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k0f9b824b();
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = { let mut __t = t_1.f_2.clone(); let __v = t_14; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
} else {
r_15 = t_1.f_2.clone();
}
x_16 = r_15;
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_18 = k_std_set_has_d3ea80de_u(t_17, a0.f_4.clone(), x_6.clone());
if (t_18) != 0 {
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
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
let mut v_27: Tstrata_types_ObjectTypeId;
let mut v_28: Tstd_Map_43abfc77;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut x_31: Arc<String>;
let mut t_32: Tstd_Map_8000f1a8;
let mut t_33: Tstrata_kernel_expr_TypeEnv;
let mut x_34: Arc<Vec<Arc<String>>>;
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_36: Tstd_Set_284063f7;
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
let mut v_38: Tstrata_types_ObjectTypeId;
let mut v_39: Tstrata_types_Expr;
let mut v_40: Tstd_Map_43abfc77;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut x_43: Arc<String>;
let mut t_44: Tstd_Map_8000f1a8;
let mut t_45: Tstrata_kernel_expr_TypeEnv;
let mut x_46: Arc<Vec<Arc<String>>>;
let mut t_47: Arc<String>;
let mut t_48: Tstd_Map_8000f1a8;
let mut t_49: Tstrata_kernel_expr_TypeEnv;
let mut x_50: Arc<Vec<Arc<String>>>;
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
let mut v_52: Tstrata_types_ObjectTypeId;
let mut v_53: Tstrata_types_Expr;
v_52 = __f1;
v_53 = __f2;
r_303 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_o0(a0.clone(), x_6, t_1, v_52, x_25, v_53);
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_66: Tstrata_types_TenantOperationPostingOwner;
let mut v_67: Tstrata_types_LedgerUnit;
let mut v_68: Tstd_Option_28e54c83;
let mut v_69: Tstrata_types_Expr;
let mut v_71: Tstd_Option_28e54c83;
v_66 = __f1;
v_67 = __f2;
v_68 = __f3;
v_69 = __f4;
v_71 = __f6;
r_303 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_o1(a0.clone(), x_6, v_67, x_25, v_66, t_1, v_68, v_69, v_71);
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
let mut v_102: Tstrata_types_Expr;
let mut v_103: Arc<String>;
v_102 = __f2;
v_103 = __f3;
r_303 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_o2(a0.clone(), x_6, t_1, x_25, v_102, v_103);
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
let mut v_124: Arc<Vec<Tstrata_types_TenantOperationLeg>>;
let mut v_126: Tstd_Option_28e54c83;
v_124 = __f1;
v_126 = __f3;
r_303 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_o3(a0.clone(), x_6, v_124, x_25, t_1, v_126);
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
let mut v_182: Tstrata_types_Expr;
let mut t_184: Arc<String>;
let mut t_185: Arc<String>;
let mut x_186: Arc<String>;
let mut t_187: Arc<String>;
let mut t_188: Tstd_Map_8000f1a8;
let mut t_189: Tstrata_kernel_expr_TypeEnv;
let mut x_190: Arc<Vec<Arc<String>>>;
v_182 = __f2;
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
let mut v_192: Tstrata_types_ObjectTypeId;
let mut v_193: Tstrata_types_Expr;
let mut v_194: Arc<String>;
let mut t_195: Arc<String>;
let mut t_196: Arc<String>;
let mut x_197: Arc<String>;
let mut x_198: Arc<Vec<Arc<String>>>;
let mut t_199: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_200: Tstd_Set_284063f7;
let mut t_201: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_202: Tstd_Set_284063f7;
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
let mut v_204: Tstrata_types_BranchTest;
let mut v_205: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut v_206: Arc<Vec<Tstrata_types_TenantOperationStep>>;
v_204 = __f1;
v_205 = __f2;
v_206 = __f3;
r_303 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_o4(a0.clone(), x_6, v_204, t_1, x_25, v_205, v_206);
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
let mut v_292: Tstrata_types_SettingId;
let mut v_293: Tstrata_types_OperationSettingLevel;
let mut v_294: Tstrata_types_Expr;
let mut t_295: Arc<String>;
let mut t_296: Arc<String>;
let mut x_297: Arc<String>;
let mut t_298: Arc<String>;
let mut t_299: Tstd_Map_8000f1a8;
let mut t_300: Tstrata_kernel_expr_TypeEnv;
let mut x_301: Arc<Vec<Arc<String>>>;
let mut x_302: Arc<Vec<Arc<String>>>;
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

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_o0(mut a0: Tstrata_kernel_definitions_StepCheck, mut x_6: Arc<String>, mut t_1: Tstd_Tuple3_c152ec2d, mut v_52: Tstrata_types_ObjectTypeId, mut x_25: Arc<Vec<Arc<String>>>, mut v_53: Tstrata_types_Expr) -> Tstd_Tuple3_c152ec2d {
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut x_56: Arc<String>;
let mut t_57: Tstd_Map_43abfc77;
let mut t_58: Tstd_Map_8000f1a8;
let mut t_59: Tstrata_kernel_expr_TypeEnv;
let mut x_60: Arc<Vec<Arc<String>>>;
let mut t_61: Arc<String>;
let mut t_62: Tstd_Map_8000f1a8;
let mut t_63: Tstrata_kernel_expr_TypeEnv;
let mut x_64: Arc<Vec<Arc<String>>>;
let mut r_303: Tstd_Tuple3_c152ec2d;
t_54 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_55 = __nm_cat(a0.f_3, &*{t_54});
x_56 = __nm_cat(t_55, &*{x_6});
t_57 = k_std_map_empty_d25071cb();
t_58 = a0.f_0.f_1.clone();
t_59 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_58 };
x_60 = k_strata_kernel_definitions_written_proble_038c54d6_u(a0.f_0.clone(), x_56.clone(), v_52, t_57, t_59, x_25);
t_61 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k95e946d3();
t_62 = a0.f_0.f_1;
t_63 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2, f_1: t_1.f_0.clone(), f_2: a0.f_1, f_3: t_62 };
x_64 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_60, x_56, t_61, v_53, t_63, 0u8);
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_64 };
return r_303;
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_o1(mut a0: Tstrata_kernel_definitions_StepCheck, mut x_6: Arc<String>, mut v_67: Tstrata_types_LedgerUnit, mut x_25: Arc<Vec<Arc<String>>>, mut v_66: Tstrata_types_TenantOperationPostingOwner, mut t_1: Tstd_Tuple3_c152ec2d, mut v_68: Tstd_Option_28e54c83, mut v_69: Tstrata_types_Expr, mut v_71: Tstd_Option_28e54c83) -> Tstd_Tuple3_c152ec2d {
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut x_74: Arc<String>;
let mut t_75: Tstrata_kernel_definitions_ReferenceCheck;
let mut x_76: Arc<Vec<Arc<String>>>;
let mut r_82: Arc<Vec<Arc<String>>>;
let mut x_83: Arc<Vec<Arc<String>>>;
let mut r_88: Arc<Vec<Arc<String>>>;
let mut x_89: Arc<Vec<Arc<String>>>;
let mut t_90: Arc<String>;
let mut t_91: Tstd_Map_8000f1a8;
let mut t_92: Tstrata_kernel_expr_TypeEnv;
let mut x_93: Arc<Vec<Arc<String>>>;
let mut r_98: Arc<Vec<Arc<String>>>;
let mut x_99: Arc<Vec<Arc<String>>>;
let mut r_303: Tstd_Tuple3_c152ec2d;
t_72 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_73 = __nm_cat(a0.f_3, &*{t_72});
x_74 = __nm_cat(t_73, &*{x_6});
t_75 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u(a0.f_0.clone(), v_67);
x_76 = k_strata_kernel_definitions_report_85b650e6_u(t_75, x_74.clone(), x_25);
{ let __nm_s = v_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationPostingOwner::C2(__f0) => {
let mut v_78: Tstrata_types_Expr;
let mut t_79: Arc<String>;
let mut t_80: Tstd_Map_8000f1a8;
let mut t_81: Tstrata_kernel_expr_TypeEnv;
v_78 = __f0;
t_79 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k47d4b889();
t_80 = a0.f_0.f_1.clone();
t_81 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_80 };
r_82 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_76, x_74.clone(), t_79, v_78, t_81, 0u8);
}
_ => {
r_82 = x_76;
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
let mut v_84: Tstrata_types_Expr;
let mut t_85: Arc<String>;
let mut t_86: Tstd_Map_8000f1a8;
let mut t_87: Tstrata_kernel_expr_TypeEnv;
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
let mut v_94: Tstrata_types_Expr;
let mut t_95: Arc<String>;
let mut t_96: Tstd_Map_8000f1a8;
let mut t_97: Tstrata_kernel_expr_TypeEnv;
v_94 = __f0;
t_95 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k97f94088();
t_96 = a0.f_0.f_1;
t_97 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2, f_1: t_1.f_0.clone(), f_2: a0.f_1, f_3: t_96 };
r_98 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_93, x_74, t_95, v_94, t_97, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_99 = r_98;
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_99 };
return r_303;
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_o2(mut a0: Tstrata_kernel_definitions_StepCheck, mut x_6: Arc<String>, mut t_1: Tstd_Tuple3_c152ec2d, mut x_25: Arc<Vec<Arc<String>>>, mut v_102: Tstrata_types_Expr, mut v_103: Arc<String>) -> Tstd_Tuple3_c152ec2d {
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut x_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Tstd_Map_8000f1a8;
let mut t_109: Tstrata_kernel_expr_TypeEnv;
let mut x_110: Arc<Vec<Arc<String>>>;
let mut t_111: Big;
let mut t_112: Big;
let mut t_113: u8;
let mut r_121: Arc<Vec<Arc<String>>>;
let mut x_122: Arc<Vec<Arc<String>>>;
let mut r_303: Tstd_Tuple3_c152ec2d;
t_104 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_105 = __nm_cat(a0.f_3, &*{t_104});
x_106 = __nm_cat(t_105, &*{x_6});
t_107 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k97f94088();
t_108 = a0.f_0.f_1;
t_109 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2, f_1: t_1.f_0.clone(), f_2: a0.f_1, f_3: t_108 };
x_110 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_25, x_106.clone(), t_107, v_102, t_109, 0u8);
t_111 = k_strata_kernel_limits_MAX_LEDGER_REASON_B_be5c5555(0u8);
t_112 = __nm_bofu(((__nm_sblen(&*{v_103})) as u128));
t_113 = __nm_blt(t_111, t_112);
if (t_113) != 0 {
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Big;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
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
return r_303;
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_o3(mut a0: Tstrata_kernel_definitions_StepCheck, mut x_6: Arc<String>, mut v_124: Arc<Vec<Tstrata_types_TenantOperationLeg>>, mut x_25: Arc<Vec<Arc<String>>>, mut t_1: Tstd_Tuple3_c152ec2d, mut v_126: Tstd_Option_28e54c83) -> Tstd_Tuple3_c152ec2d {
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut x_129: Arc<String>;
let mut t_130: Big;
let mut t_131: Big;
let mut t_132: u8;
let mut t_133: Big;
let mut t_134: Big;
let mut t_135: u8;
let mut t_136: u8;
let mut r_147: Arc<Vec<Arc<String>>>;
let mut x_148: Arc<Vec<Arc<String>>>;
let mut t_149: Arc<Vec<Arc<String>>>;
let mut t_151: u64;
let mut t_152: u64;
let mut x_173: Arc<Vec<Arc<String>>>;
let mut r_178: Arc<Vec<Arc<String>>>;
let mut x_179: Arc<Vec<Arc<String>>>;
let mut r_303: Tstd_Tuple3_c152ec2d;
t_127 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_128 = __nm_cat(a0.f_3, &*{t_127});
x_129 = __nm_cat(t_128, &*{x_6});
t_130 = __nm_bofu((((v_124.len() as u64)) as u128));
t_131 = Big::S(2i64);
t_132 = __nm_blt(t_130, t_131);
t_133 = k_strata_kernel_limits_MAX_LEDGER_TRANSACT_14652963(0u8);
t_134 = __nm_bofu((((v_124.len() as u64)) as u128));
t_135 = __nm_blt(t_133, t_134);
t_136 = ((t_132) | (t_135));
if (t_136) != 0 {
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Big;
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Big;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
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
let mut t_150: Tstrata_types_TenantOperationLeg;
let mut t_154: Tstrata_kernel_definitions_ReferenceCheck;
let mut x_155: Arc<Vec<Arc<String>>>;
let mut r_161: Arc<Vec<Arc<String>>>;
let mut x_162: Arc<Vec<Arc<String>>>;
let mut r_167: Arc<Vec<Arc<String>>>;
let mut x_168: Arc<Vec<Arc<String>>>;
let mut t_169: Arc<String>;
let mut t_170: Tstd_Map_8000f1a8;
let mut t_171: Tstrata_kernel_expr_TypeEnv;
let mut x_172: Arc<Vec<Arc<String>>>;
if ((((t_151) >= (t_152)) as u8)) != 0 {
break 'l_L_153;
} else {
}
t_150 = v_124[__nm_ix(t_151)].clone();
t_154 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u(a0.f_0.clone(), t_150.f_1);
x_155 = k_strata_kernel_definitions_report_85b650e6_u(t_154, x_129.clone(), t_149);
{ let __nm_s = t_150.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationPostingOwner::C2(__f0) => {
let mut v_157: Tstrata_types_Expr;
let mut t_158: Arc<String>;
let mut t_159: Tstd_Map_8000f1a8;
let mut t_160: Tstrata_kernel_expr_TypeEnv;
v_157 = __f0;
t_158 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k47d4b889();
t_159 = a0.f_0.f_1.clone();
t_160 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_159 };
r_161 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_155, x_129.clone(), t_158, v_157, t_160, 0u8);
}
_ => {
r_161 = x_155;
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
let mut v_163: Tstrata_types_Expr;
let mut t_164: Arc<String>;
let mut t_165: Tstd_Map_8000f1a8;
let mut t_166: Tstrata_kernel_expr_TypeEnv;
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
let mut v_174: Tstrata_types_Expr;
let mut t_175: Arc<String>;
let mut t_176: Tstd_Map_8000f1a8;
let mut t_177: Tstrata_kernel_expr_TypeEnv;
v_174 = __f0;
t_175 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k97f94088();
t_176 = a0.f_0.f_1;
t_177 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2, f_1: t_1.f_0.clone(), f_2: a0.f_1, f_3: t_176 };
r_178 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_173, x_129, t_175, v_174, t_177, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_179 = r_178;
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_179 };
return r_303;
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_o4(mut a0: Tstrata_kernel_definitions_StepCheck, mut x_6: Arc<String>, mut v_204: Tstrata_types_BranchTest, mut t_1: Tstd_Tuple3_c152ec2d, mut x_25: Arc<Vec<Arc<String>>>, mut v_205: Arc<Vec<Tstrata_types_TenantOperationStep>>, mut v_206: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Tstd_Tuple3_c152ec2d {
let mut t_207: Arc<String>;
let mut t_208: Arc<String>;
let mut x_209: Arc<String>;
let mut r_224: Arc<Vec<Arc<String>>>;
let mut x_225: Arc<Vec<Arc<String>>>;
let mut t_226: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_227: Arc<Vec<Arc<String>>>;
let mut t_229: u64;
let mut t_230: u64;
let mut x_286: Arc<Vec<Arc<String>>>;
let mut t_287: Tstd_Tuple3_c152ec2d;
let mut x_288: Arc<Vec<Arc<String>>>;
let mut t_289: Tstd_Tuple3_c152ec2d;
let mut x_290: Arc<Vec<Arc<String>>>;
let mut r_303: Tstd_Tuple3_c152ec2d;
t_207 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_208 = __nm_cat(a0.f_3.clone(), &*{t_207});
x_209 = __nm_cat(t_208, &*{x_6});
{ let __nm_s = v_204;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_BranchTest::C0(__f0) => {
let mut v_210: Arc<String>;
let mut t_211: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_212: u8;
let mut t_213: u8;
let mut r_219: Arc<Vec<Arc<String>>>;
v_210 = __f0;
t_211 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_212 = k_std_set_has_d3ea80de_u(t_211, t_1.f_1.clone(), v_210.clone());
t_213 = ((t_212) ^ (1u8));
if (t_213) != 0 {
let mut t_214: Arc<String>;
let mut t_215: Arc<String>;
let mut t_216: Arc<String>;
let mut t_217: Arc<String>;
let mut t_218: Arc<String>;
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
let mut v_220: Tstrata_types_Expr;
let mut t_221: Arc<String>;
let mut t_222: Tstd_Map_8000f1a8;
let mut t_223: Tstrata_kernel_expr_TypeEnv;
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
let mut t_228: Tstrata_types_TenantOperationStep;
let mut r_285: Arc<Vec<Arc<String>>>;
if ((((t_229) >= (t_230)) as u8)) != 0 {
break 'l_L_231;
} else {
}
t_228 = t_226[__nm_ix(t_229)].clone();
{ let __nm_s = t_228.clone();
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
let mut t_265: Arc<String>;
let mut t_266: Arc<String>;
let mut t_267: Arc<String>;
let mut t_268: Arc<String>;
let mut t_269: Arc<String>;
let mut t_270: Arc<String>;
t_265 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k73e520b8();
t_266 = __nm_cat(x_209.clone(), &*{t_265});
t_267 = k_strata_kernel_definitions_step_id_65e9c68b(t_228);
t_268 = __nm_cat(t_266, &*{t_267});
t_269 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_kc6cc8995();
t_270 = __nm_cat(t_268, &*{t_269});
r_285 = { let mut __t = t_227; let __v = t_270; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
let mut t_275: Arc<String>;
let mut t_276: Arc<String>;
let mut t_277: Arc<String>;
let mut t_278: Arc<String>;
let mut t_279: Arc<String>;
let mut t_280: Arc<String>;
t_275 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k73e520b8();
t_276 = __nm_cat(x_209.clone(), &*{t_275});
t_277 = k_strata_kernel_definitions_step_id_65e9c68b(t_228);
t_278 = __nm_cat(t_276, &*{t_277});
t_279 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_kc6cc8995();
t_280 = __nm_cat(t_278, &*{t_279});
r_285 = { let mut __t = t_227; let __v = t_280; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
}
_ => {
r_285 = t_227;
}
}
}
t_227 = r_285;
t_229 = (t_229).wrapping_add(1u64);
}
x_286 = t_227;
t_287 = k_strata_kernel_definitions_steps_problems_37a0d63c_u(a0.clone(), v_205, t_1.f_0.clone(), t_1.f_1.clone(), x_286);
x_288 = t_287.f_2;
t_289 = k_strata_kernel_definitions_steps_problems_37a0d63c_u(a0, v_206, t_1.f_0.clone(), t_1.f_1.clone(), x_288);
x_290 = t_289.f_2;
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_290 };
return r_303;
}

pub fn k_strata_kernel_definitions_successors_6c8b892d(mut a0: Tstrata_types_AutomationStepDef) -> Arc<Vec<Tstrata_types_StepName>> {
let mut r_50: Arc<Vec<Tstrata_types_StepName>>;
let mut x_51: Arc<Vec<Tstrata_types_StepName>>;
let mut r_53: Arc<Vec<Tstrata_types_StepName>>;
let mut x_54: Arc<Vec<Tstrata_types_StepName>>;
let mut r_56: Arc<Vec<Tstrata_types_StepName>>;
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
let mut v_34: Tstrata_types_StepName;
let mut v_35: Tstrata_types_StepName;
let mut t_36: Arc<Vec<Tstrata_types_StepName>>;
let mut t_37: Arc<Vec<Tstrata_types_StepName>>;
v_34 = __f3;
v_35 = __f4;
t_36 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
t_37 = { let mut __t = t_36; let __v = v_34; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
r_50 = { let mut __t = t_37; let __v = v_35; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
let mut v_40: Tstrata_types_StepName;
let mut t_41: Arc<Vec<Tstrata_types_StepName>>;
v_40 = __f2;
t_41 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
r_50 = { let mut __t = t_41; let __v = v_40; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
let mut v_44: Tstrata_types_StepName;
let mut v_45: Tstrata_types_StepName;
let mut t_46: Arc<Vec<Tstrata_types_StepName>>;
let mut t_47: Arc<Vec<Tstrata_types_StepName>>;
v_44 = __f2;
v_45 = __f3;
t_46 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
t_47 = { let mut __t = t_46; let __v = v_44; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
r_50 = { let mut __t = t_47; let __v = v_45; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
_ => {
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
}
}
x_51 = r_50;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_aee9d329::C0 => {
r_53 = x_51;
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
let mut v_52: Tstrata_types_StepName;
v_52 = __f0;
r_53 = { let mut __t = x_51; let __v = v_52; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_54 = r_53;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_aee9d329::C0 => {
r_56 = x_54;
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
let mut v_55: Tstrata_types_StepName;
v_55 = __f0;
r_56 = { let mut __t = x_54; let __v = v_55; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_56;
}

fn k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82__nm_init() -> Arc<Vec<Tstrata_types_StepName>> {
return Arc::new(Vec::<Tstrata_types_StepName>::new());
}

pub fn k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82() -> Arc<Vec<Tstrata_types_StepName>> { __nm_konst(12991985041400338106u64, "k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82", k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82__nm_init) }

pub fn k_strata_kernel_definitions_template_refer_4c76fdfb_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TemplateId) -> Tstrata_kernel_definitions_ReferenceCheck {
let mut r_2: u8;
let mut r_6: u8;
let mut x_7: u8;
let mut t_8: u8;
let mut r_13: Tstd_Option_ac72a09a;
{ let __nm_s = a0.f_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4aadd276::C0 => {
r_2 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_0: Tstd_Map_89c59361;
let mut t_1: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_2 = k_std_map_has_5bd37e71_u(t_1, v_0, a1.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_2) != 0 {
r_6 = 1u8;
} else {
let mut r_5: u8;
{ let __nm_s = a0.f_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08182db2::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_3: Tstd_Map_6067714f;
let mut t_4: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_3 = __f0;
t_4 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_5 = k_std_map_has_ed48918e_u(t_4, v_3, a1.clone());
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
}
x_7 = r_6;
t_8 = ((x_7) ^ (1u8));
if (t_8) != 0 {
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
t_9 = k_strata_kernel_definitions_template_refer_4c76fdfb_u_keec721f3();
t_10 = __nm_cat(t_9, &*{a1.f_0});
t_11 = k_strata_kernel_definitions_template_refer_4c76fdfb_u_k74eb95a7();
t_12 = __nm_cat(t_10, &*{t_11});
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_12)) };
} else {
r_13 = k_strata_kernel_definitions_template_refer_4c76fdfb_u_kb15d27e6();
}
return Tstrata_kernel_definitions_ReferenceCheck { v: Arc::new(__nm_Tstrata_kernel_definitions_ReferenceCheck::C0(r_13)) };
}

fn k_strata_kernel_definitions_template_refer_4c76fdfb_u_k74eb95a7__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the tenant does not define"));
}

pub fn k_strata_kernel_definitions_template_refer_4c76fdfb_u_k74eb95a7() -> Arc<String> { __nm_konst(2745215008158244665u64, "k_strata_kernel_definitions_template_refer_4c76fdfb_u_k74eb95a7", k_strata_kernel_definitions_template_refer_4c76fdfb_u_k74eb95a7__nm_init) }

fn k_strata_kernel_definitions_template_refer_4c76fdfb_u_kb15d27e6__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_definitions_template_refer_4c76fdfb_u_kb15d27e6() -> Tstd_Option_ac72a09a { __nm_konst(17272093826472298802u64, "k_strata_kernel_definitions_template_refer_4c76fdfb_u_kb15d27e6", k_strata_kernel_definitions_template_refer_4c76fdfb_u_kb15d27e6__nm_init) }

fn k_strata_kernel_definitions_template_refer_4c76fdfb_u_keec721f3__nm_init() -> Arc<String> {
return Arc::new(String::from("names template "));
}

pub fn k_strata_kernel_definitions_template_refer_4c76fdfb_u_keec721f3() -> Arc<String> { __nm_konst(9058098656237079203u64, "k_strata_kernel_definitions_template_refer_4c76fdfb_u_keec721f3", k_strata_kernel_definitions_template_refer_4c76fdfb_u_keec721f3__nm_init) }

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Set_a4e5261e, mut a2: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_1: Arc<Vec<Tstrata_types_TriggerDef>>;
let mut x_2: Arc<Vec<Tstrata_types_TriggerDef>>;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_15: Arc<Vec<Arc<String>>>;
let mut x_16: Arc<Vec<Arc<String>>>;
let mut t_17: Arc<Vec<Arc<String>>>;
let mut t_19: u64;
let mut t_20: u64;
{ let __nm_s = a0.f_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_1 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k433e78a7();
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
let mut v_0: Tstd_Map_a25d6b91;
v_0 = __f0.clone();
r_1 = k_std_map_values_bef05adb(v_0);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = k_strata_kernel_limits_MAX_TRIGGERS_2a438558(0u8);
t_4 = __nm_bofu((((x_2.len() as u64)) as u128));
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
let mut t_6: Arc<String>;
let mut t_7: Big;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Big;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_6 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k1cf9657a();
t_7 = __nm_bofu((((x_2.len() as u64)) as u128));
t_8 = __nm_bdec(t_7);
t_9 = __nm_cat(t_6, &*{t_8});
t_10 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k799819b1();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = k_strata_kernel_limits_MAX_TRIGGERS_2a438558(0u8);
t_13 = __nm_bdec(t_12);
t_14 = __nm_cat(t_11, &*{t_13});
r_15 = { let mut __t = a2; let __v = t_14; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_15 = a2;
}
x_16 = r_15;
t_17 = x_16;
t_19 = 0u64;
t_20 = (x_2.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.definitions.trigger_problems");
let mut t_18: Tstrata_types_TriggerDef;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut x_24: Arc<String>;
let mut r_27: u8;
let mut x_28: u8;
let mut t_29: u8;
let mut r_34: Arc<Vec<Arc<String>>>;
let mut x_35: Arc<Vec<Arc<String>>>;
let mut x_36: Arc<Vec<Arc<String>>>;
let mut r_99: Tstd_Tuple2_4f77ba47;
let mut x_100: Tstd_Tuple2_4f77ba47;
let mut r_105: Arc<Vec<Arc<String>>>;
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = x_2[__nm_ix(t_19)].clone();
t_22 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_kfe927621();
t_23 = t_18.f_0.f_0;
x_24 = __nm_cat(t_22, &*{t_23});
{ let __nm_s = a0.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_27 = 0u8;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
let mut v_25: Tstd_Map_2d8a65c3;
let mut t_26: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
r_27 = k_std_map_has_c4ce051a_u(t_26, v_25, t_18.f_3.clone());
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
t_29 = ((x_28) ^ (1u8));
if (t_29) != 0 {
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
t_30 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k2fc47815();
t_31 = __nm_cat(x_24.clone(), &*{t_30});
t_32 = t_18.f_3.f_0;
t_33 = __nm_cat(t_31, &*{t_32});
r_34 = { let mut __t = t_17; let __v = t_33; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_34 = t_17;
}
x_35 = r_34;
x_36 = k_strata_kernel_definitions_event_referenc_a2a1bcfd_u(a0.clone(), t_18.f_1.clone(), x_24.clone(), x_35);
{ let __nm_s = t_18.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
let mut v_37: Tstrata_types_ObjectTypeId;
let mut t_38: Tstd_Map_32c06dab;
let mut x_39: Tstd_Tuple2_bec4c5af;
let mut t_40: u8;
let mut r_44: Arc<Vec<Arc<String>>>;
v_37 = __f0.clone();
t_38 = k_std_map_empty_709d5aea();
x_39 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0.clone(), v_37.clone(), t_38);
t_40 = ((x_39.f_1) ^ (1u8));
if (t_40) != 0 {
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
t_41 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4();
t_42 = __nm_cat(x_24.clone(), &*{t_41});
t_43 = __nm_cat(t_42, &*{v_37.f_0});
r_44 = { let mut __t = x_36; let __v = t_43; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_44 = x_36;
}
r_99 = Tstd_Tuple2_4f77ba47 { f_0: x_39.f_0, f_1: r_44 };
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
let mut v_45: Tstrata_types_ObjectTypeId;
let mut v_46: Tstd_Option_ac72a09a;
let mut t_47: Tstd_Map_32c06dab;
let mut x_48: Tstd_Tuple2_bec4c5af;
let mut t_49: u8;
let mut r_53: Arc<Vec<Arc<String>>>;
let mut x_54: Arc<Vec<Arc<String>>>;
let mut r_76: Arc<Vec<Arc<String>>>;
v_45 = __f0.clone();
v_46 = __f1.clone();
t_47 = k_std_map_empty_709d5aea();
x_48 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0.clone(), v_45.clone(), t_47);
t_49 = ((x_48.f_1.clone()) ^ (1u8));
if (t_49) != 0 {
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
t_50 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4();
t_51 = __nm_cat(x_24.clone(), &*{t_50});
t_52 = __nm_cat(t_51, &*{v_45.f_0.clone()});
r_53 = { let mut __t = x_36; let __v = t_52; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_53 = x_36;
}
x_54 = r_53;
if (x_48.f_1) != 0 {
let mut r_75: Arc<Vec<Arc<String>>>;
{ let __nm_s = v_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_75 = x_54;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_55: Arc<String>;
let mut t_64: Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>;
let mut t_65: Arc<Vec<Tstrata_types_WorkflowDef>>;
let mut x_66: u8;
let mut t_67: u8;
let mut r_74: Arc<Vec<Arc<String>>>;
v_55 = __f0;
t_64 = { let __c0 = v_45.clone(); let __c1 = v_55.clone(); (Arc::new(move |_a0: Tstrata_types_WorkflowDef| -> u8 { k_strata_kernel_definitions_trigger_proble_a04cafc6_u_l_56(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>) };
t_65 = k_std_map_values_c92b1204(a0.f_7.clone());
x_66 = k_std_array_any_9f370724_u(t_64, t_65);
t_67 = ((x_66) ^ (1u8));
if (t_67) != 0 {
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
t_68 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ka218cac2();
t_69 = __nm_cat(x_24.clone(), &*{t_68});
t_70 = __nm_cat(t_69, &*{v_45.f_0});
t_71 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k9888720a();
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = __nm_cat(t_72, &*{v_55});
r_74 = { let mut __t = x_54; let __v = t_73; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_74 = x_54;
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
r_76 = x_54;
}
r_99 = Tstd_Tuple2_4f77ba47 { f_0: x_48.f_0, f_1: r_76 };
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
let mut v_77: Tstrata_types_ObjectTypeId;
let mut t_78: Tstd_Map_32c06dab;
let mut x_79: Tstd_Tuple2_bec4c5af;
let mut t_80: u8;
let mut r_84: Arc<Vec<Arc<String>>>;
v_77 = __f0.clone();
t_78 = k_std_map_empty_709d5aea();
x_79 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0.clone(), v_77.clone(), t_78);
t_80 = ((x_79.f_1) ^ (1u8));
if (t_80) != 0 {
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
t_81 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4();
t_82 = __nm_cat(x_24.clone(), &*{t_81});
t_83 = __nm_cat(t_82, &*{v_77.f_0});
r_84 = { let mut __t = x_36; let __v = t_83; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_84 = x_36;
}
r_99 = Tstd_Tuple2_4f77ba47 { f_0: x_79.f_0, f_1: r_84 };
}
_ => {
let mut t_86: Tstd_Map_32c06dab;
t_86 = k_std_map_empty_709d5aea();
r_99 = Tstd_Tuple2_4f77ba47 { f_0: t_86, f_1: x_36 };
}
}
}
x_100 = r_99;
{ let __nm_s = t_18.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_105 = x_100.f_1;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_101: Tstrata_types_Expr;
let mut t_102: Arc<String>;
let mut t_103: Tstd_Set_284063f7;
let mut t_104: Tstrata_kernel_expr_TypeEnv;
v_101 = __f0;
t_102 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ke9d8732a();
t_103 = k_strata_kernel_definitions_event_params_5bae2f93(t_18.f_1);
t_104 = Tstrata_kernel_expr_TypeEnv { f_0: x_100.f_0, f_1: t_103, f_2: a1.clone(), f_3: a0.f_1.clone() };
r_105 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_100.f_1, x_24, t_102, v_101, t_104, 1u8);
}
_ => {
__nm_trap();
}
}
}
t_17 = r_105;
t_19 = (t_19).wrapping_add(1u64);
}
return t_17;
}

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k1cf9657a__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k1cf9657a() -> Arc<String> { __nm_konst(6148273751558617208u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k1cf9657a", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k1cf9657a__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k2fc47815__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown automation "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k2fc47815() -> Arc<String> { __nm_konst(6261680943466747733u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k2fc47815", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k2fc47815__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k433e78a7__nm_init() -> Arc<Vec<Tstrata_types_TriggerDef>> {
return Arc::new(Vec::<Tstrata_types_TriggerDef>::new());
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k433e78a7() -> Arc<Vec<Tstrata_types_TriggerDef>> { __nm_konst(8948570338557384578u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k433e78a7", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k433e78a7__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown object type "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4() -> Arc<String> { __nm_konst(7690330087751584671u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k799819b1__nm_init() -> Arc<String> {
return Arc::new(String::from(" triggers is more than the maximum of "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k799819b1() -> Arc<String> { __nm_konst(5756455355135306059u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k799819b1", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k799819b1__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k9888720a__nm_init() -> Arc<String> {
return Arc::new(String::from(" has a transition "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k9888720a() -> Arc<String> { __nm_konst(12918431517910661825u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k9888720a", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k9888720a__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ka218cac2__nm_init() -> Arc<String> {
return Arc::new(String::from(": no workflow of "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ka218cac2() -> Arc<String> { __nm_konst(1449623982611749368u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ka218cac2", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ka218cac2__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ke9d8732a__nm_init() -> Arc<String> {
return Arc::new(String::from("condition"));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ke9d8732a() -> Arc<String> { __nm_konst(3524217257283224607u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ke9d8732a", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ke9d8732a__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_kfe927621__nm_init() -> Arc<String> {
return Arc::new(String::from("trigger "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_kfe927621() -> Arc<String> { __nm_konst(4244592937762164920u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_kfe927621", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_kfe927621__nm_init) }

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_l_56(mut cp_57: Tstrata_types_ObjectTypeId, mut cp_61: Arc<String>, mut a0: Tstrata_types_WorkflowDef) -> u8 {
let mut t_58: u8;
let mut t_62: Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>;
let mut t_63: u8;
t_58 = k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_1, cp_57);
t_62 = { let __c0 = cp_61; (Arc::new(move |_a0: Tstrata_types_WorkflowTransition| -> u8 { k_strata_kernel_definitions_trigger_proble_a04cafc6_u_l_59(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>) };
t_63 = k_std_array_any_72c0b847_u(t_62, a0.f_4);
return ((t_58) & (t_63));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_l_59(mut cp_60: Arc<String>, mut a0: Tstrata_types_WorkflowTransition) -> u8 {
return __nm_seq(&*{a0.f_0}, &*{cp_60});
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstrata_types_UniqueDef>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_strata_kernel_definitions_uniques_78652d1e(a0.clone());
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.definitions.unique_problems");
let mut t_2: Tstrata_types_UniqueDef;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut x_10: Arc<String>;
let mut x_11: Big;
let mut t_12: Big;
let mut t_13: u8;
let mut t_14: Big;
let mut t_15: u8;
let mut t_16: u8;
let mut t_17: u8;
let mut r_24: Arc<Vec<Arc<String>>>;
let mut x_25: Arc<Vec<Arc<String>>>;
let mut t_26: Arc<Vec<Arc<String>>>;
let mut t_28: u64;
let mut t_29: u64;
let mut x_51: Arc<Vec<Arc<String>>>;
let mut t_52: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_53: Tstd_Set_9f8c6afd;
let mut t_54: Big;
let mut t_55: u8;
let mut r_58: Arc<Vec<Arc<String>>>;
let mut x_59: Arc<Vec<Arc<String>>>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: u8;
let mut r_65: Arc<Vec<Arc<String>>>;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_6 = a0.f_0.f_0.clone();
t_7 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_k0579eaec();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = t_2.f_0.f_0;
x_10 = __nm_cat(t_8, &*{t_9});
x_11 = __nm_bofu((((t_2.f_1.len() as u64)) as u128));
t_12 = k_strata_kernel_limits_MIN_UNIQUE_FIELDS_6545d3e7(0u8);
t_13 = __nm_ble(t_12, x_11.clone());
t_14 = k_strata_kernel_limits_MAX_UNIQUE_FIELDS_52abc6d1(0u8);
t_15 = __nm_ble(x_11.clone(), t_14);
t_16 = ((t_13) & (t_15));
t_17 = ((t_16) ^ (1u8));
if (t_17) != 0 {
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
t_18 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_kefe51f9d();
t_19 = __nm_cat(x_10.clone(), &*{t_18});
t_20 = __nm_bdec(x_11.clone());
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_kb3b74fa4();
t_23 = __nm_cat(t_21, &*{t_22});
r_24 = { let mut __t = t_1; let __v = t_23; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
} else {
r_24 = t_1;
}
x_25 = r_24;
t_26 = x_25;
t_28 = 0u64;
t_29 = (t_2.f_1.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.definitions.unique_problems");
let mut t_27: Tstrata_types_FieldId;
let mut t_31: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_32: Tstd_Option_0e9265c3;
let mut r_50: Arc<Vec<Arc<String>>>;
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = t_2.f_1[__nm_ix(t_28)].clone();
t_31 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_32 = k_std_map_get_57f6cd71_u(t_31, a0.f_2.clone(), t_27.clone());
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
t_33 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_k065e0aa7();
t_34 = __nm_cat(x_10.clone(), &*{t_33});
t_35 = __nm_cat(t_34, &*{t_27.f_0});
r_50 = { let mut __t = t_26; let __v = t_35; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_36: Tstrata_types_FieldDef;
let mut r_43: u8;
let mut r_49: Arc<Vec<Arc<String>>>;
v_36 = __f0;
{ let __nm_s = v_36.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C5(__f0) => {
r_43 = 1u8;
}
_ => {
r_43 = 0u8;
}
}
}
if (r_43) != 0 {
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
t_44 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_k2222b963();
t_45 = __nm_cat(x_10.clone(), &*{t_44});
t_46 = __nm_cat(t_45, &*{t_27.f_0});
t_47 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_k9a340d30();
t_48 = __nm_cat(t_46, &*{t_47});
r_49 = { let mut __t = t_26; let __v = t_48; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
} else {
r_49 = t_26;
}
r_50 = r_49;
}
_ => {
__nm_trap();
}
}
}
t_26 = r_50;
t_28 = (t_28).wrapping_add(1u64);
}
x_51 = t_26;
t_52 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_53 = k_std_set_of_array_9490bc44_u(t_52, t_2.f_1);
t_54 = k_std_set_size_ba4be943(t_53);
t_55 = __nm_blt(t_54, x_11);
if (t_55) != 0 {
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
t_56 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_ka0cb5722();
t_57 = __nm_cat(x_10.clone(), &*{t_56});
r_58 = { let mut __t = x_51; let __v = t_57; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
} else {
r_58 = x_51;
}
x_59 = r_58;
t_60 = k_std_str_trim_f3b21b62(t_2.f_2);
t_61 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_k41e0b59d();
t_62 = __nm_seq(&*{t_60}, &*{t_61});
if (t_62) != 0 {
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
t_63 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_k630228ea();
t_64 = __nm_cat(x_10, &*{t_63});
r_65 = { let mut __t = x_59; let __v = t_64; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
} else {
r_65 = x_59;
}
t_1 = r_65;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k0579eaec__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k0579eaec() -> Arc<String> { __nm_konst(7895034072091270357u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_k0579eaec", k_strata_kernel_definitions_unique_problem_c2f2131d_u_k0579eaec__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k065e0aa7__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown field "));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k065e0aa7() -> Arc<String> { __nm_konst(16164536779168119982u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_k065e0aa7", k_strata_kernel_definitions_unique_problem_c2f2131d_u_k065e0aa7__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k2222b963__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k2222b963() -> Arc<String> { __nm_konst(16056818328040479008u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_k2222b963", k_strata_kernel_definitions_unique_problem_c2f2131d_u_k2222b963__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k41e0b59d__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k41e0b59d() -> Arc<String> { __nm_konst(16894410778801896374u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_k41e0b59d", k_strata_kernel_definitions_unique_problem_c2f2131d_u_k41e0b59d__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k630228ea__nm_init() -> Arc<String> {
return Arc::new(String::from(": a unique constraint needs a message"));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k630228ea() -> Arc<String> { __nm_konst(5115434507424549208u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_k630228ea", k_strata_kernel_definitions_unique_problem_c2f2131d_u_k630228ea__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k9a340d30__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a list field"));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k9a340d30() -> Arc<String> { __nm_konst(10548600532509674734u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_k9a340d30", k_strata_kernel_definitions_unique_problem_c2f2131d_u_k9a340d30__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_ka0cb5722__nm_init() -> Arc<String> {
return Arc::new(String::from(": names a field twice"));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_ka0cb5722() -> Arc<String> { __nm_konst(2322414244284064152u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_ka0cb5722", k_strata_kernel_definitions_unique_problem_c2f2131d_u_ka0cb5722__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_kb3b74fa4__nm_init() -> Arc<String> {
return Arc::new(String::from(" fields, not two to four"));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_kb3b74fa4() -> Arc<String> { __nm_konst(16179000659951808013u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_kb3b74fa4", k_strata_kernel_definitions_unique_problem_c2f2131d_u_kb3b74fa4__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_kefe51f9d__nm_init() -> Arc<String> {
return Arc::new(String::from(": a unique constraint names "));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_kefe51f9d() -> Arc<String> { __nm_konst(11699613501235737463u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_kefe51f9d", k_strata_kernel_definitions_unique_problem_c2f2131d_u_kefe51f9d__nm_init) }

pub fn k_strata_kernel_definitions_written_proble_038c54d6_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstd_Map_43abfc77, mut a4: Tstrata_kernel_expr_TypeEnv, mut a5: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_c840c1c2;
let mut r_20: Arc<Vec<Arc<String>>>;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a2.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
t_2 = k_strata_kernel_definitions_written_proble_038c54d6_u_k3934271d();
t_3 = __nm_cat(t_2, &*{a2.f_0});
t_4 = __nm_cat(a1, &*{t_3});
r_20 = { let mut __t = a5; let __v = t_4; __nm_push("strata.kernel.definitions.written_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_5: Tstrata_types_ObjectTypeDef;
let mut t_6: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_7: Arc<Vec<Arc<String>>>;
let mut t_9: u64;
let mut t_10: u64;
v_5 = __f0;
t_6 = k_std_map_entries_72a575c4(a3);
t_7 = a5;
t_9 = 0u64;
t_10 = (t_6.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.definitions.written_problems");
let mut t_8: Tstd_Tuple2_a2ca5eaf;
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_13: u8;
let mut r_18: Arc<Vec<Arc<String>>>;
let mut t_19: Arc<String>;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_6[__nm_ix(t_9)].clone();
t_12 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_13 = k_std_map_has_e02d1ba1_u(t_12, v_5.f_2.clone(), t_8.f_0.clone());
if (t_13) != 0 {
r_18 = t_7;
} else {
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
t_14 = k_strata_kernel_definitions_written_proble_038c54d6_u_k7dba5c3c();
t_15 = t_8.f_0.f_0.clone();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = __nm_cat(a1.clone(), &*{t_16});
r_18 = { let mut __t = t_7; let __v = t_17; __nm_push("strata.kernel.definitions.written_problems", &mut __t, __v); __t };
}
t_19 = t_8.f_0.f_0;
t_7 = k_strata_kernel_definitions_check_expr_f11bd369_u(r_18, a1.clone(), t_19, t_8.f_1, a4.clone(), 0u8);
t_9 = (t_9).wrapping_add(1u64);
}
r_20 = t_7;
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

fn k_strata_kernel_definitions_written_proble_038c54d6_u_k3934271d__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown object type "));
}

pub fn k_strata_kernel_definitions_written_proble_038c54d6_u_k3934271d() -> Arc<String> { __nm_konst(14333459519102597443u64, "k_strata_kernel_definitions_written_proble_038c54d6_u_k3934271d", k_strata_kernel_definitions_written_proble_038c54d6_u_k3934271d__nm_init) }

fn k_strata_kernel_definitions_written_proble_038c54d6_u_k7dba5c3c__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown field "));
}

pub fn k_strata_kernel_definitions_written_proble_038c54d6_u_k7dba5c3c() -> Arc<String> { __nm_konst(15254308552913768641u64, "k_strata_kernel_definitions_written_proble_038c54d6_u_k7dba5c3c", k_strata_kernel_definitions_written_proble_038c54d6_u_k7dba5c3c__nm_init) }

pub fn k_strata_kernel_duties_MAX_SEPARATIONS_48621ed0(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_duties_problems_53753172_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_145: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0.f_24.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a89b1db4::C0 => {
r_145 = a1;
}
__nm_Tstd_Option_a89b1db4::C1(__f0) => {
let mut v_0: Tstd_Map_f76c967d;
v_0 = __f0.clone();
r_145 = k_strata_kernel_duties_problems_53753172_u_o0(v_0, a0, a1);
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

pub fn k_strata_kernel_duties_problems_53753172_u_o0(mut v_0: Tstd_Map_f76c967d, mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_14: Arc<Vec<Arc<String>>>;
let mut t_15: Arc<Vec<Tstd_Tuple2_88be949b>>;
let mut t_16: Arc<Vec<Arc<String>>>;
let mut t_17: Arc<Vec<Arc<String>>>;
let mut t_19: u64;
let mut t_20: u64;
let mut t_144: Arc<Vec<Arc<String>>>;
let mut r_145: Arc<Vec<Arc<String>>>;
t_1 = k_strata_kernel_duties_MAX_SEPARATIONS_48621ed0(0u8);
t_2 = k_std_map_size_5f135411(v_0.clone());
t_3 = __nm_blt(t_1, t_2);
if (t_3) != 0 {
r_14 = k_strata_kernel_duties_problems_53753172_u_o3(v_0.clone());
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
let mut t_18: Tstd_Tuple2_88be949b;
let mut t_22: Tstrata_types_SeparationId;
let mut t_23: u8;
let mut t_24: u8;
let mut r_33: Arc<Vec<Arc<String>>>;
let mut t_36: Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8>;
let mut t_37: Arc<Vec<Tstrata_kernel_duties_Separation>>;
let mut t_38: u8;
let mut r_45: Arc<Vec<Arc<String>>>;
let mut t_46: Tstrata_types_CapabilityName;
let mut t_47: Tstrata_types_CapabilityName;
let mut t_48: u8;
let mut r_59: Arc<Vec<Arc<String>>>;
let mut t_60: Tstrata_types_CapabilityName;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: u8;
let mut r_87: Arc<Vec<Arc<String>>>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: u8;
let mut r_98: Arc<Vec<Arc<String>>>;
let mut t_99: Arc<Vec<Arc<String>>>;
let mut t_100: Tstrata_types_CapabilityName;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: u8;
let mut r_127: Arc<Vec<Arc<String>>>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: u8;
let mut r_138: Arc<Vec<Arc<String>>>;
let mut t_139: Arc<Vec<Arc<String>>>;
let mut t_140: Arc<Vec<Arc<String>>>;
let mut t_141: Arc<Vec<Arc<String>>>;
let mut t_142: Arc<Vec<Arc<String>>>;
let mut t_143: Arc<Vec<Arc<String>>>;
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = t_15[__nm_ix(t_19)].clone();
t_22 = t_18.f_1.f_0.clone();
t_23 = k_strata_types_SeparationId_eq_c67f834d_u(t_18.f_0.clone(), t_22);
t_24 = ((t_23) ^ (1u8));
if (t_24) != 0 {
r_33 = k_strata_kernel_duties_problems_53753172_u_o4(t_18.clone());
} else {
r_33 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
t_36 = { let __c0 = t_18.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_duties_Separation| -> u8 { k_strata_kernel_duties_problems_53753172_u_l_34(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8>) };
t_37 = k_strata_kernel_duties_SEPARATIONS_54ab75b5(0u8);
t_38 = k_std_array_any_59c014e0_u(t_36, t_37);
if (t_38) != 0 {
r_45 = k_strata_kernel_duties_problems_53753172_u_o5(t_18.clone());
} else {
r_45 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
t_46 = t_18.f_1.f_1.clone();
t_47 = t_18.f_1.f_3.clone();
t_48 = k_strata_types_CapabilityName_eq_6c4686b9_u(t_46, t_47);
if (t_48) != 0 {
r_59 = k_strata_kernel_duties_problems_53753172_u_o6(t_18.clone());
} else {
r_59 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
t_60 = t_18.f_1.f_1.clone();
t_61 = k_std_str_trim_f3b21b62(t_60.f_0);
t_62 = k_strata_kernel_duties_problems_53753172_u_kae65ac1b();
t_63 = k_std_eq_str_3d2bf7a2_u(t_61, t_62);
if (t_63) != 0 {
r_87 = k_strata_kernel_duties_problems_53753172_u_o7(t_18.clone());
} else {
r_87 = k_strata_kernel_duties_problems_53753172_u_o1(t_18.clone(), a0.clone());
}
t_88 = t_18.f_1.f_2.clone();
t_89 = k_std_str_trim_f3b21b62(t_88);
t_90 = k_strata_kernel_duties_problems_53753172_u_kae65ac1b();
t_91 = k_std_eq_str_3d2bf7a2_u(t_89, t_90);
if (t_91) != 0 {
r_98 = k_strata_kernel_duties_problems_53753172_u_o8(t_18.clone());
} else {
r_98 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
t_99 = k_std_array_concat_2da9cacc_u(r_87, r_98);
t_100 = t_18.f_1.f_3.clone();
t_101 = k_std_str_trim_f3b21b62(t_100.f_0);
t_102 = k_strata_kernel_duties_problems_53753172_u_kae65ac1b();
t_103 = k_std_eq_str_3d2bf7a2_u(t_101, t_102);
if (t_103) != 0 {
r_127 = k_strata_kernel_duties_problems_53753172_u_o9(t_18.clone());
} else {
r_127 = k_strata_kernel_duties_problems_53753172_u_o2(t_18.clone(), a0.clone());
}
t_128 = t_18.f_1.f_4.clone();
t_129 = k_std_str_trim_f3b21b62(t_128);
t_130 = k_strata_kernel_duties_problems_53753172_u_kae65ac1b();
t_131 = k_std_eq_str_3d2bf7a2_u(t_129, t_130);
if (t_131) != 0 {
r_138 = k_strata_kernel_duties_problems_53753172_u_o10(t_18);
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
return r_145;
}

pub fn k_strata_kernel_duties_problems_53753172_u_o1(mut t_18: Tstd_Tuple2_88be949b, mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>> {
let mut t_70: Tstrata_types_CapabilityName;
let mut t_71: u8;
let mut t_72: Tstrata_types_CapabilityName;
let mut t_73: u8;
let mut t_74: u8;
let mut t_75: u8;
let mut r_86: Arc<Vec<Arc<String>>>;
let mut r_87: Arc<Vec<Arc<String>>>;
t_70 = t_18.f_1.f_1.clone();
t_71 = k_strata_kernel_capabilities_is_product_fo_509ee255(t_70.f_0);
t_72 = t_18.f_1.f_1.clone();
t_73 = k_strata_kernel_capabilities_is_declared_8719de03_u(a0, t_72.f_0);
t_74 = ((t_73) ^ (1u8));
t_75 = ((t_71) & (t_74));
if (t_75) != 0 {
let mut t_76: Arc<Vec<Arc<String>>>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Tstrata_types_CapabilityName;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
t_76 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_77 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_78 = t_18.f_0.f_0;
t_79 = __nm_cat(t_77, &*{t_78});
t_80 = k_strata_kernel_duties_problems_53753172_u_kaaba4cfc();
t_81 = t_18.f_1.f_1;
t_82 = k_strata_kernel_duties_problems_53753172_u_kd9be9c2b();
t_83 = __nm_cat(t_81.f_0, &*{t_82});
t_84 = __nm_cat(t_80, &*{t_83});
t_85 = __nm_cat(t_79, &*{t_84});
r_86 = { let mut __t = t_76; let __v = t_85; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_86 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
r_87 = r_86;
return r_87;
}

pub fn k_strata_kernel_duties_problems_53753172_u_o10(mut t_18: Tstd_Tuple2_88be949b) -> Arc<Vec<Arc<String>>> {
let mut t_132: Arc<Vec<Arc<String>>>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut r_138: Arc<Vec<Arc<String>>>;
t_132 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_133 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_134 = t_18.f_0.f_0;
t_135 = __nm_cat(t_133, &*{t_134});
t_136 = k_strata_kernel_duties_problems_53753172_u_k8d73ebf3();
t_137 = __nm_cat(t_135, &*{t_136});
r_138 = { let mut __t = t_132; let __v = t_137; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
return r_138;
}

pub fn k_strata_kernel_duties_problems_53753172_u_o2(mut t_18: Tstd_Tuple2_88be949b, mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>> {
let mut t_110: Tstrata_types_CapabilityName;
let mut t_111: u8;
let mut t_112: Tstrata_types_CapabilityName;
let mut t_113: u8;
let mut t_114: u8;
let mut t_115: u8;
let mut r_126: Arc<Vec<Arc<String>>>;
let mut r_127: Arc<Vec<Arc<String>>>;
t_110 = t_18.f_1.f_3.clone();
t_111 = k_strata_kernel_capabilities_is_product_fo_509ee255(t_110.f_0);
t_112 = t_18.f_1.f_3.clone();
t_113 = k_strata_kernel_capabilities_is_declared_8719de03_u(a0, t_112.f_0);
t_114 = ((t_113) ^ (1u8));
t_115 = ((t_111) & (t_114));
if (t_115) != 0 {
let mut t_116: Arc<Vec<Arc<String>>>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Tstrata_types_CapabilityName;
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
t_116 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_117 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_118 = t_18.f_0.f_0;
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = k_strata_kernel_duties_problems_53753172_u_kaaba4cfc();
t_121 = t_18.f_1.f_3;
t_122 = k_strata_kernel_duties_problems_53753172_u_kd9be9c2b();
t_123 = __nm_cat(t_121.f_0, &*{t_122});
t_124 = __nm_cat(t_120, &*{t_123});
t_125 = __nm_cat(t_119, &*{t_124});
r_126 = { let mut __t = t_116; let __v = t_125; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_126 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
r_127 = r_126;
return r_127;
}

pub fn k_strata_kernel_duties_problems_53753172_u_o3(mut v_0: Tstd_Map_f76c967d) -> Arc<Vec<Arc<String>>> {
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_5: Arc<String>;
let mut t_6: Big;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Big;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut r_14: Arc<Vec<Arc<String>>>;
t_4 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_5 = k_strata_kernel_duties_problems_53753172_u_k854cf8a3();
t_6 = k_std_map_size_5f135411(v_0);
t_7 = __nm_bdec(t_6);
t_8 = k_strata_kernel_duties_problems_53753172_u_k72e089ec();
t_9 = k_strata_kernel_duties_MAX_SEPARATIONS_48621ed0(0u8);
t_10 = __nm_bdec(t_9);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = __nm_cat(t_7, &*{t_11});
t_13 = __nm_cat(t_5, &*{t_12});
r_14 = { let mut __t = t_4; let __v = t_13; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
return r_14;
}

pub fn k_strata_kernel_duties_problems_53753172_u_o4(mut t_18: Tstd_Tuple2_88be949b) -> Arc<Vec<Arc<String>>> {
let mut t_25: Arc<Vec<Arc<String>>>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Tstrata_types_SeparationId;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut r_33: Arc<Vec<Arc<String>>>;
t_25 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_26 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_27 = t_18.f_0.f_0;
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = k_strata_kernel_duties_problems_53753172_u_k540762bd();
t_30 = t_18.f_1.f_0;
t_31 = __nm_cat(t_29, &*{t_30.f_0});
t_32 = __nm_cat(t_28, &*{t_31});
r_33 = { let mut __t = t_25; let __v = t_32; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
return r_33;
}

pub fn k_strata_kernel_duties_problems_53753172_u_o5(mut t_18: Tstd_Tuple2_88be949b) -> Arc<Vec<Arc<String>>> {
let mut t_39: Arc<Vec<Arc<String>>>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut r_45: Arc<Vec<Arc<String>>>;
t_39 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_40 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_41 = t_18.f_0.f_0;
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_duties_problems_53753172_u_k7bb28ea4();
t_44 = __nm_cat(t_42, &*{t_43});
r_45 = { let mut __t = t_39; let __v = t_44; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
return r_45;
}

pub fn k_strata_kernel_duties_problems_53753172_u_o6(mut t_18: Tstd_Tuple2_88be949b) -> Arc<Vec<Arc<String>>> {
let mut t_49: Arc<Vec<Arc<String>>>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Tstrata_types_CapabilityName;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut r_59: Arc<Vec<Arc<String>>>;
t_49 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_50 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_51 = t_18.f_0.f_0;
t_52 = __nm_cat(t_50, &*{t_51});
t_53 = k_strata_kernel_duties_problems_53753172_u_kf3710b51();
t_54 = t_18.f_1.f_1;
t_55 = k_strata_kernel_duties_problems_53753172_u_kc72b2dad();
t_56 = __nm_cat(t_54.f_0, &*{t_55});
t_57 = __nm_cat(t_53, &*{t_56});
t_58 = __nm_cat(t_52, &*{t_57});
r_59 = { let mut __t = t_49; let __v = t_58; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
return r_59;
}

pub fn k_strata_kernel_duties_problems_53753172_u_o7(mut t_18: Tstd_Tuple2_88be949b) -> Arc<Vec<Arc<String>>> {
let mut t_64: Arc<Vec<Arc<String>>>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut r_87: Arc<Vec<Arc<String>>>;
t_64 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_65 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_66 = t_18.f_0.f_0;
t_67 = __nm_cat(t_65, &*{t_66});
t_68 = k_strata_kernel_duties_problems_53753172_u_kfe346fd5();
t_69 = __nm_cat(t_67, &*{t_68});
r_87 = { let mut __t = t_64; let __v = t_69; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
return r_87;
}

pub fn k_strata_kernel_duties_problems_53753172_u_o8(mut t_18: Tstd_Tuple2_88be949b) -> Arc<Vec<Arc<String>>> {
let mut t_92: Arc<Vec<Arc<String>>>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut r_98: Arc<Vec<Arc<String>>>;
t_92 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_93 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_94 = t_18.f_0.f_0;
t_95 = __nm_cat(t_93, &*{t_94});
t_96 = k_strata_kernel_duties_problems_53753172_u_kf68e0461();
t_97 = __nm_cat(t_95, &*{t_96});
r_98 = { let mut __t = t_92; let __v = t_97; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
return r_98;
}

pub fn k_strata_kernel_duties_problems_53753172_u_o9(mut t_18: Tstd_Tuple2_88be949b) -> Arc<Vec<Arc<String>>> {
let mut t_104: Arc<Vec<Arc<String>>>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut r_127: Arc<Vec<Arc<String>>>;
t_104 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_105 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_106 = t_18.f_0.f_0;
t_107 = __nm_cat(t_105, &*{t_106});
t_108 = k_strata_kernel_duties_problems_53753172_u_k8f91ad5a();
t_109 = __nm_cat(t_107, &*{t_108});
r_127 = { let mut __t = t_104; let __v = t_109; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
return r_127;
}

pub fn k_strata_kernel_holds_condition_params_85a46f77_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_HoldTarget) -> Tstd_Set_284063f7 {
let mut r_20: Tstd_Set_284063f7;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HoldTarget::C0(__f0) => {
let mut v_0: Tstrata_types_TenantOperationId;
let mut r_13: Tstd_Set_284063f7;
v_0 = __f0;
{ let __nm_s = a0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_13 = k_std_set_empty_f00da84b();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_1: Tstd_Map_4319e4a8;
let mut t_2: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
let mut t_3: Tstd_Option_113152d7;
let mut r_12: Tstd_Set_284063f7;
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_086d788b_u(t_2, v_1, v_0);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
r_12 = k_std_set_empty_f00da84b();
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
let mut v_4: Tstrata_types_TenantOperationDef;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_7: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>>;
let mut t_8: Arc<Vec<Arc<String>>>;
let mut t_9: u64;
let mut t_10: u64;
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
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_16: Arc<Vec<Arc<String>>>;
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_holds_condition_params_85a46f77_u_k4de9b6af();
r_20 = k_std_set_of_array_7ceb5b19_u(t_15, t_16);
}
__nm_Tstrata_types_HoldTarget::C2(__f0) => {
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_19: Arc<Vec<Arc<String>>>;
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
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_5: Arc<Vec<Arc<String>>>;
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
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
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
let mut r_98: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0.f_22.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ad3387a8::C0 => {
r_98 = a1;
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
let mut v_0: Tstd_Map_b34b1416;
v_0 = __f0.clone();
r_98 = k_strata_kernel_holds_problems_9f278cba_u_o0(v_0, a1, a0);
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

pub fn k_strata_kernel_holds_problems_9f278cba_u_o0(mut v_0: Tstd_Map_b34b1416, mut a1: Arc<Vec<Arc<String>>>, mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>> {
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_13: Arc<Vec<Arc<String>>>;
let mut x_14: Arc<Vec<Arc<String>>>;
let mut t_15: Arc<Vec<Tstd_Tuple2_01560dd5>>;
let mut t_16: Arc<Vec<Arc<String>>>;
let mut t_18: u64;
let mut t_19: u64;
let mut r_98: Arc<Vec<Arc<String>>>;
t_1 = k_strata_kernel_limits_MAX_HOLD_RULES_12f9d6d0(0u8);
t_2 = k_std_map_size_859c9dce(v_0.clone());
t_3 = __nm_blt(t_1, t_2);
if (t_3) != 0 {
let mut t_4: Arc<String>;
let mut t_5: Big;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Big;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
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
let mut t_17: Tstd_Tuple2_01560dd5;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut x_23: Arc<String>;
let mut t_24: Tstrata_types_HoldRuleId;
let mut t_25: u8;
let mut t_26: u8;
let mut r_31: Arc<Vec<Arc<String>>>;
let mut x_32: Arc<Vec<Arc<String>>>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: u8;
let mut r_40: Arc<Vec<Arc<String>>>;
let mut x_41: Arc<Vec<Arc<String>>>;
let mut t_42: Tstrata_types_HoldTarget;
let mut r_53: u8;
let mut x_54: u8;
let mut t_55: u8;
let mut r_63: Arc<Vec<Arc<String>>>;
let mut x_64: Arc<Vec<Arc<String>>>;
let mut t_65: Tstrata_types_CapabilityName;
let mut t_66: Tstd_Option_ac72a09a;
let mut r_71: Arc<Vec<Arc<String>>>;
let mut x_72: Arc<Vec<Arc<String>>>;
let mut t_73: Tstd_Option_28e54c83;
let mut r_97: Arc<Vec<Arc<String>>>;
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = t_15[__nm_ix(t_18)].clone();
t_21 = k_strata_kernel_holds_problems_9f278cba_u_k1cf14b95();
t_22 = t_17.f_0.f_0.clone();
x_23 = __nm_cat(t_21, &*{t_22});
t_24 = t_17.f_1.f_0.clone();
t_25 = k_strata_types_HoldRuleId_eq_56e07f29_u(t_17.f_0.clone(), t_24);
t_26 = ((t_25) ^ (1u8));
if (t_26) != 0 {
let mut t_27: Arc<String>;
let mut t_28: Tstrata_types_HoldRuleId;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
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
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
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
let mut v_43: Tstrata_types_TenantOperationId;
let mut r_46: u8;
v_43 = __f0;
{ let __nm_s = a0.f_12.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_46 = 0u8;
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_44: Tstd_Map_4319e4a8;
let mut t_45: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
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
let mut v_47: Tstrata_types_RoleId;
let mut t_48: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
v_47 = __f0;
t_48 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_53 = k_std_map_has_17017063_u(t_48, a0.f_2.clone(), v_47);
}
__nm_Tstrata_types_HoldTarget::C2(__f0) => {
let mut v_49: Tstrata_types_SettingId;
let mut t_50: Tstd_Option_81423e43;
let mut r_52: u8;
v_49 = __f0;
t_50 = k_strata_kernel_settings_definition_4873b07d_u(a0.clone(), v_49);
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
r_52 = 0u8;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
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
let mut t_56: Arc<String>;
let mut t_57: Tstrata_types_HoldTarget;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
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
let mut v_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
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
let mut v_74: Tstrata_types_Expr;
v_74 = __f0;
r_97 = k_strata_kernel_holds_problems_9f278cba_u_o1(v_74, x_23, x_72, t_17, a0.clone());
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
return r_98;
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_o1(mut v_74: Tstrata_types_Expr, mut x_23: Arc<String>, mut x_72: Arc<Vec<Arc<String>>>, mut t_17: Tstd_Tuple2_01560dd5, mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>> {
let mut x_75: Big;
let mut t_76: Big;
let mut t_77: u8;
let mut r_87: Arc<Vec<Arc<String>>>;
let mut x_88: Arc<Vec<Arc<String>>>;
let mut t_89: Tstrata_types_HoldTarget;
let mut x_90: Tstd_Set_284063f7;
let mut t_91: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_92: Arc<Vec<Tstrata_types_RoleId>>;
let mut x_93: Tstd_Set_a4e5261e;
let mut t_94: Tstd_Map_32c06dab;
let mut x_95: Tstrata_kernel_expr_TypeEnv;
let mut t_96: Arc<String>;
let mut r_97: Arc<Vec<Arc<String>>>;
x_75 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_74.clone());
t_76 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_77 = __nm_blt(t_76, x_75.clone());
if (t_77) != 0 {
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Big;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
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
t_92 = k_std_map_keys_ba6a3fde(a0.f_2);
x_93 = k_std_set_of_array_d69bd383_u(t_91, t_92);
t_94 = k_std_map_empty_709d5aea();
x_95 = Tstrata_kernel_expr_TypeEnv { f_0: t_94, f_1: x_90, f_2: x_93, f_3: a0.f_1 };
t_96 = k_strata_kernel_holds_problems_9f278cba_u_k90dbdc58();
r_97 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_88, x_23, t_96, v_74, x_95, 1u8);
return r_97;
}

pub fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut r_17: u8;
t_0 = k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kbb4fd47f();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_17 = 1u8;
} else {
let mut t_2: Arc<String>;
let mut t_3: u8;
let mut r_16: u8;
t_2 = k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kcee99b29();
t_3 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_2);
if (t_3) != 0 {
r_16 = 1u8;
} else {
let mut t_4: Arc<String>;
let mut t_5: u8;
let mut r_15: u8;
t_4 = k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k14b054df();
t_5 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_4);
if (t_5) != 0 {
r_15 = 1u8;
} else {
let mut t_6: Arc<String>;
let mut t_7: u8;
let mut r_14: u8;
t_6 = k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k4072fa79();
t_7 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_6);
if (t_7) != 0 {
r_14 = 1u8;
} else {
let mut t_8: Arc<String>;
let mut t_9: u8;
let mut r_13: u8;
t_8 = k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k07d9a711();
t_9 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_8);
if (t_9) != 0 {
r_13 = 1u8;
} else {
let mut t_10: Arc<String>;
let mut t_11: u8;
let mut r_12: u8;
t_10 = k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k2cb25b28();
t_11 = k_std_eq_str_3d2bf7a2_u(a0, t_10);
if (t_11) != 0 {
r_12 = 1u8;
} else {
r_12 = 0u8;
}
r_13 = r_12;
}
r_14 = r_13;
}
r_15 = r_14;
}
r_16 = r_15;
}
r_17 = r_16;
}
return r_17;
}

fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k07d9a711__nm_init() -> Arc<String> {
return Arc::new(String::from("sum"));
}

pub fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k07d9a711() -> Arc<String> { __nm_konst(8337955487008233443u64, "k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k07d9a711", k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k07d9a711__nm_init) }

fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k14b054df__nm_init() -> Arc<String> {
return Arc::new(String::from("minimum"));
}

pub fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k14b054df() -> Arc<String> { __nm_konst(17705390695887059515u64, "k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k14b054df", k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k14b054df__nm_init) }

fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k2cb25b28__nm_init() -> Arc<String> {
return Arc::new(String::from("count"));
}

pub fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k2cb25b28() -> Arc<String> { __nm_konst(8038917505827086942u64, "k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k2cb25b28", k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k2cb25b28__nm_init) }

fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k4072fa79__nm_init() -> Arc<String> {
return Arc::new(String::from("average"));
}

pub fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k4072fa79() -> Arc<String> { __nm_konst(14396030853460762269u64, "k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k4072fa79", k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k4072fa79__nm_init) }

fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kbb4fd47f__nm_init() -> Arc<String> {
return Arc::new(String::from("top"));
}

pub fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kbb4fd47f() -> Arc<String> { __nm_konst(8956010231607559192u64, "k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kbb4fd47f", k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kbb4fd47f__nm_init) }

fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kcee99b29__nm_init() -> Arc<String> {
return Arc::new(String::from("maximum"));
}

pub fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kcee99b29() -> Arc<String> { __nm_konst(4941525773377097328u64, "k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kcee99b29", k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kcee99b29__nm_init) }

pub fn k_strata_kernel_json_decodes_types_Capabil_1aa9cebe(mut a0: Arc<String>) -> u8 {
return 1u8;
}

pub fn k_strata_kernel_json_decodes_types_DigestP_acf69dd7(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut r_5: u8;
t_0 = k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k615c8b04();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_5 = 1u8;
} else {
let mut t_2: Arc<String>;
let mut t_3: u8;
let mut r_4: u8;
t_2 = k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k51e6b3f3();
t_3 = k_std_eq_str_3d2bf7a2_u(a0, t_2);
if (t_3) != 0 {
r_4 = 1u8;
} else {
r_4 = 0u8;
}
r_5 = r_4;
}
return r_5;
}

fn k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k51e6b3f3__nm_init() -> Arc<String> {
return Arc::new(String::from("daily"));
}

pub fn k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k51e6b3f3() -> Arc<String> { __nm_konst(12016457735252372964u64, "k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k51e6b3f3", k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k51e6b3f3__nm_init) }

fn k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k615c8b04__nm_init() -> Arc<String> {
return Arc::new(String::from("weekly"));
}

pub fn k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k615c8b04() -> Arc<String> { __nm_konst(14660685107001315404u64, "k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k615c8b04", k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k615c8b04__nm_init) }

pub fn k_strata_kernel_json_decodes_types_Display_5635d1f5(mut a0: Arc<String>) -> u8 {
return 1u8;
}

pub fn k_strata_kernel_json_decodes_types_Domain_45012ef4(mut a0: Arc<String>) -> u8 {
return 1u8;
}

pub fn k_strata_kernel_json_decodes_types_EmailAd_55101658(mut a0: Arc<String>) -> u8 {
return 1u8;
}

pub fn k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut r_5: u8;
t_0 = k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd5515a62();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_5 = 1u8;
} else {
let mut t_2: Arc<String>;
let mut t_3: u8;
let mut r_4: u8;
t_2 = k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd56db007();
t_3 = k_std_eq_str_3d2bf7a2_u(a0, t_2);
if (t_3) != 0 {
r_4 = 1u8;
} else {
r_4 = 0u8;
}
r_5 = r_4;
}
return r_5;
}

fn k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd5515a62__nm_init() -> Arc<String> {
return Arc::new(String::from("least-first"));
}

pub fn k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd5515a62() -> Arc<String> { __nm_konst(3869077062914828321u64, "k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd5515a62", k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd5515a62__nm_init) }

fn k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd56db007__nm_init() -> Arc<String> {
return Arc::new(String::from("greatest-first"));
}

pub fn k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd56db007() -> Arc<String> { __nm_konst(4800242891445642681u64, "k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd56db007", k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd56db007__nm_init) }

pub fn k_strata_kernel_json_decodes_types_LedgerP_cb93af77(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_6fd7a52f;
let mut r_3: u8;
t_0 = k_strata_kernel_model_LedgerPoolName_new_6ca8aa04(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6fd7a52f::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_6fd7a52f::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_LedgerP_d4142bc4(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut r_11: u8;
t_0 = k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k1585eb15();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_11 = 1u8;
} else {
let mut t_2: Arc<String>;
let mut t_3: u8;
let mut r_10: u8;
t_2 = k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k4eba9b60();
t_3 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_2);
if (t_3) != 0 {
r_10 = 1u8;
} else {
let mut t_4: Arc<String>;
let mut t_5: u8;
let mut r_9: u8;
t_4 = k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k334a0777();
t_5 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_4);
if (t_5) != 0 {
r_9 = 1u8;
} else {
let mut t_6: Arc<String>;
let mut t_7: u8;
let mut r_8: u8;
t_6 = k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k06fb990f();
t_7 = k_std_eq_str_3d2bf7a2_u(a0, t_6);
if (t_7) != 0 {
r_8 = 1u8;
} else {
r_8 = 0u8;
}
r_9 = r_8;
}
r_10 = r_9;
}
r_11 = r_10;
}
return r_11;
}

fn k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k06fb990f__nm_init() -> Arc<String> {
return Arc::new(String::from("hour"));
}

pub fn k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k06fb990f() -> Arc<String> { __nm_konst(7856621963355559449u64, "k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k06fb990f", k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k06fb990f__nm_init) }

fn k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k1585eb15__nm_init() -> Arc<String> {
return Arc::new(String::from("month"));
}

pub fn k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k1585eb15() -> Arc<String> { __nm_konst(15768535929813130254u64, "k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k1585eb15", k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k1585eb15__nm_init) }

fn k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k334a0777__nm_init() -> Arc<String> {
return Arc::new(String::from("day"));
}

pub fn k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k334a0777() -> Arc<String> { __nm_konst(3681698680497974110u64, "k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k334a0777", k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k334a0777__nm_init) }

fn k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k4eba9b60__nm_init() -> Arc<String> {
return Arc::new(String::from("week"));
}

pub fn k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k4eba9b60() -> Arc<String> { __nm_konst(12536497276246833835u64, "k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k4eba9b60", k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k4eba9b60__nm_init) }

pub fn k_strata_kernel_json_decodes_types_LedgerU_b7cfc1ad(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_46ef12a2;
let mut r_3: u8;
t_0 = k_strata_kernel_model_LedgerUnit_new_c8a82c08(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_46ef12a2::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_46ef12a2::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Message_b9d39e28(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_16813634;
let mut r_3: u8;
t_0 = k_strata_kernel_model_MessageCategoryId_ne_9cf1ded2(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_16813634::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_16813634::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Message_f6a1393d(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut r_8: u8;
t_0 = k_strata_kernel_json_decodes_types_Message_f6a1393d_kb3a5dd90();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_8 = 1u8;
} else {
let mut t_2: Arc<String>;
let mut t_3: u8;
let mut r_7: u8;
t_2 = k_strata_kernel_json_decodes_types_Message_f6a1393d_k3a1bc189();
t_3 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_2);
if (t_3) != 0 {
r_7 = 1u8;
} else {
let mut t_4: Arc<String>;
let mut t_5: u8;
let mut r_6: u8;
t_4 = k_strata_kernel_json_decodes_types_Message_f6a1393d_kf4599829();
t_5 = k_std_eq_str_3d2bf7a2_u(a0, t_4);
if (t_5) != 0 {
r_6 = 1u8;
} else {
r_6 = 0u8;
}
r_7 = r_6;
}
r_8 = r_7;
}
return r_8;
}

fn k_strata_kernel_json_decodes_types_Message_f6a1393d_k3a1bc189__nm_init() -> Arc<String> {
return Arc::new(String::from("transactional"));
}

pub fn k_strata_kernel_json_decodes_types_Message_f6a1393d_k3a1bc189() -> Arc<String> { __nm_konst(967062114666243113u64, "k_strata_kernel_json_decodes_types_Message_f6a1393d_k3a1bc189", k_strata_kernel_json_decodes_types_Message_f6a1393d_k3a1bc189__nm_init) }

fn k_strata_kernel_json_decodes_types_Message_f6a1393d_kb3a5dd90__nm_init() -> Arc<String> {
return Arc::new(String::from("promotional"));
}

pub fn k_strata_kernel_json_decodes_types_Message_f6a1393d_kb3a5dd90() -> Arc<String> { __nm_konst(3150278568821904756u64, "k_strata_kernel_json_decodes_types_Message_f6a1393d_kb3a5dd90", k_strata_kernel_json_decodes_types_Message_f6a1393d_kb3a5dd90__nm_init) }

fn k_strata_kernel_json_decodes_types_Message_f6a1393d_kf4599829__nm_init() -> Arc<String> {
return Arc::new(String::from("required"));
}

pub fn k_strata_kernel_json_decodes_types_Message_f6a1393d_kf4599829() -> Arc<String> { __nm_konst(13923358216963841173u64, "k_strata_kernel_json_decodes_types_Message_f6a1393d_kf4599829", k_strata_kernel_json_decodes_types_Message_f6a1393d_kf4599829__nm_init) }

pub fn k_strata_kernel_json_decodes_types_Notific_8c60218f(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut r_5: u8;
t_0 = k_strata_kernel_json_decodes_types_Notific_8c60218f_k3f44d206();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_5 = 1u8;
} else {
let mut t_2: Arc<String>;
let mut t_3: u8;
let mut r_4: u8;
t_2 = k_strata_kernel_json_decodes_types_Notific_8c60218f_ked6aced0();
t_3 = k_std_eq_str_3d2bf7a2_u(a0, t_2);
if (t_3) != 0 {
r_4 = 1u8;
} else {
r_4 = 0u8;
}
r_5 = r_4;
}
return r_5;
}

fn k_strata_kernel_json_decodes_types_Notific_8c60218f_k3f44d206__nm_init() -> Arc<String> {
return Arc::new(String::from("inbox"));
}

pub fn k_strata_kernel_json_decodes_types_Notific_8c60218f_k3f44d206() -> Arc<String> { __nm_konst(12129915993646537907u64, "k_strata_kernel_json_decodes_types_Notific_8c60218f_k3f44d206", k_strata_kernel_json_decodes_types_Notific_8c60218f_k3f44d206__nm_init) }

fn k_strata_kernel_json_decodes_types_Notific_8c60218f_ked6aced0__nm_init() -> Arc<String> {
return Arc::new(String::from("mail"));
}

pub fn k_strata_kernel_json_decodes_types_Notific_8c60218f_ked6aced0() -> Arc<String> { __nm_konst(1796078699767882004u64, "k_strata_kernel_json_decodes_types_Notific_8c60218f_ked6aced0", k_strata_kernel_json_decodes_types_Notific_8c60218f_ked6aced0__nm_init) }

pub fn k_strata_kernel_json_decodes_types_Notific_c1e6d674(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut r_8: u8;
t_0 = k_strata_kernel_json_decodes_types_Notific_c1e6d674_k0818f289();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_8 = 1u8;
} else {
let mut t_2: Arc<String>;
let mut t_3: u8;
let mut r_7: u8;
t_2 = k_strata_kernel_json_decodes_types_Notific_c1e6d674_keb7e373d();
t_3 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_2);
if (t_3) != 0 {
r_7 = 1u8;
} else {
let mut t_4: Arc<String>;
let mut t_5: u8;
let mut r_6: u8;
t_4 = k_strata_kernel_json_decodes_types_Notific_c1e6d674_k04f7d564();
t_5 = k_std_eq_str_3d2bf7a2_u(a0, t_4);
if (t_5) != 0 {
r_6 = 1u8;
} else {
r_6 = 0u8;
}
r_7 = r_6;
}
r_8 = r_7;
}
return r_8;
}

fn k_strata_kernel_json_decodes_types_Notific_c1e6d674_k04f7d564__nm_init() -> Arc<String> {
return Arc::new(String::from("on"));
}

pub fn k_strata_kernel_json_decodes_types_Notific_c1e6d674_k04f7d564() -> Arc<String> { __nm_konst(11371891827284933893u64, "k_strata_kernel_json_decodes_types_Notific_c1e6d674_k04f7d564", k_strata_kernel_json_decodes_types_Notific_c1e6d674_k04f7d564__nm_init) }

fn k_strata_kernel_json_decodes_types_Notific_c1e6d674_k0818f289__nm_init() -> Arc<String> {
return Arc::new(String::from("digest"));
}

pub fn k_strata_kernel_json_decodes_types_Notific_c1e6d674_k0818f289() -> Arc<String> { __nm_konst(819827583783579473u64, "k_strata_kernel_json_decodes_types_Notific_c1e6d674_k0818f289", k_strata_kernel_json_decodes_types_Notific_c1e6d674_k0818f289__nm_init) }

fn k_strata_kernel_json_decodes_types_Notific_c1e6d674_keb7e373d__nm_init() -> Arc<String> {
return Arc::new(String::from("off"));
}

pub fn k_strata_kernel_json_decodes_types_Notific_c1e6d674_keb7e373d() -> Arc<String> { __nm_konst(8964410371723117630u64, "k_strata_kernel_json_decodes_types_Notific_c1e6d674_keb7e373d", k_strata_kernel_json_decodes_types_Notific_c1e6d674_keb7e373d__nm_init) }

pub fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut r_11: u8;
t_0 = k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k67f537b8();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_11 = 1u8;
} else {
let mut t_2: Arc<String>;
let mut t_3: u8;
let mut r_10: u8;
t_2 = k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_kae02431b();
t_3 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_2);
if (t_3) != 0 {
r_10 = 1u8;
} else {
let mut t_4: Arc<String>;
let mut t_5: u8;
let mut r_9: u8;
t_4 = k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k741e1586();
t_5 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_4);
if (t_5) != 0 {
r_9 = 1u8;
} else {
let mut t_6: Arc<String>;
let mut t_7: u8;
let mut r_8: u8;
t_6 = k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k2539bcb2();
t_7 = k_std_eq_str_3d2bf7a2_u(a0, t_6);
if (t_7) != 0 {
r_8 = 1u8;
} else {
r_8 = 0u8;
}
r_9 = r_8;
}
r_10 = r_9;
}
r_11 = r_10;
}
return r_11;
}

fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k2539bcb2__nm_init() -> Arc<String> {
return Arc::new(String::from("read"));
}

pub fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k2539bcb2() -> Arc<String> { __nm_konst(648049941186986043u64, "k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k2539bcb2", k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k2539bcb2__nm_init) }

fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k67f537b8__nm_init() -> Arc<String> {
return Arc::new(String::from("delete"));
}

pub fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k67f537b8() -> Arc<String> { __nm_konst(18196289339799941532u64, "k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k67f537b8", k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k67f537b8__nm_init) }

fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k741e1586__nm_init() -> Arc<String> {
return Arc::new(String::from("create"));
}

pub fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k741e1586() -> Arc<String> { __nm_konst(5778981509105470143u64, "k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k741e1586", k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k741e1586__nm_init) }

fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_kae02431b__nm_init() -> Arc<String> {
return Arc::new(String::from("update"));
}

pub fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_kae02431b() -> Arc<String> { __nm_konst(9661265202931185236u64, "k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_kae02431b", k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_kae02431b__nm_init) }

pub fn k_strata_kernel_json_decodes_types_ObjectT_f3e1f430(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_7a93bc8b;
let mut r_3: u8;
t_0 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut r_35: u8;
t_0 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_kbd778de4();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_35 = 1u8;
} else {
let mut t_2: Arc<String>;
let mut t_3: u8;
let mut r_34: u8;
t_2 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_kc775270b();
t_3 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_2);
if (t_3) != 0 {
r_34 = 1u8;
} else {
let mut t_4: Arc<String>;
let mut t_5: u8;
let mut r_33: u8;
t_4 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_k96740e3c();
t_5 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_4);
if (t_5) != 0 {
r_33 = 1u8;
} else {
let mut t_6: Arc<String>;
let mut t_7: u8;
let mut r_32: u8;
t_6 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_kb42d986e();
t_7 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_6);
if (t_7) != 0 {
r_32 = 1u8;
} else {
let mut t_8: Arc<String>;
let mut t_9: u8;
let mut r_31: u8;
t_8 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_ke20c1a4d();
t_9 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_8);
if (t_9) != 0 {
r_31 = 1u8;
} else {
let mut t_10: Arc<String>;
let mut t_11: u8;
let mut r_30: u8;
t_10 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_k00f58467();
t_11 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_10);
if (t_11) != 0 {
r_30 = 1u8;
} else {
let mut t_12: Arc<String>;
let mut t_13: u8;
let mut r_29: u8;
t_12 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_keb3cd7bc();
t_13 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_12);
if (t_13) != 0 {
r_29 = 1u8;
} else {
let mut t_14: Arc<String>;
let mut t_15: u8;
let mut r_28: u8;
t_14 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4834b695();
t_15 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_14);
if (t_15) != 0 {
r_28 = 1u8;
} else {
let mut t_16: Arc<String>;
let mut t_17: u8;
let mut r_27: u8;
t_16 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4ceb4a0d();
t_17 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_16);
if (t_17) != 0 {
r_27 = 1u8;
} else {
let mut t_18: Arc<String>;
let mut t_19: u8;
let mut r_26: u8;
t_18 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_k61d27c64();
t_19 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_18);
if (t_19) != 0 {
r_26 = 1u8;
} else {
let mut t_20: Arc<String>;
let mut t_21: u8;
let mut r_25: u8;
t_20 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_k15217217();
t_21 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_20);
if (t_21) != 0 {
r_25 = 1u8;
} else {
let mut t_22: Arc<String>;
let mut t_23: u8;
let mut r_24: u8;
t_22 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_ka382cd46();
t_23 = k_std_eq_str_3d2bf7a2_u(a0, t_22);
if (t_23) != 0 {
r_24 = 1u8;
} else {
r_24 = 0u8;
}
r_25 = r_24;
}
r_26 = r_25;
}
r_27 = r_26;
}
r_28 = r_27;
}
r_29 = r_28;
}
r_30 = r_29;
}
r_31 = r_30;
}
r_32 = r_31;
}
r_33 = r_32;
}
r_34 = r_33;
}
r_35 = r_34;
}
return r_35;
}

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k00f58467__nm_init() -> Arc<String> {
return Arc::new(String::from("location"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k00f58467() -> Arc<String> { __nm_konst(13483553013426112867u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_k00f58467", k_strata_kernel_json_decodes_types_Persona_fff35ebf_k00f58467__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k15217217__nm_init() -> Arc<String> {
return Arc::new(String::from("email-address"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k15217217() -> Arc<String> { __nm_konst(12801752595238160411u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_k15217217", k_strata_kernel_json_decodes_types_Persona_fff35ebf_k15217217__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4834b695__nm_init() -> Arc<String> {
return Arc::new(String::from("identifier"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4834b695() -> Arc<String> { __nm_konst(14871300379865091308u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4834b695", k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4834b695__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4ceb4a0d__nm_init() -> Arc<String> {
return Arc::new(String::from("postal-address"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4ceb4a0d() -> Arc<String> { __nm_konst(17027697983247896742u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4ceb4a0d", k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4ceb4a0d__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k61d27c64__nm_init() -> Arc<String> {
return Arc::new(String::from("phone-number"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k61d27c64() -> Arc<String> { __nm_konst(15195124009876888649u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_k61d27c64", k_strata_kernel_json_decodes_types_Persona_fff35ebf_k61d27c64__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k96740e3c__nm_init() -> Arc<String> {
return Arc::new(String::from("free-text"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k96740e3c() -> Arc<String> { __nm_konst(8338659374078487957u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_k96740e3c", k_strata_kernel_json_decodes_types_Persona_fff35ebf_k96740e3c__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_ka382cd46__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_ka382cd46() -> Arc<String> { __nm_konst(9229469766795252163u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_ka382cd46", k_strata_kernel_json_decodes_types_Persona_fff35ebf_ka382cd46__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_kb42d986e__nm_init() -> Arc<String> {
return Arc::new(String::from("special-category"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_kb42d986e() -> Arc<String> { __nm_konst(5184259372606444188u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_kb42d986e", k_strata_kernel_json_decodes_types_Persona_fff35ebf_kb42d986e__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_kbd778de4__nm_init() -> Arc<String> {
return Arc::new(String::from("other"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_kbd778de4() -> Arc<String> { __nm_konst(143623417046467746u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_kbd778de4", k_strata_kernel_json_decodes_types_Persona_fff35ebf_kbd778de4__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_kc775270b__nm_init() -> Arc<String> {
return Arc::new(String::from("file"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_kc775270b() -> Arc<String> { __nm_konst(14981856673501547103u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_kc775270b", k_strata_kernel_json_decodes_types_Persona_fff35ebf_kc775270b__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_ke20c1a4d__nm_init() -> Arc<String> {
return Arc::new(String::from("financial"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_ke20c1a4d() -> Arc<String> { __nm_konst(4443039359443121810u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_ke20c1a4d", k_strata_kernel_json_decodes_types_Persona_fff35ebf_ke20c1a4d__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_keb3cd7bc__nm_init() -> Arc<String> {
return Arc::new(String::from("date-of-birth"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_keb3cd7bc() -> Arc<String> { __nm_konst(14351485304858075534u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_keb3cd7bc", k_strata_kernel_json_decodes_types_Persona_fff35ebf_keb3cd7bc__nm_init) }

pub fn k_strata_kernel_json_decodes_types_Princip_703f2730(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_a974e693;
let mut r_3: u8;
t_0 = k_strata_kernel_model_PrincipalId_new_005520f9(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a974e693::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_a974e693::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Product_5ebed97a(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_5f6c40d2;
let mut r_3: u8;
t_0 = k_strata_kernel_model_ProductId_new_fad5771e(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5f6c40d2::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_5f6c40d2::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Registr_e15be195(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut r_5: u8;
t_0 = k_strata_kernel_json_decodes_types_Registr_e15be195_k9932f289();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_5 = 1u8;
} else {
let mut t_2: Arc<String>;
let mut t_3: u8;
let mut r_4: u8;
t_2 = k_strata_kernel_json_decodes_types_Registr_e15be195_k7d9e60a9();
t_3 = k_std_eq_str_3d2bf7a2_u(a0, t_2);
if (t_3) != 0 {
r_4 = 1u8;
} else {
r_4 = 0u8;
}
r_5 = r_4;
}
return r_5;
}

fn k_strata_kernel_json_decodes_types_Registr_e15be195_k7d9e60a9__nm_init() -> Arc<String> {
return Arc::new(String::from("open"));
}

pub fn k_strata_kernel_json_decodes_types_Registr_e15be195_k7d9e60a9() -> Arc<String> { __nm_konst(5262317492780947808u64, "k_strata_kernel_json_decodes_types_Registr_e15be195_k7d9e60a9", k_strata_kernel_json_decodes_types_Registr_e15be195_k7d9e60a9__nm_init) }

fn k_strata_kernel_json_decodes_types_Registr_e15be195_k9932f289__nm_init() -> Arc<String> {
return Arc::new(String::from("closed"));
}

pub fn k_strata_kernel_json_decodes_types_Registr_e15be195_k9932f289() -> Arc<String> { __nm_konst(12628660353970179156u64, "k_strata_kernel_json_decodes_types_Registr_e15be195_k9932f289", k_strata_kernel_json_decodes_types_Registr_e15be195_k9932f289__nm_init) }

pub fn k_strata_kernel_json_decodes_types_RoleId_5a48a42b(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_6609bc17;
let mut r_3: u8;
t_0 = k_strata_kernel_model_RoleId_new_e9c8ab63(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6609bc17::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_6609bc17::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_SendCha_dc60b219(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut r_8: u8;
t_0 = k_strata_kernel_json_decodes_types_SendCha_dc60b219_k9ee0478d();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_8 = 1u8;
} else {
let mut t_2: Arc<String>;
let mut t_3: u8;
let mut r_7: u8;
t_2 = k_strata_kernel_json_decodes_types_SendCha_dc60b219_k79de47c1();
t_3 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_2);
if (t_3) != 0 {
r_7 = 1u8;
} else {
let mut t_4: Arc<String>;
let mut t_5: u8;
let mut r_6: u8;
t_4 = k_strata_kernel_json_decodes_types_SendCha_dc60b219_k076f8946();
t_5 = k_std_eq_str_3d2bf7a2_u(a0, t_4);
if (t_5) != 0 {
r_6 = 1u8;
} else {
r_6 = 0u8;
}
r_7 = r_6;
}
r_8 = r_7;
}
return r_8;
}

fn k_strata_kernel_json_decodes_types_SendCha_dc60b219_k076f8946__nm_init() -> Arc<String> {
return Arc::new(String::from("mail"));
}

pub fn k_strata_kernel_json_decodes_types_SendCha_dc60b219_k076f8946() -> Arc<String> { __nm_konst(17617039781356199218u64, "k_strata_kernel_json_decodes_types_SendCha_dc60b219_k076f8946", k_strata_kernel_json_decodes_types_SendCha_dc60b219_k076f8946__nm_init) }

fn k_strata_kernel_json_decodes_types_SendCha_dc60b219_k79de47c1__nm_init() -> Arc<String> {
return Arc::new(String::from("inbox"));
}

pub fn k_strata_kernel_json_decodes_types_SendCha_dc60b219_k79de47c1() -> Arc<String> { __nm_konst(13738214735859431504u64, "k_strata_kernel_json_decodes_types_SendCha_dc60b219_k79de47c1", k_strata_kernel_json_decodes_types_SendCha_dc60b219_k79de47c1__nm_init) }

fn k_strata_kernel_json_decodes_types_SendCha_dc60b219_k9ee0478d__nm_init() -> Arc<String> {
return Arc::new(String::from("both"));
}

pub fn k_strata_kernel_json_decodes_types_SendCha_dc60b219_k9ee0478d() -> Arc<String> { __nm_konst(8156511847692307410u64, "k_strata_kernel_json_decodes_types_SendCha_dc60b219_k9ee0478d", k_strata_kernel_json_decodes_types_SendCha_dc60b219_k9ee0478d__nm_init) }

pub fn k_strata_kernel_json_decodes_types_Setting_e79e50ce(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_05a957b3;
let mut r_3: u8;
t_0 = k_strata_kernel_model_SettingId_new_27e44e8a(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05a957b3::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_05a957b3::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_TeamId_39487081(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_a3385c0e;
let mut r_3: u8;
t_0 = k_strata_kernel_model_TeamId_new_a5683375(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3385c0e::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_a3385c0e::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Templat_0ce7b77b(mut a0: Arc<String>) -> u8 {
return 1u8;
}

pub fn k_strata_kernel_json_decodes_types_Url_4a415b4e(mut a0: Arc<String>) -> u8 {
return 1u8;
}

pub fn k_strata_kernel_json_decodes_types_Workflo_a8c3d99c(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_0b321b9f;
let mut r_3: u8;
t_0 = k_strata_kernel_model_WorkflowId_new_3c628c64(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b321b9f::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_0b321b9f::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_from_str_23ac16b2(mut a0: Arc<String>) -> Tstrata_types_Result_9fb7268b {
let mut t_0: Tstd_Result_84f52bec;
let mut r_5: Tstrata_types_Result_9fb7268b;
t_0 = k_std_json_parse_885eab89(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Result_84f52bec::C0(__f0) => {
let mut v_1: Tstd_json_Value;
let mut t_2: Tstrata_types_Json;
v_1 = __f0;
t_2 = k_strata_kernel_json_of_std_287cb633(v_1);
r_5 = Tstrata_types_Result_9fb7268b { v: Arc::new(__nm_Tstrata_types_Result_9fb7268b::C0(t_2)) };
}
__nm_Tstd_Result_84f52bec::C1(__f0) => {
let mut v_3: Tstd_json_Error;
let mut t_4: Arc<String>;
v_3 = __f0;
t_4 = k_std_json_error_text_30cf8c79(v_3);
r_5 = Tstrata_types_Result_9fb7268b { v: Arc::new(__nm_Tstrata_types_Result_9fb7268b::C1(t_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_json_of_std_287cb633(mut a0: Tstd_json_Value) -> Tstrata_types_Json {
let mut r_31: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_json_Value::C0 => {
r_31 = k_strata_kernel_json_of_std_287cb633_k2fdb66a0();
}
__nm_Tstd_json_Value::C1(__f0) => {
let mut v_0: u8;
v_0 = __f0;
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(v_0)) };
}
__nm_Tstd_json_Value::C2(__f0) => {
let mut v_1: Tstd_json_Number;
let mut r_13: Tstrata_types_Json;
v_1 = __f0;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_json_Number::C0(__f0, __f1) => {
let mut v_2: u64;
let mut t_4: Big;
let mut t_5: Arc<String>;
v_2 = __f0;
t_4 = __nm_bofu(((v_2) as u128));
t_5 = __nm_bdec(t_4);
r_13 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_5)) };
}
__nm_Tstd_json_Number::C1(__f0, __f1) => {
let mut v_6: i64;
let mut t_8: Big;
let mut t_9: Arc<String>;
v_6 = __f0;
t_8 = __nm_bofs(((v_6) as i128));
t_9 = __nm_bdec(t_8);
r_13 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_9)) };
}
__nm_Tstd_json_Number::C2(__f0, __f1) => {
let mut v_10: f64;
let mut t_12: Arc<String>;
v_10 = __f0;
t_12 = k_std_json_f64_text_d68158e4(v_10);
r_13 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_12)) };
}
_ => {
__nm_trap();
}
}
}
r_31 = r_13;
}
__nm_Tstd_json_Value::C3(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_14)) };
}
__nm_Tstd_json_Value::C4(__f0) => {
let mut v_15: Arc<Vec<Tstd_json_Value>>;
let mut t_16: Arc<dyn Fn(Tstd_json_Value) -> Tstrata_types_Json>;
let mut t_17: Arc<Vec<Tstrata_types_Json>>;
let mut t_18: u64;
let mut t_19: u64;
v_15 = __f0;
t_16 = { (Arc::new(move |_a0: Tstd_json_Value| -> Tstrata_types_Json { k_strata_kernel_json_of_std_287cb633(_a0) }) as Arc<dyn Fn(Tstd_json_Value) -> Tstrata_types_Json>) };
t_17 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_18 = 0u64;
t_19 = (v_15.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.json.of_std");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
{ let __v = (&*(t_16.clone()))(v_15[__nm_ix(t_18)].clone()); __nm_push("strata.kernel.json.of_std", &mut t_17, __v); }
t_18 = (t_18).wrapping_add(1u64);
}
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_17)) };
}
__nm_Tstd_json_Value::C5(__f0) => {
let mut v_21: Tstd_Map_17adf611;
let mut t_22: Arc<Vec<Tstd_Tuple2_1fa7a4d5>>;
let mut t_23: Tstd_Map_3e2222ea;
let mut t_24: Tstd_Map_3e2222ea;
let mut t_26: u64;
let mut t_27: u64;
v_21 = __f0;
t_22 = k_std_map_entries_aac2429e(v_21);
t_23 = k_std_map_empty_0cbb3f3c();
t_24 = t_23;
t_26 = 0u64;
t_27 = (t_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.json.of_std");
let mut t_25: Tstd_Tuple2_1fa7a4d5;
let mut t_29: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_30: Tstrata_types_Json;
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_22[__nm_ix(t_26)].clone();
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_30 = k_strata_kernel_json_of_std_287cb633(t_25.f_1);
t_24 = k_std_map_insert_a965dc39_u(t_29, t_24, t_25.f_0, t_30);
t_26 = (t_26).wrapping_add(1u64);
}
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_24)) };
}
_ => {
__nm_trap();
}
}
}
return r_31;
}

fn k_strata_kernel_json_of_std_287cb633_k2fdb66a0__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_kernel_json_of_std_287cb633_k2fdb66a0() -> Tstrata_types_Json { __nm_konst(13195979040713789145u64, "k_strata_kernel_json_of_std_287cb633_k2fdb66a0", k_strata_kernel_json_of_std_287cb633_k2fdb66a0__nm_init) }

pub fn k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(mut a0: u8) -> Big {
return Big::S(8i64);
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_113: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0.f_15.clone();
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_113 = a1;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerDeclarations;
v_0 = __f0.clone();
r_113 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_o0(v_0, a1, a0);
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

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_o0(mut v_0: Tstrata_types_LedgerDeclarations, mut a1: Arc<Vec<Arc<String>>>, mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>> {
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_13: Arc<Vec<Arc<String>>>;
let mut x_14: Arc<Vec<Arc<String>>>;
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: u8;
let mut r_27: Arc<Vec<Arc<String>>>;
let mut x_28: Arc<Vec<Arc<String>>>;
let mut t_29: Big;
let mut t_30: Big;
let mut t_32: u64;
let mut t_33: u64;
let mut x_38: Big;
let mut t_39: Big;
let mut t_40: u8;
let mut r_49: Arc<Vec<Arc<String>>>;
let mut x_50: Arc<Vec<Arc<String>>>;
let mut t_51: Arc<Vec<Tstd_Tuple2_6b78a7a0>>;
let mut t_52: Arc<Vec<Arc<String>>>;
let mut t_54: u64;
let mut t_55: u64;
let mut x_90: Arc<Vec<Arc<String>>>;
let mut t_91: Arc<Vec<Tstd_Tuple2_44ac1e82>>;
let mut t_92: Arc<Vec<Arc<String>>>;
let mut t_94: u64;
let mut t_95: u64;
let mut x_107: Arc<Vec<Arc<String>>>;
let mut t_108: Arc<Vec<Arc<String>>>;
let mut t_110: u64;
let mut t_111: u64;
let mut r_113: Arc<Vec<Arc<String>>>;
t_1 = k_strata_kernel_limits_MAX_LEDGER_UNITS_15bb57fc(0u8);
t_2 = k_std_map_size_8631b0f4(v_0.f_0.clone());
t_3 = __nm_blt(t_1, t_2);
if (t_3) != 0 {
r_13 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_o2(v_0.clone(), a1);
} else {
r_13 = a1;
}
x_14 = r_13;
t_15 = k_strata_kernel_limits_MAX_LEDGER_POOLS_d699db06(0u8);
t_16 = k_std_map_size_25989d45(v_0.f_1.clone());
t_17 = __nm_blt(t_15, t_16);
if (t_17) != 0 {
r_27 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_o3(v_0.clone(), x_14);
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
let mut t_31: Tstrata_types_LedgerLimit;
let mut r_37: Big;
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
let mut t_36: Big;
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
r_49 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_o4(x_38, x_28);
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
let mut t_53: Tstd_Tuple2_6b78a7a0;
let mut t_57: Tstrata_types_LedgerUnit;
let mut t_58: u8;
let mut t_59: u8;
let mut r_65: Arc<Vec<Arc<String>>>;
let mut x_66: Arc<Vec<Arc<String>>>;
let mut t_67: Tstd_Option_28ed1865;
let mut r_89: Arc<Vec<Arc<String>>>;
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = t_51[__nm_ix(t_54)].clone();
t_57 = t_53.f_1.f_0.clone();
t_58 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_57, t_53.f_0.clone());
t_59 = ((t_58) ^ (1u8));
if (t_59) != 0 {
r_65 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_o5(t_53.clone(), t_52);
} else {
r_65 = t_52;
}
x_66 = r_65;
t_67 = t_53.f_1.f_2.clone();
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28ed1865::C0 => {
r_89 = x_66;
}
__nm_Tstd_Option_28ed1865::C1(__f0) => {
let mut v_68: Tstrata_types_LedgerExpiry;
v_68 = __f0;
r_89 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_o1(v_68, t_53, x_66);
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
let mut t_93: Tstd_Tuple2_44ac1e82;
let mut t_97: Tstrata_types_LedgerPoolName;
let mut t_98: u8;
let mut t_99: u8;
let mut r_105: Arc<Vec<Arc<String>>>;
let mut x_106: Arc<Vec<Arc<String>>>;
if ((((t_94) >= (t_95)) as u8)) != 0 {
break 'l_L_96;
} else {
}
t_93 = t_91[__nm_ix(t_94)].clone();
t_97 = t_93.f_1.f_0.clone();
t_98 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(t_97, t_93.f_0.clone());
t_99 = ((t_98) ^ (1u8));
if (t_99) != 0 {
r_105 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_o6(t_93.clone(), t_92);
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
let mut t_109: Tstrata_types_LedgerLimit;
if ((((t_110) >= (t_111)) as u8)) != 0 {
break 'l_L_112;
} else {
}
t_109 = v_0.f_2[__nm_ix(t_110)].clone();
t_108 = k_strata_kernel_ledger_limit_problems_6737f82c_u(a0.clone(), t_109, t_108);
t_110 = (t_110).wrapping_add(1u64);
}
r_113 = t_108;
return r_113;
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_o1(mut v_68: Tstrata_types_LedgerExpiry, mut t_53: Tstd_Tuple2_6b78a7a0, mut x_66: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut x_69: Big;
let mut t_70: Big;
let mut t_71: u8;
let mut t_72: Big;
let mut t_73: u8;
let mut t_74: u8;
let mut t_75: u8;
let mut r_88: Arc<Vec<Arc<String>>>;
let mut r_89: Arc<Vec<Arc<String>>>;
x_69 = __nm_bofu(((v_68.f_1) as u128));
t_70 = Big::S(1i64);
t_71 = __nm_ble(t_70, x_69.clone());
t_72 = k_strata_kernel_ledger_expiry_MAX_BUCKETS_5c62d3f0(0u8);
t_73 = __nm_ble(x_69.clone(), t_72);
t_74 = ((t_71) & (t_73));
t_75 = ((t_74) ^ (1u8));
if (t_75) != 0 {
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Big;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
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
return r_89;
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_o2(mut v_0: Tstrata_types_LedgerDeclarations, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_4: Arc<String>;
let mut t_5: Big;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Big;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut r_13: Arc<Vec<Arc<String>>>;
t_4 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k74ff415b();
t_5 = k_std_map_size_8631b0f4(v_0.f_0);
t_6 = __nm_bdec(t_5);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kbd48bb48();
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = k_strata_kernel_limits_MAX_LEDGER_UNITS_15bb57fc(0u8);
t_11 = __nm_bdec(t_10);
t_12 = __nm_cat(t_9, &*{t_11});
r_13 = { let mut __t = a1; let __v = t_12; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
return r_13;
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_o3(mut v_0: Tstrata_types_LedgerDeclarations, mut x_14: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_18: Arc<String>;
let mut t_19: Big;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Big;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut r_27: Arc<Vec<Arc<String>>>;
t_18 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k74ff415b();
t_19 = k_std_map_size_25989d45(v_0.f_1);
t_20 = __nm_bdec(t_19);
t_21 = __nm_cat(t_18, &*{t_20});
t_22 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_ke01a1b85();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_limits_MAX_LEDGER_POOLS_d699db06(0u8);
t_25 = __nm_bdec(t_24);
t_26 = __nm_cat(t_23, &*{t_25});
r_27 = { let mut __t = x_14; let __v = t_26; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
return r_27;
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_o4(mut x_38: Big, mut x_28: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Big;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut r_49: Arc<Vec<Arc<String>>>;
t_41 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k74ff415b();
t_42 = __nm_bdec(x_38);
t_43 = __nm_cat(t_41, &*{t_42});
t_44 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kf68aa2eb();
t_45 = __nm_cat(t_43, &*{t_44});
t_46 = k_strata_kernel_limits_MAX_LEDGER_ACCOUNT__7bea6e88(0u8);
t_47 = __nm_bdec(t_46);
t_48 = __nm_cat(t_45, &*{t_47});
r_49 = { let mut __t = x_28; let __v = t_48; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
return r_49;
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_o5(mut t_53: Tstd_Tuple2_6b78a7a0, mut t_52: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut r_65: Arc<Vec<Arc<String>>>;
t_60 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k786eab8d();
t_61 = t_53.f_0.f_0;
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kc0d76364();
t_64 = __nm_cat(t_62, &*{t_63});
r_65 = { let mut __t = t_52; let __v = t_64; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
return r_65;
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_o6(mut t_93: Tstd_Tuple2_44ac1e82, mut t_92: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut r_105: Arc<Vec<Arc<String>>>;
t_100 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k259a887f();
t_101 = t_93.f_0.f_0;
t_102 = __nm_cat(t_100, &*{t_101});
t_103 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kc0d76364();
t_104 = __nm_cat(t_102, &*{t_103});
r_105 = { let mut __t = t_92; let __v = t_104; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
return r_105;
}

pub fn k_strata_kernel_ledger_expiry_MAX_BUCKETS_5c62d3f0(mut a0: u8) -> Big {
return Big::S(36i64);
}

pub fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PolicyDef, mut a2: Arc<String>, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_27: Arc<Vec<Arc<String>>>;
{ let __nm_s = a1.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C4(__f0) => {
let mut v_1: Tstd_Option_1e37c2cf;
let mut t_2: Arc<Vec<Tstrata_types_Action>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_5: u64;
let mut t_6: u64;
let mut x_17: Arc<Vec<Arc<String>>>;
let mut r_26: Arc<Vec<Arc<String>>>;
v_1 = __f0;
t_2 = k_std_set_elements_39aac489(a1.f_3);
t_3 = a3;
t_5 = 0u64;
t_6 = (t_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.ledger_policy.policy_problems");
let mut t_4: Tstrata_types_Action;
let mut t_8: Tstrata_types_Action;
let mut t_9: u8;
let mut r_16: Arc<Vec<Arc<String>>>;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_2[__nm_ix(t_5)].clone();
t_8 = k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k922f71b0();
t_9 = k_strata_types_Action_eq_8bce0108_u(t_4.clone(), t_8);
if (t_9) != 0 {
r_16 = t_3;
} else {
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
t_10 = k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kaad9007d();
t_11 = k_strata_kernel_debug_types_Action_c1269c7d(t_4);
t_12 = k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k857903a0();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = __nm_cat(t_10, &*{t_13});
t_15 = __nm_cat(a2.clone(), &*{t_14});
r_16 = { let mut __t = t_3; let __v = t_15; __nm_push("strata.kernel.ledger_policy.policy_problems", &mut __t, __v); __t };
}
t_3 = r_16;
t_5 = (t_5).wrapping_add(1u64);
}
x_17 = t_3;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e37c2cf::C0 => {
r_26 = x_17;
}
__nm_Tstd_Option_1e37c2cf::C1(__f0) => {
let mut v_18: Tstrata_types_LedgerUnit;
let mut r_21: u8;
let mut r_25: Arc<Vec<Arc<String>>>;
v_18 = __f0;
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_21 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
let mut v_19: Tstrata_types_LedgerDeclarations;
let mut t_20: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>;
v_19 = __f0;
t_20 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
r_21 = k_std_map_has_cccebae6_u(t_20, v_19.f_0, v_18.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_21) != 0 {
r_25 = x_17;
} else {
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
t_22 = k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kd93ff5ca();
t_23 = __nm_cat(t_22, &*{v_18.f_0});
t_24 = __nm_cat(a2, &*{t_23});
r_25 = { let mut __t = x_17; let __v = t_24; __nm_push("strata.kernel.ledger_policy.policy_problems", &mut __t, __v); __t };
}
r_26 = r_25;
}
_ => {
__nm_trap();
}
}
}
r_27 = r_26;
}
_ => {
r_27 = a3;
}
}
}
return r_27;
}

fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k857903a0__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not fit the ledger, which policies only let be read"));
}

pub fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k857903a0() -> Arc<String> { __nm_konst(10547254863310625618u64, "k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k857903a0", k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k857903a0__nm_init) }

fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k922f71b0__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k922f71b0() -> Tstrata_types_Action { __nm_konst(342233912115909685u64, "k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k922f71b0", k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k922f71b0__nm_init) }

fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kaad9007d__nm_init() -> Arc<String> {
return Arc::new(String::from(": action "));
}

pub fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kaad9007d() -> Arc<String> { __nm_konst(8296131814199508021u64, "k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kaad9007d", k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kaad9007d__nm_init) }

fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kd93ff5ca__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown ledger unit "));
}

pub fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kd93ff5ca() -> Arc<String> { __nm_konst(2938632790035368494u64, "k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kd93ff5ca", k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kd93ff5ca__nm_init) }

pub fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u(mut a0: Tstrata_types_LedgerDeclarations, mut a1: Tstrata_types_LedgerPoolName, mut a2: Tstrata_types_LedgerPoolDecl, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_14: Arc<Vec<Arc<String>>>;
{ let __nm_s = a2.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_be921c6a::C0 => {
r_14 = a3;
}
__nm_Tstd_Option_be921c6a::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerPoolName;
let mut t_1: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>;
let mut t_2: u8;
let mut t_3: u8;
let mut r_13: Arc<Vec<Arc<String>>>;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_2 = k_std_map_has_b0354769_u(t_1, a0.f_1.clone(), v_0.clone());
t_3 = ((t_2) ^ (1u8));
if (t_3) != 0 {
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
t_4 = k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k6013da2a();
t_5 = __nm_cat(t_4, &*{a1.f_0});
t_6 = k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_kef039b6d();
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = __nm_cat(t_7, &*{v_0.f_0});
t_9 = k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k5ba496d7();
t_10 = __nm_cat(t_8, &*{t_9});
r_13 = { let mut __t = a3; let __v = t_10; __nm_push("strata.kernel.ledger.pool_parent_problems", &mut __t, __v); __t };
} else {
let mut t_11: Arc<Vec<Tstrata_types_LedgerPoolName>>;
let mut t_12: Arc<Vec<Tstrata_types_LedgerPoolName>>;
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
'l_tail: loop {
__nm_tick("strata.kernel.ledger.pool_parent_problems/loop0");
let mut t_0: u8;
let mut r_52: Arc<Vec<Arc<String>>>;
t_0 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(a3.clone(), a2.clone());
if (t_0) != 0 {
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
t_1 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka5a96795();
t_2 = __nm_cat(t_1, &*{a2.f_0});
t_3 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k99c7ff5f();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1.f_0});
t_6 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k6e1b8469();
t_7 = __nm_cat(t_5, &*{t_6});
r_52 = { let mut __t = a5; let __v = t_7; __nm_push("strata.kernel.ledger.pool_parent_problems/loop0", &mut __t, __v); __t };
} else {
let mut t_10: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>;
let mut t_11: u8;
let mut r_51: Arc<Vec<Arc<String>>>;
t_10 = { let __c0 = a3.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> u8 { k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_l_8(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>) };
t_11 = k_std_array_any_30dea2ad_u(t_10, a4.clone());
if (t_11) != 0 {
r_51 = a5;
} else {
let mut x_12: Arc<Vec<Tstrata_types_LedgerPoolName>>;
let mut t_13: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>;
let mut t_14: Tstd_Option_3b4505b3;
let mut r_50: Arc<Vec<Arc<String>>>;
x_12 = { let mut __t = a4; let __v = a3.clone(); __nm_push("strata.kernel.ledger.pool_parent_problems/loop0", &mut __t, __v); __t };
t_13 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_14 = k_std_map_get_9b4ae5b4_u(t_13, a0.clone(), a3);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3b4505b3::C0 => {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: u8;
let mut r_30: Arc<Vec<Arc<String>>>;
t_15 = k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(0u8);
t_16 = __nm_bofu((((x_12.len() as u64)) as u128));
t_17 = __nm_blt(t_15, t_16);
if (t_17) != 0 {
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Big;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Big;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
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
let mut v_31: Tstrata_types_LedgerPoolDecl;
let mut r_49: Arc<Vec<Arc<String>>>;
v_31 = __f0;
{ let __nm_s = v_31.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_be921c6a::C0 => {
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: u8;
let mut r_47: Arc<Vec<Arc<String>>>;
t_32 = k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(0u8);
t_33 = __nm_bofu((((x_12.len() as u64)) as u128));
t_34 = __nm_blt(t_32, t_33);
if (t_34) != 0 {
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Big;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Big;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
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
let mut v_48: Tstrata_types_LedgerPoolName;
let mut tcp_a0: Tstd_Map_19741f96;
let mut tcp_a1: Tstrata_types_LedgerPoolName;
let mut tcp_a2: Tstrata_types_LedgerPoolName;
let mut tcp_a3: Tstrata_types_LedgerPoolName;
let mut tcp_a4: Arc<Vec<Tstrata_types_LedgerPoolName>>;
let mut tcp_a5: Arc<Vec<Arc<String>>>;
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

pub fn k_strata_kernel_limits_MAX_AGGREGATES_PER__65799278(mut a0: u8) -> Big {
return Big::S(20i64);
}

pub fn k_strata_kernel_limits_MAX_AUTOMATION_STEP_6aa34591(mut a0: u8) -> Big {
return Big::S(50i64);
}

pub fn k_strata_kernel_limits_MAX_CAPABILITIES_0b0ce2a3(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_limits_MAX_FAN_OUT_BATCH_5533b45b(mut a0: u8) -> u32 {
return 100u32;
}

pub fn k_strata_kernel_limits_MAX_HOLD_RULES_12f9d6d0(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_limits_MAX_LEDGER_ACCOUNT__7bea6e88(mut a0: u8) -> Big {
return Big::S(10000i64);
}

pub fn k_strata_kernel_limits_MAX_LEDGER_POOLS_d699db06(mut a0: u8) -> Big {
return Big::S(64i64);
}

pub fn k_strata_kernel_limits_MAX_LEDGER_REASON_B_be5c5555(mut a0: u8) -> Big {
return Big::S(256i64);
}

pub fn k_strata_kernel_limits_MAX_LEDGER_TRANSACT_14652963(mut a0: u8) -> Big {
return Big::S(64i64);
}

pub fn k_strata_kernel_limits_MAX_LEDGER_UNITS_15bb57fc(mut a0: u8) -> Big {
return Big::S(64i64);
}

pub fn k_strata_kernel_limits_MAX_LIST_LEN_6cffaf8e(mut a0: u8) -> Big {
return Big::S(1000i64);
}

pub fn k_strata_kernel_limits_MAX_OPERATION_POSTI_9cef5e1b(mut a0: u8) -> Big {
return Big::S(8i64);
}

pub fn k_strata_kernel_limits_MAX_OPERATION_STEPS_e9265882(mut a0: u8) -> Big {
return Big::S(16i64);
}

pub fn k_strata_kernel_limits_MAX_RECORD_BYTES_71423516(mut a0: u8) -> Big {
return Big::S(262144i64);
}

pub fn k_strata_kernel_limits_MAX_SETTINGS_2869536e(mut a0: u8) -> Big {
return Big::S(500i64);
}

pub fn k_strata_kernel_limits_MAX_STEP_ATTEMPTS_43a21dcc(mut a0: u8) -> u32 {
return 10u32;
}

pub fn k_strata_kernel_limits_MAX_STEP_DELAY_MS_5296e9fc(mut a0: u8) -> u64 {
return 86400000u64;
}

pub fn k_strata_kernel_limits_MAX_STEP_TIMEOUT_MS_011e3d9e(mut a0: u8) -> u64 {
return 900000u64;
}

pub fn k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(mut a0: u8) -> Big {
return Big::S(65536i64);
}

pub fn k_strata_kernel_limits_MAX_SUMMARY_FAN_OUT_392c7181(mut a0: u8) -> u32 {
return 64u32;
}

pub fn k_strata_kernel_limits_MAX_TOP_LEN_70abd6e7(mut a0: u8) -> u32 {
return 100u32;
}

pub fn k_strata_kernel_limits_MAX_TRIGGERS_2a438558(mut a0: u8) -> Big {
return Big::S(100i64);
}

pub fn k_strata_kernel_limits_MAX_UNIQUE_BYTES_068b4933(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_limits_MAX_UNIQUE_FIELDS_52abc6d1(mut a0: u8) -> Big {
return Big::S(4i64);
}

pub fn k_strata_kernel_limits_MAX_WAIT_MS_426370d3(mut a0: u8) -> u64 {
return 31622400000u64;
}

pub fn k_strata_kernel_limits_MIN_UNIQUE_FIELDS_6545d3e7(mut a0: u8) -> Big {
return Big::S(2i64);
}

pub fn k_strata_kernel_limits_value_problem_5fb13762(mut a0: Tstrata_types_Value) -> Tstd_Option_ac72a09a {
let mut r_38: Tstd_Option_ac72a09a;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_2: Arc<String>;
let mut x_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_14: Tstd_Option_ac72a09a;
v_2 = __f0;
x_3 = __nm_bofu(((__nm_sblen(&*{v_2})) as u128));
t_4 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_5 = __nm_blt(t_4, x_3.clone());
if (t_5) != 0 {
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Big;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
t_6 = k_strata_kernel_limits_value_problem_5fb13762_kafd63dcd();
t_7 = __nm_bdec(x_3);
t_8 = k_strata_kernel_limits_value_problem_5fb13762_k1375d8bf();
t_9 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_10 = __nm_bdec(t_9);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = __nm_cat(t_7, &*{t_11});
t_13 = __nm_cat(t_6, &*{t_12});
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_13)) };
} else {
r_14 = k_strata_kernel_limits_value_problem_5fb13762_k4d542e99();
}
r_38 = r_14;
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_17: Arc<Vec<Tstrata_types_Value>>;
let mut x_18: Big;
let mut t_19: Big;
let mut t_20: u8;
let mut r_37: Tstd_Option_ac72a09a;
v_17 = __f0;
x_18 = __nm_bofu((((v_17.len() as u64)) as u128));
t_19 = k_strata_kernel_limits_MAX_LIST_LEN_6cffaf8e(0u8);
t_20 = __nm_blt(t_19, x_18.clone());
if (t_20) != 0 {
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Big;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
t_21 = k_strata_kernel_limits_value_problem_5fb13762_k7df9a1e1();
t_22 = __nm_bdec(x_18);
t_23 = k_strata_kernel_limits_value_problem_5fb13762_ke25b6a3c();
t_24 = k_strata_kernel_limits_MAX_LIST_LEN_6cffaf8e(0u8);
t_25 = __nm_bdec(t_24);
t_26 = __nm_cat(t_23, &*{t_25});
t_27 = __nm_cat(t_22, &*{t_26});
t_28 = __nm_cat(t_21, &*{t_27});
r_37 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_28)) };
} else {
let mut t_29: Tstd_Option_ac72a09a;
let mut t_30: Tstd_Option_ac72a09a;
let mut t_32: u64;
let mut t_33: u64;
t_29 = k_strata_kernel_limits_value_problem_5fb13762_k4d542e99();
t_30 = t_29;
t_32 = 0u64;
t_33 = (v_17.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.limits.value_problem");
let mut t_31: Tstrata_types_Value;
let mut r_36: Tstd_Option_ac72a09a;
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = v_17[__nm_ix(t_32)].clone();
{ let __nm_s = t_30.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_36 = k_strata_kernel_limits_value_problem_5fb13762(t_31);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_36 = t_30;
}
_ => {
__nm_trap();
}
}
}
t_30 = r_36;
t_32 = (t_32).wrapping_add(1u64);
}
r_37 = t_30;
}
r_38 = r_37;
}
_ => {
r_38 = k_strata_kernel_limits_value_problem_5fb13762_k4d542e99();
}
}
}
return r_38;
}

fn k_strata_kernel_limits_value_problem_5fb13762_k1375d8bf__nm_init() -> Arc<String> {
return Arc::new(String::from(" bytes is longer than the maximum of "));
}

pub fn k_strata_kernel_limits_value_problem_5fb13762_k1375d8bf() -> Arc<String> { __nm_konst(11575566605509584819u64, "k_strata_kernel_limits_value_problem_5fb13762_k1375d8bf", k_strata_kernel_limits_value_problem_5fb13762_k1375d8bf__nm_init) }

fn k_strata_kernel_limits_value_problem_5fb13762_k4d542e99__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_limits_value_problem_5fb13762_k4d542e99() -> Tstd_Option_ac72a09a { __nm_konst(6877422709470167533u64, "k_strata_kernel_limits_value_problem_5fb13762_k4d542e99", k_strata_kernel_limits_value_problem_5fb13762_k4d542e99__nm_init) }

fn k_strata_kernel_limits_value_problem_5fb13762_k7df9a1e1__nm_init() -> Arc<String> {
return Arc::new(String::from("a list of "));
}

pub fn k_strata_kernel_limits_value_problem_5fb13762_k7df9a1e1() -> Arc<String> { __nm_konst(11645508903138843390u64, "k_strata_kernel_limits_value_problem_5fb13762_k7df9a1e1", k_strata_kernel_limits_value_problem_5fb13762_k7df9a1e1__nm_init) }

fn k_strata_kernel_limits_value_problem_5fb13762_kafd63dcd__nm_init() -> Arc<String> {
return Arc::new(String::from("a string of "));
}

pub fn k_strata_kernel_limits_value_problem_5fb13762_kafd63dcd() -> Arc<String> { __nm_konst(12458740116355258797u64, "k_strata_kernel_limits_value_problem_5fb13762_kafd63dcd", k_strata_kernel_limits_value_problem_5fb13762_kafd63dcd__nm_init) }

fn k_strata_kernel_limits_value_problem_5fb13762_ke25b6a3c__nm_init() -> Arc<String> {
return Arc::new(String::from(" items is longer than the maximum of "));
}

pub fn k_strata_kernel_limits_value_problem_5fb13762_ke25b6a3c() -> Arc<String> { __nm_konst(4917367067360410283u64, "k_strata_kernel_limits_value_problem_5fb13762_ke25b6a3c", k_strata_kernel_limits_value_problem_5fb13762_ke25b6a3c__nm_init) }

pub fn k_strata_kernel_object_meta_problems_6349296e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeDef>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_map_values_0e7cc881(a0.f_1.clone());
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.object_meta.problems");
let mut t_2: Tstrata_types_ObjectTypeDef;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut x_8: Arc<String>;
let mut r_33: Arc<Vec<Arc<String>>>;
let mut x_34: Arc<Vec<Arc<String>>>;
let mut t_35: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_36: Arc<Vec<Arc<String>>>;
let mut t_38: u64;
let mut t_39: u64;
let mut x_74: Arc<Vec<Arc<String>>>;
let mut r_76: Arc<Vec<Arc<String>>>;
let mut x_77: Arc<Vec<Arc<String>>>;
let mut r_97: Arc<Vec<Arc<String>>>;
let mut x_98: Arc<Vec<Arc<String>>>;
let mut r_114: Arc<Vec<Arc<String>>>;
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
let mut v_9: Tstrata_types_RetentionRule;
v_9 = __f0.clone();
r_33 = k_strata_kernel_object_meta_problems_6349296e_u_o0(v_9, x_8.clone(), t_1, t_2.clone());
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
let mut t_37: Tstrata_types_FieldDef;
let mut r_73: Arc<Vec<Arc<String>>>;
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = t_35[__nm_ix(t_38)].clone();
{ let __nm_s = t_37.f_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_73 = t_36;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
let mut v_41: Tstrata_types_PersonalDeclaration;
v_41 = __f0.clone();
r_73 = k_strata_kernel_object_meta_problems_6349296e_u_o1(v_41, t_36, t_2.clone(), t_37);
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
let mut v_75: Tstrata_types_PublicationDef;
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
let mut v_78: Tstrata_types_FieldId;
v_78 = __f0.clone();
r_97 = k_strata_kernel_object_meta_problems_6349296e_u_o2(t_2.clone(), v_78, x_8.clone(), x_77);
}
_ => {
__nm_trap();
}
}
}
x_98 = r_97;
{ let __nm_s = t_2.f_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_114 = x_98;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_99: Tstrata_types_FieldId;
v_99 = __f0.clone();
r_114 = k_strata_kernel_object_meta_problems_6349296e_u_o3(t_2, v_99, x_8, x_98);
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

pub fn k_strata_kernel_object_meta_problems_6349296e_u_o0(mut v_9: Tstrata_types_RetentionRule, mut x_8: Arc<String>, mut t_1: Arc<Vec<Arc<String>>>, mut t_2: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Arc<String>>> {
let mut t_10: u8;
let mut r_13: Arc<Vec<Arc<String>>>;
let mut x_14: Arc<Vec<Arc<String>>>;
let mut r_32: Arc<Vec<Arc<String>>>;
let mut r_33: Arc<Vec<Arc<String>>>;
t_10 = (((v_9.f_0) == (0u32)) as u8);
if (t_10) != 0 {
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
t_11 = k_strata_kernel_object_meta_problems_6349296e_u_k0ee0d3c0();
t_12 = __nm_cat(x_8.clone(), &*{t_11});
r_13 = { let mut __t = t_1; let __v = t_12; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
} else {
r_13 = t_1;
}
x_14 = r_13;
{ let __nm_s = v_9.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
let mut v_15: Tstrata_types_FieldId;
let mut t_16: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_17: Tstd_Option_0e9265c3;
let mut r_31: Arc<Vec<Arc<String>>>;
v_15 = __f0;
t_16 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_17 = k_std_map_get_57f6cd71_u(t_16, t_2.f_2, v_15.clone());
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
t_18 = k_strata_kernel_object_meta_problems_6349296e_u_kfd47586d();
t_19 = __nm_cat(x_8, &*{t_18});
t_20 = __nm_cat(t_19, &*{v_15.f_0});
r_31 = { let mut __t = x_14; let __v = t_20; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_21: Tstrata_types_FieldDef;
let mut t_22: Tstrata_types_FieldType;
let mut t_23: u8;
let mut t_24: u8;
let mut r_30: Arc<Vec<Arc<String>>>;
v_21 = __f0;
t_22 = k_strata_kernel_object_meta_problems_6349296e_u_k6f96d180();
t_23 = k_strata_types_FieldType_eq_ed28b960_u(v_21.f_2, t_22);
t_24 = ((t_23) ^ (1u8));
if (t_24) != 0 {
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
t_25 = k_strata_kernel_object_meta_problems_6349296e_u_k209dfb2f();
t_26 = __nm_cat(x_8, &*{t_25});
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
r_32 = x_14;
}
}
}
r_33 = r_32;
return r_33;
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_o1(mut v_41: Tstrata_types_PersonalDeclaration, mut t_36: Arc<Vec<Arc<String>>>, mut t_2: Tstrata_types_ObjectTypeDef, mut t_37: Tstrata_types_FieldDef) -> Arc<Vec<Arc<String>>> {
let mut r_72: Arc<Vec<Arc<String>>>;
let mut r_73: Arc<Vec<Arc<String>>>;
{ let __nm_s = v_41.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
r_72 = t_36;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
let mut v_42: Tstrata_types_FieldId;
let mut t_43: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_44: Tstd_Option_0e9265c3;
let mut r_71: Arc<Vec<Arc<String>>>;
v_42 = __f0;
t_43 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_44 = k_std_map_get_57f6cd71_u(t_43, t_2.f_2, v_42.clone());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
t_45 = t_2.f_0.f_0;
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
let mut v_53: Tstrata_types_FieldDef;
let mut t_54: u8;
let mut t_55: u8;
let mut r_70: Arc<Vec<Arc<String>>>;
v_53 = __f0;
t_54 = k_strata_kernel_object_meta_subject_holds__18503fb4(v_53.f_2.clone());
t_55 = ((t_54) ^ (1u8));
if (t_55) != 0 {
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
t_56 = t_2.f_0.f_0;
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
return r_73;
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_o2(mut t_2: Tstrata_types_ObjectTypeDef, mut v_78: Tstrata_types_FieldId, mut x_8: Arc<String>, mut x_77: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_79: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_80: Tstd_Option_0e9265c3;
let mut r_96: Arc<Vec<Arc<String>>>;
let mut r_97: Arc<Vec<Arc<String>>>;
t_79 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_80 = k_std_map_get_57f6cd71_u(t_79, t_2.f_2, v_78.clone());
{ let __nm_s = t_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
t_81 = k_strata_kernel_object_meta_problems_6349296e_u_k17360e82();
t_82 = __nm_cat(x_8, &*{t_81});
t_83 = __nm_cat(t_82, &*{v_78.f_0});
t_84 = k_strata_kernel_object_meta_problems_6349296e_u_k5eb30b0d();
t_85 = __nm_cat(t_83, &*{t_84});
r_96 = { let mut __t = x_77; let __v = t_85; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_86: Tstrata_types_FieldDef;
let mut t_87: Tstrata_types_FieldType;
let mut t_88: u8;
let mut t_89: u8;
let mut r_95: Arc<Vec<Arc<String>>>;
v_86 = __f0;
t_87 = k_strata_kernel_object_meta_problems_6349296e_u_k8f889cd7();
t_88 = k_strata_types_FieldType_eq_ed28b960_u(v_86.f_2, t_87);
t_89 = ((t_88) ^ (1u8));
if (t_89) != 0 {
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
t_90 = k_strata_kernel_object_meta_problems_6349296e_u_k17360e82();
t_91 = __nm_cat(x_8, &*{t_90});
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
return r_97;
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_o3(mut t_2: Tstrata_types_ObjectTypeDef, mut v_99: Tstrata_types_FieldId, mut x_8: Arc<String>, mut x_98: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_100: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_101: u8;
let mut t_102: u8;
let mut r_108: Arc<Vec<Arc<String>>>;
let mut x_109: Arc<Vec<Arc<String>>>;
let mut r_113: Arc<Vec<Arc<String>>>;
let mut r_114: Arc<Vec<Arc<String>>>;
t_100 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_101 = k_std_map_has_e02d1ba1_u(t_100, t_2.f_2, v_99.clone());
t_102 = ((t_101) ^ (1u8));
if (t_102) != 0 {
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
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
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
t_110 = k_strata_kernel_object_meta_problems_6349296e_u_kaa47832d();
t_111 = __nm_cat(x_8, &*{t_110});
r_113 = { let mut __t = x_109; let __v = t_111; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
r_113 = x_109;
}
_ => {
__nm_trap();
}
}
}
r_114 = r_113;
return r_114;
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_types_PublicationDef, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut x_0: Tstrata_types_ObjectTypeId;
let mut t_1: Arc<String>;
let mut x_2: Arc<String>;
let mut x_3: Tstd_Map_32c06dab;
let mut x_4: Tstrata_types_FieldId;
let mut x_5: Arc<String>;
let mut x_6: Arc<String>;
let mut x_7: Arc<String>;
let mut x_8: Tstd_Option_ac72a09a;
let mut x_9: Tstd_Option_ac72a09a;
let mut x_10: Tstd_Option_e67dac91;
let mut x_11: Tstd_Option_95a49c0d;
let mut x_12: Tstd_Option_e67dac91;
let mut x_13: Tstd_Map_c971934e;
let mut x_14: Tstd_Option_cd1e9084;
let mut t_15: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_16: u8;
let mut r_22: Arc<Vec<Arc<String>>>;
let mut x_23: Arc<Vec<Arc<String>>>;
let mut t_24: Arc<Vec<Tstrata_types_WorkflowDef>>;
let mut t_25: Tstd_Option_357aef69;
let mut t_26: Tstd_Option_357aef69;
let mut t_28: u64;
let mut t_29: u64;
let mut x_37: Tstd_Option_357aef69;
let mut r_110: Arc<Vec<Arc<String>>>;
let mut x_111: Arc<Vec<Arc<String>>>;
let mut r_113: u8;
let mut r_115: u8;
let mut t_116: u8;
let mut t_117: u8;
let mut r_120: Arc<Vec<Arc<String>>>;
let mut x_121: Arc<Vec<Arc<String>>>;
let mut r_141: Arc<Vec<Arc<String>>>;
let mut x_142: Arc<Vec<Arc<String>>>;
let mut r_154: Arc<Vec<Arc<String>>>;
let mut x_155: Arc<Vec<Arc<String>>>;
let mut r_165: Arc<Vec<Arc<String>>>;
let mut x_166: Arc<Vec<Arc<String>>>;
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
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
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
let mut t_27: Tstrata_types_WorkflowDef;
let mut r_36: Tstd_Option_357aef69;
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = t_24[__nm_ix(t_28)].clone();
{ let __nm_s = t_26.clone();
match &*__nm_s.v {
__nm_Tstd_Option_357aef69::C0 => {
let mut t_31: u8;
let mut t_32: u8;
let mut t_33: u8;
let mut r_34: Tstd_Option_357aef69;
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
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
t_38 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke2131978();
t_39 = __nm_cat(x_2.clone(), &*{t_38});
t_40 = __nm_cat(t_39, &*{x_0.f_0});
t_41 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k6a8de0a2();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = __nm_cat(t_42, &*{x_4.f_0});
r_110 = { let mut __t = x_23; let __v = t_43; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_357aef69::C1(__f0) => {
let mut v_44: Tstrata_types_WorkflowDef;
v_44 = __f0;
r_110 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_o0(v_44, x_5, x_23, x_2.clone(), x_6, x_7, x_8.clone(), x_9.clone());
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
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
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
let mut v_122: Tstrata_types_FieldId;
v_122 = __f0;
r_141 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_o1(x_3.clone(), v_122, x_2.clone(), x_121);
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
let mut v_143: Tstrata_types_WorkflowId;
v_143 = __f0;
r_154 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_o2(x_13, v_143, x_14, x_142, x_2.clone());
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
let mut v_156: Tstrata_types_FieldId;
let mut t_157: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_158: u8;
let mut r_164: Arc<Vec<Arc<String>>>;
v_156 = __f0;
t_157 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_158 = k_std_map_has_e02d1ba1_u(t_157, x_3, v_156.clone());
if (t_158) != 0 {
r_164 = x_155;
} else {
let mut t_159: Arc<String>;
let mut t_160: Arc<String>;
let mut t_161: Arc<String>;
let mut t_162: Arc<String>;
let mut t_163: Arc<String>;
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

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_o0(mut v_44: Tstrata_types_WorkflowDef, mut x_5: Arc<String>, mut x_23: Arc<Vec<Arc<String>>>, mut x_2: Arc<String>, mut x_6: Arc<String>, mut x_7: Arc<String>, mut x_8: Tstd_Option_ac72a09a, mut x_9: Tstd_Option_ac72a09a) -> Arc<Vec<Arc<String>>> {
let mut x_45: Tstd_Set_284063f7;
let mut x_46: Tstrata_types_WorkflowId;
let mut t_47: Tstd_Option_ac72a09a;
let mut r_58: Arc<Vec<Arc<String>>>;
let mut x_59: Arc<Vec<Arc<String>>>;
let mut t_60: Tstd_Option_ac72a09a;
let mut r_71: Arc<Vec<Arc<String>>>;
let mut x_72: Arc<Vec<Arc<String>>>;
let mut t_73: Tstd_Option_ac72a09a;
let mut r_84: Arc<Vec<Arc<String>>>;
let mut x_85: Arc<Vec<Arc<String>>>;
let mut r_96: Arc<Vec<Arc<String>>>;
let mut x_97: Arc<Vec<Arc<String>>>;
let mut r_108: Arc<Vec<Arc<String>>>;
let mut x_109: Arc<Vec<Arc<String>>>;
let mut r_110: Arc<Vec<Arc<String>>>;
x_45 = k_strata_kernel_schema_WorkflowDef_states_4fe6fe87(v_44.clone());
x_46 = v_44.f_0;
t_47 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_5)) };
{ let __nm_s = t_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_58 = x_23;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_48: Arc<String>;
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: u8;
let mut r_57: Arc<Vec<Arc<String>>>;
v_48 = __f0;
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_std_set_has_d3ea80de_u(t_49, x_45.clone(), v_48.clone());
if (t_50) != 0 {
r_57 = x_23;
} else {
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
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
let mut v_61: Arc<String>;
let mut t_62: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_63: u8;
let mut r_70: Arc<Vec<Arc<String>>>;
v_61 = __f0;
t_62 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_63 = k_std_set_has_d3ea80de_u(t_62, x_45.clone(), v_61.clone());
if (t_63) != 0 {
r_70 = x_59;
} else {
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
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
let mut v_74: Arc<String>;
let mut t_75: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_76: u8;
let mut r_83: Arc<Vec<Arc<String>>>;
v_74 = __f0;
t_75 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_76 = k_std_set_has_d3ea80de_u(t_75, x_45.clone(), v_74.clone());
if (t_76) != 0 {
r_83 = x_72;
} else {
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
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
{ let __nm_s = x_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_96 = x_85;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_86: Arc<String>;
let mut t_87: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_88: u8;
let mut r_95: Arc<Vec<Arc<String>>>;
v_86 = __f0;
t_87 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_88 = k_std_set_has_d3ea80de_u(t_87, x_45.clone(), v_86.clone());
if (t_88) != 0 {
r_95 = x_85;
} else {
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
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
{ let __nm_s = x_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_108 = x_97;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_98: Arc<String>;
let mut t_99: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_100: u8;
let mut r_107: Arc<Vec<Arc<String>>>;
v_98 = __f0;
t_99 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_100 = k_std_set_has_d3ea80de_u(t_99, x_45, v_98.clone());
if (t_100) != 0 {
r_107 = x_97;
} else {
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
t_101 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kf61a8bff();
t_102 = __nm_cat(x_2, &*{t_101});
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
return r_110;
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_o1(mut x_3: Tstd_Map_32c06dab, mut v_122: Tstrata_types_FieldId, mut x_2: Arc<String>, mut x_121: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_123: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut x_124: Tstd_Option_0e9265c3;
let mut r_140: Arc<Vec<Arc<String>>>;
let mut r_141: Arc<Vec<Arc<String>>>;
t_123 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_124 = k_std_map_get_57f6cd71_u(t_123, x_3, v_122.clone());
{ let __nm_s = x_124;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
t_125 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k279a5745();
t_126 = __nm_cat(x_2, &*{t_125});
t_127 = __nm_cat(t_126, &*{v_122.f_0});
t_128 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k4c1f1ac5();
t_129 = __nm_cat(t_127, &*{t_128});
r_140 = { let mut __t = x_121; let __v = t_129; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_130: Tstrata_types_FieldDef;
let mut t_131: Tstrata_types_FieldType;
let mut t_132: u8;
let mut t_133: u8;
let mut r_139: Arc<Vec<Arc<String>>>;
v_130 = __f0;
t_131 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k45fcad17();
t_132 = k_strata_types_FieldType_eq_ed28b960_u(v_130.f_2, t_131);
t_133 = ((t_132) ^ (1u8));
if (t_133) != 0 {
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
t_134 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k279a5745();
t_135 = __nm_cat(x_2, &*{t_134});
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
return r_141;
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_o2(mut x_13: Tstd_Map_c971934e, mut v_143: Tstrata_types_WorkflowId, mut x_14: Tstd_Option_cd1e9084, mut x_142: Arc<Vec<Arc<String>>>, mut x_2: Arc<String>) -> Arc<Vec<Arc<String>>> {
let mut t_144: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
let mut t_145: u8;
let mut r_148: u8;
let mut t_149: u8;
let mut r_153: Arc<Vec<Arc<String>>>;
let mut r_154: Arc<Vec<Arc<String>>>;
t_144 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_145 = k_std_map_has_7cb01060_u(t_144, x_13, v_143.clone());
{ let __nm_s = x_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
r_148 = 0u8;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
let mut v_146: Tstd_Map_2d8a65c3;
let mut t_147: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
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
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
t_150 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k484e6486();
t_151 = __nm_cat(x_2, &*{t_150});
t_152 = __nm_cat(t_151, &*{v_143.f_0});
r_153 = { let mut __t = x_142; let __v = t_152; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_154 = r_153;
return r_154;
}

pub fn k_strata_kernel_object_meta_subject_holds__18503fb4(mut a0: Tstrata_types_FieldType) -> u8 {
let mut r_13: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_2: Tstrata_types_FieldType;
let mut r_9: u8;
v_2 = __f0;
{ let __nm_s = v_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_9 = 1u8;
}
_ => {
r_9 = 0u8;
}
}
}
r_13 = r_9;
}
_ => {
r_13 = 0u8;
}
}
}
return r_13;
}

pub fn k_strata_kernel_read_visible_a84b410e_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Timestamp) -> u8 {
let mut t_0: Tstrata_types_Action;
let mut t_1: Tstrata_types_Resource;
let mut t_2: Tstrata_kernel_rules_Subject;
let mut t_3: Tstd_Option_af2ab5ca;
let mut t_4: Tstd_Tuple2_2c640bef;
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

pub fn k_strata_kernel_rules_Lookup_by_fields_172f92bc_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Map_53439446) -> Tstrata_types_Result_ead41353 {
let mut x_0: Tstrata_types_StateNeed;
let mut t_1: u8;
let mut r_17: Tstrata_types_Result_ead41353;
x_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C4(a1.clone(), a2.clone())) };
t_1 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1, x_0.clone());
if (t_1) != 0 {
let mut t_9: Arc<dyn Fn(Tstrata_types_Record) -> u8>;
let mut t_10: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_11: Tstd_Map_4bb70482;
let mut x_12: Tstd_Option_91f6afcc;
let mut r_14: Arc<Vec<Tstrata_types_Record>>;
let mut t_15: Arc<Vec<Tstrata_types_Record>>;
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
let mut v_13: Tstd_Map_b6bfd7da;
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
let mut t_16: Tstrata_types_DomainError;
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
let mut t_6: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>;
let mut t_8: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
t_6 = { let __c0 = a0; (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_l_3(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_8 = k_std_map_entries_53c3aff2(cp_7);
return k_std_array_all_ed145705_u(t_6, t_8);
}

pub fn k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_l_3(mut cp_4: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_5: Tstrata_types_Value;
t_5 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_4, a0.f_0);
return k_strata_types_Value_eq_f48447d0_u(t_5, a0.f_1);
}

pub fn k_strata_kernel_rules_Validation_fail_38a7897f_u(mut a0: Tstrata_kernel_rules_Validation, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstrata_kernel_rules_Validation {
let mut t_0: Tstrata_types_Check;
let mut t_1: Tstrata_kernel_rules_Failure;
let mut t_2: Arc<Vec<Tstrata_kernel_rules_Failure>>;
t_0 = k_strata_kernel_intent_Check_fail_a37ca752_u(a2, a3);
t_1 = Tstrata_kernel_rules_Failure { f_0: t_0, f_1: a1 };
t_2 = { let mut __t = a0.f_1; let __v = t_1; __nm_push("strata.kernel.rules.Validation.fail", &mut __t, __v); __t };
return Tstrata_kernel_rules_Validation { f_0: a0.f_0, f_1: t_2 };
}

pub fn k_strata_kernel_rules_Validation_pass_d5a88897_u(mut a0: Tstrata_kernel_rules_Validation, mut a1: Arc<String>, mut a2: Arc<String>) -> Tstrata_kernel_rules_Validation {
let mut t_0: Tstrata_types_Check;
let mut t_1: Arc<Vec<Tstrata_types_Check>>;
t_0 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(a1, a2);
t_1 = { let mut __t = a0.f_0; let __v = t_0; __nm_push("strata.kernel.rules.Validation.pass", &mut __t, __v); __t };
return Tstrata_kernel_rules_Validation { f_0: t_1, f_1: a0.f_1 };
}

pub fn k_strata_kernel_rules_authorize_6067ffab_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_Principal, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut a6: Tstrata_kernel_rules_Subject, mut a7: Tstd_Option_af2ab5ca) -> Tstd_Tuple2_2c640bef {
let mut t_0: Tstd_Tuple3_77dd2460;
t_0 = k_strata_kernel_rules_authorize_needing_68404312_u(a0, a1, a2, a3, a4, a5, a6, a7);
return Tstd_Tuple2_2c640bef { f_0: t_0.f_0, f_1: t_0.f_1 };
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
let mut t_0: Arc<Vec<Tstrata_types_Check>>;
let mut t_1: Arc<Vec<Tstrata_kernel_rules_Failure>>;
let mut t_2: Tstrata_kernel_rules_Validation;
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
let mut t_0: Tstd_Map_53439446;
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

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_o0(mut x_9: Big, mut x_8: Big, mut x_2: Arc<String>, mut v_16: Tstrata_kernel_rules_Validation) -> Tstrata_types_Result_bdeb424f {
let mut t_17: u8;
let mut r_29: Tstrata_types_Result_bdeb424f;
let mut r_31: Tstrata_types_Result_bdeb424f;
t_17 = __nm_blt(x_9.clone(), x_8.clone());
if (t_17) != 0 {
let mut t_18: Tstrata_types_ErrorKind;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Tstrata_kernel_rules_Validation;
t_18 = k_strata_kernel_rules_validate_record_0aafab07_u_k43ce1928();
t_19 = k_strata_kernel_rules_validate_record_0aafab07_u_k427834a2();
t_20 = __nm_cat(t_19, &*{x_2});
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
return r_31;
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_o1(mut x_3: Tstd_Map_32c06dab, mut t_33: Tstrata_types_FieldId, mut x_2: Arc<String>, mut v_37: Tstrata_kernel_rules_Validation) -> Tstrata_types_Result_bdeb424f {
let mut t_38: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_39: u8;
let mut t_40: u8;
let mut r_49: Tstrata_types_Result_bdeb424f;
let mut r_51: Tstrata_types_Result_bdeb424f;
t_38 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_39 = k_std_map_has_e02d1ba1_u(t_38, x_3, t_33.clone());
t_40 = ((t_39) ^ (1u8));
if (t_40) != 0 {
let mut t_41: Tstrata_types_ErrorKind;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Tstrata_kernel_rules_Validation;
t_41 = k_strata_kernel_rules_validate_record_0aafab07_u_k840af07d();
t_42 = k_strata_kernel_rules_validate_record_0aafab07_u_k64c67119();
t_43 = k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83();
t_44 = __nm_cat(t_43, &*{t_33.f_0});
t_45 = __nm_cat(x_2, &*{t_44});
t_46 = __nm_cat(t_42, &*{t_45});
t_47 = k_strata_kernel_rules_validate_record_0aafab07_u_k235313d9();
t_48 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_37, t_41, t_46, t_47);
r_49 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_48)) };
} else {
r_49 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_37)) };
}
r_51 = r_49;
return r_51;
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_o2(mut a3: Tstrata_types_Record, mut t_53: Tstrata_types_FieldDef, mut x_2: Arc<String>, mut v_57: Tstrata_kernel_rules_Validation, mut a0: Tstrata_kernel_rules_Lookup, mut x_1: Tstrata_types_ObjectTypeId, mut x_6: Tstrata_types_RecordId, mut x_0: Tstrata_types_TenantState, mut a5: Tstrata_types_Principal, mut a6: Tstrata_types_Timestamp) -> Tstrata_types_Result_bdeb424f {
let mut x_58: Tstrata_types_Value;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut x_62: Arc<String>;
let mut t_63: u8;
let mut r_198: Tstrata_types_Result_bdeb424f;
let mut r_200: Tstrata_types_Result_bdeb424f;
x_58 = k_strata_kernel_state_Record_get_4ef205d7_u(a3, t_53.f_0.clone());
t_59 = k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83();
t_60 = t_53.f_0.f_0.clone();
t_61 = __nm_cat(t_59, &*{t_60});
x_62 = __nm_cat(x_2, &*{t_61});
t_63 = k_strata_kernel_types_Value_is_null_1f043704(x_58.clone());
if (t_63) != 0 {
let mut r_69: Tstrata_types_Result_bdeb424f;
if (t_53.f_3) != 0 {
let mut t_64: Tstrata_types_ErrorKind;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Tstrata_kernel_rules_Validation;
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
r_198 = k_strata_kernel_rules_validate_record_0aafab07_u_o3(t_53, x_62, v_57, x_58, a0, x_1, x_6, x_0, a5, a6);
}
r_200 = r_198;
return r_200;
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_o3(mut t_53: Tstrata_types_FieldDef, mut x_62: Arc<String>, mut v_57: Tstrata_kernel_rules_Validation, mut x_58: Tstrata_types_Value, mut a0: Tstrata_kernel_rules_Lookup, mut x_1: Tstrata_types_ObjectTypeId, mut x_6: Tstrata_types_RecordId, mut x_0: Tstrata_types_TenantState, mut a5: Tstrata_types_Principal, mut a6: Tstrata_types_Timestamp) -> Tstrata_types_Result_bdeb424f {
let mut r_73: Tstrata_kernel_rules_Validation;
let mut x_74: Tstrata_kernel_rules_Validation;
let mut t_75: Tstd_Option_ac72a09a;
let mut r_197: Tstrata_types_Result_bdeb424f;
let mut r_198: Tstrata_types_Result_bdeb424f;
if (t_53.f_3.clone()) != 0 {
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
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
r_197 = k_strata_kernel_rules_validate_record_0aafab07_u_o4(x_58, t_53, x_62, x_74, a0, x_1, x_6, x_0, a5, a6);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_192: Arc<String>;
let mut t_193: Tstrata_types_ErrorKind;
let mut t_194: Arc<String>;
let mut t_195: Arc<String>;
let mut t_196: Tstrata_kernel_rules_Validation;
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
return r_198;
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_o4(mut x_58: Tstrata_types_Value, mut t_53: Tstrata_types_FieldDef, mut x_62: Arc<String>, mut x_74: Tstrata_kernel_rules_Validation, mut a0: Tstrata_kernel_rules_Lookup, mut x_1: Tstrata_types_ObjectTypeId, mut x_6: Tstrata_types_RecordId, mut x_0: Tstrata_types_TenantState, mut a5: Tstrata_types_Principal, mut a6: Tstrata_types_Timestamp) -> Tstrata_types_Result_bdeb424f {
let mut t_76: Big;
let mut t_77: Big;
let mut t_78: u8;
let mut t_79: u8;
let mut r_191: Tstrata_types_Result_bdeb424f;
let mut r_197: Tstrata_types_Result_bdeb424f;
t_76 = k_strata_kernel_limits_MAX_UNIQUE_BYTES_068b4933(0u8);
t_77 = k_strata_kernel_limits_encoded_len_e589fe17(x_58.clone());
t_78 = __nm_blt(t_76, t_77);
t_79 = ((t_53.f_4.clone()) & (t_78));
if (t_79) != 0 {
let mut t_80: Tstrata_types_ErrorKind;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Big;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Tstrata_kernel_rules_Validation;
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
r_191 = k_strata_kernel_rules_validate_record_0aafab07_u_o5(t_53, x_58, x_62, x_74, a0, x_1, x_6, x_0, a5, a6);
}
r_197 = r_191;
return r_197;
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_o5(mut t_53: Tstrata_types_FieldDef, mut x_58: Tstrata_types_Value, mut x_62: Arc<String>, mut x_74: Tstrata_kernel_rules_Validation, mut a0: Tstrata_kernel_rules_Lookup, mut x_1: Tstrata_types_ObjectTypeId, mut x_6: Tstrata_types_RecordId, mut x_0: Tstrata_types_TenantState, mut a5: Tstrata_types_Principal, mut a6: Tstrata_types_Timestamp) -> Tstrata_types_Result_bdeb424f {
let mut t_90: u8;
let mut t_91: u8;
let mut r_190: Tstrata_types_Result_bdeb424f;
let mut r_191: Tstrata_types_Result_bdeb424f;
t_90 = k_strata_kernel_types_FieldType_admits_1f78a871_u(t_53.f_2.clone(), x_58.clone());
t_91 = ((t_90) ^ (1u8));
if (t_91) != 0 {
r_190 = k_strata_kernel_rules_validate_record_0aafab07_u_o6(x_62, t_53, x_58, x_74);
} else {
r_190 = k_strata_kernel_rules_validate_record_0aafab07_u_o7(x_62, t_53, x_74, a0, x_1, x_58, x_6, x_0, a5, a6);
}
r_191 = r_190;
return r_191;
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_o6(mut x_62: Arc<String>, mut t_53: Tstrata_types_FieldDef, mut x_58: Tstrata_types_Value, mut x_74: Tstrata_kernel_rules_Validation) -> Tstrata_types_Result_bdeb424f {
let mut t_92: Tstrata_types_ErrorKind;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Tstrata_kernel_rules_Validation;
let mut r_190: Tstrata_types_Result_bdeb424f;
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
return r_190;
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_o7(mut x_62: Arc<String>, mut t_53: Tstrata_types_FieldDef, mut x_74: Tstrata_kernel_rules_Validation, mut a0: Tstrata_kernel_rules_Lookup, mut x_1: Tstrata_types_ObjectTypeId, mut x_58: Tstrata_types_Value, mut x_6: Tstrata_types_RecordId, mut x_0: Tstrata_types_TenantState, mut a5: Tstrata_types_Principal, mut a6: Tstrata_types_Timestamp) -> Tstrata_types_Result_bdeb424f {
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut x_106: Tstrata_kernel_rules_Validation;
let mut r_144: Tstrata_types_Result_bdeb424f;
let mut r_189: Tstrata_types_Result_bdeb424f;
let mut r_190: Tstrata_types_Result_bdeb424f;
t_103 = k_strata_kernel_rules_validate_record_0aafab07_u_k0f223210();
t_104 = __nm_cat(t_103, &*{x_62.clone()});
t_105 = k_strata_kernel_types_FieldType_name_f8696b0f(t_53.f_2.clone());
x_106 = k_strata_kernel_rules_Validation_pass_d5a88897_u(x_74, t_104, t_105);
if (t_53.f_4) != 0 {
let mut t_107: Tstrata_types_Result_ead41353;
let mut r_143: Tstrata_types_Result_bdeb424f;
t_107 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(a0.clone(), x_1, t_53.f_0, x_58.clone());
{ let __nm_s = t_107;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_108: Arc<Vec<Tstrata_types_Record>>;
let mut t_109: Tstd_Option_f8e46209;
let mut t_110: Tstd_Option_f8e46209;
let mut t_112: u64;
let mut t_113: u64;
let mut x_120: Tstd_Option_f8e46209;
let mut r_141: Tstrata_kernel_rules_Validation;
v_108 = __f0;
t_109 = k_strata_kernel_rules_validate_record_0aafab07_u_k989505b3();
t_110 = t_109;
t_112 = 0u64;
t_113 = (v_108.len() as u64);
'l_L_114: loop {
__nm_tick("strata.kernel.rules.validate_record");
let mut t_111: Tstrata_types_Record;
let mut r_119: Tstd_Option_f8e46209;
if ((((t_112) >= (t_113)) as u8)) != 0 {
break 'l_L_114;
} else {
}
t_111 = v_108[__nm_ix(t_112)].clone();
{ let __nm_s = t_110.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
let mut t_115: u8;
let mut t_116: u8;
let mut r_117: Tstd_Option_f8e46209;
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
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
t_121 = k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6();
t_122 = __nm_cat(t_121, &*{x_62.clone()});
t_123 = k_strata_kernel_rules_validate_record_0aafab07_u_k06253bb4();
r_141 = k_strata_kernel_rules_Validation_pass_d5a88897_u(x_106, t_122, t_123);
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_124: Tstrata_types_Record;
let mut t_125: u8;
let mut r_140: Tstrata_kernel_rules_Validation;
v_124 = __f0;
t_125 = k_strata_kernel_read_visible_a84b410e_u(x_0, a5, v_124.clone(), a6);
if (t_125) != 0 {
let mut t_126: Tstrata_types_ErrorKind;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: u64;
let mut t_131: Big;
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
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
let mut t_136: Tstrata_types_ErrorKind;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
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
let mut v_142: Tstrata_types_DomainError;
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
let mut v_145: Tstrata_kernel_rules_Validation;
let mut t_146: Tstd_Option_7c596d00;
let mut r_187: Tstrata_types_Result_bdeb424f;
v_145 = __f0;
t_146 = k_strata_kernel_types_FieldType_ref_target_01044950(t_53.f_2);
{ let __nm_s = t_146;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_187 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_145)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_147: Tstd_Tuple3_80823475;
let mut t_148: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_149: Tstrata_types_Result_bdeb424f;
let mut t_150: Tstrata_types_Result_bdeb424f;
let mut t_152: u64;
let mut t_153: u64;
v_147 = __f0;
t_148 = k_strata_kernel_types_refs_in_8ba8161a(x_58);
t_149 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_145)) };
t_150 = t_149;
t_152 = 0u64;
t_153 = (t_148.len() as u64);
'l_L_154: loop {
__nm_tick("strata.kernel.rules.validate_record");
let mut t_151: Tstrata_types_RecordId;
let mut r_186: Tstrata_types_Result_bdeb424f;
if ((((t_152) >= (t_153)) as u8)) != 0 {
break 'l_L_154;
} else {
}
t_151 = t_148[__nm_ix(t_152)].clone();
{ let __nm_s = t_150;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
let mut v_155: Tstrata_kernel_rules_Validation;
let mut t_156: Tstrata_types_Result_0fb4ac60;
let mut r_184: Tstrata_types_Result_bdeb424f;
v_155 = __f0;
t_156 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a0.clone(), v_147.f_0.clone(), t_151.clone());
{ let __nm_s = t_156;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_157: Tstd_Option_f8e46209;
let mut r_182: Tstrata_types_Result_bdeb424f;
v_157 = __f0;
{ let __nm_s = v_157;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
let mut t_158: Tstrata_types_ErrorKind;
let mut t_159: Arc<String>;
let mut t_160: Arc<String>;
let mut t_161: Arc<String>;
let mut t_162: Arc<String>;
let mut t_163: Big;
let mut t_164: Arc<String>;
let mut t_165: Arc<String>;
let mut t_166: Arc<String>;
let mut t_167: Arc<String>;
let mut t_168: Arc<String>;
let mut t_169: Tstrata_kernel_rules_Validation;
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
let mut t_171: Arc<String>;
let mut t_172: Arc<String>;
let mut t_173: Arc<String>;
let mut t_174: Arc<String>;
let mut t_175: Big;
let mut t_176: Arc<String>;
let mut t_177: Arc<String>;
let mut t_178: Arc<String>;
let mut t_179: Arc<String>;
let mut t_180: Arc<String>;
let mut t_181: Tstrata_kernel_rules_Validation;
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
let mut v_183: Tstrata_types_DomainError;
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
let mut v_185: Tstrata_types_DomainError;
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
let mut v_188: Tstrata_types_DomainError;
v_188 = __f0;
r_189 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_188)) };
}
_ => {
__nm_trap();
}
}
}
r_190 = r_189;
return r_190;
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_o8(mut t_202: Tstrata_types_UniqueDef, mut a3: Tstrata_types_Record, mut v_206: Tstrata_kernel_rules_Validation, mut a0: Tstrata_kernel_rules_Lookup, mut x_1: Tstrata_types_ObjectTypeId, mut x_6: Tstrata_types_RecordId, mut x_2: Arc<String>, mut x_0: Tstrata_types_TenantState, mut a5: Tstrata_types_Principal, mut a6: Tstrata_types_Timestamp) -> Tstrata_types_Result_bdeb424f {
let mut t_207: Tstd_Option_d7450b5e;
let mut t_208: Tstd_Option_d7450b5e;
let mut t_210: u64;
let mut t_211: u64;
let mut r_273: Tstrata_types_Result_bdeb424f;
let mut r_275: Tstrata_types_Result_bdeb424f;
t_207 = k_strata_kernel_rules_validate_record_0aafab07_u_kbee29186();
t_208 = t_207;
t_210 = 0u64;
t_211 = (t_202.f_1.len() as u64);
'l_L_212: loop {
__nm_tick("strata.kernel.rules.validate_record");
let mut t_209: Tstrata_types_FieldId;
let mut r_220: Tstd_Option_d7450b5e;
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
let mut v_213: Tstd_Map_53439446;
let mut t_214: Tstrata_types_Value;
let mut t_215: u8;
let mut r_219: Tstd_Option_d7450b5e;
v_213 = __f0;
t_214 = k_strata_kernel_state_Record_get_4ef205d7_u(a3.clone(), t_209.clone());
t_215 = k_strata_kernel_types_Value_is_null_1f043704(t_214);
if (t_215) != 0 {
r_219 = k_strata_kernel_rules_validate_record_0aafab07_u_k5831656e();
} else {
let mut t_216: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_217: Tstrata_types_Value;
let mut t_218: Tstd_Map_53439446;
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
let mut v_221: Tstd_Map_53439446;
let mut t_222: Tstrata_types_Result_ead41353;
let mut r_272: Tstrata_types_Result_bdeb424f;
v_221 = __f0;
t_222 = k_strata_kernel_rules_Lookup_by_fields_172f92bc_u(a0, x_1, v_221);
{ let __nm_s = t_222;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_223: Arc<Vec<Tstrata_types_Record>>;
let mut t_224: Tstd_Option_f8e46209;
let mut t_225: Tstd_Option_f8e46209;
let mut t_227: u64;
let mut t_228: u64;
let mut x_235: Tstd_Option_f8e46209;
let mut r_270: Tstrata_kernel_rules_Validation;
v_223 = __f0;
t_224 = k_strata_kernel_rules_validate_record_0aafab07_u_k989505b3();
t_225 = t_224;
t_227 = 0u64;
t_228 = (v_223.len() as u64);
'l_L_229: loop {
__nm_tick("strata.kernel.rules.validate_record");
let mut t_226: Tstrata_types_Record;
let mut r_234: Tstd_Option_f8e46209;
if ((((t_227) >= (t_228)) as u8)) != 0 {
break 'l_L_229;
} else {
}
t_226 = v_223[__nm_ix(t_227)].clone();
{ let __nm_s = t_225.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
let mut t_230: u8;
let mut t_231: u8;
let mut r_232: Tstd_Option_f8e46209;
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
let mut t_236: Arc<String>;
let mut t_237: Arc<String>;
let mut t_238: Arc<String>;
let mut t_239: Arc<String>;
let mut t_240: Arc<String>;
let mut t_241: Arc<String>;
let mut t_242: Arc<String>;
t_236 = k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6();
t_237 = k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83();
t_238 = t_202.f_0.f_0;
t_239 = __nm_cat(t_237, &*{t_238});
t_240 = __nm_cat(x_2, &*{t_239});
t_241 = __nm_cat(t_236, &*{t_240});
t_242 = k_strata_kernel_rules_validate_record_0aafab07_u_k1be093a7();
r_270 = k_strata_kernel_rules_Validation_pass_d5a88897_u(v_206, t_241, t_242);
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_243: Tstrata_types_Record;
let mut t_244: u8;
let mut r_269: Tstrata_kernel_rules_Validation;
v_243 = __f0;
t_244 = k_strata_kernel_read_visible_a84b410e_u(x_0, a5, v_243.clone(), a6);
if (t_244) != 0 {
let mut t_245: Tstrata_types_ErrorKind;
let mut t_246: Arc<String>;
let mut t_247: Arc<String>;
let mut t_248: Arc<String>;
let mut t_249: Arc<String>;
let mut t_250: Arc<String>;
let mut t_251: Arc<String>;
let mut t_252: Arc<String>;
let mut t_253: u64;
let mut t_254: Big;
let mut t_255: Arc<String>;
let mut t_256: Arc<String>;
let mut t_257: Arc<String>;
let mut t_258: Arc<String>;
let mut t_259: Arc<String>;
t_245 = k_strata_kernel_rules_validate_record_0aafab07_u_k13ebfd93();
t_246 = k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6();
t_247 = k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83();
t_248 = t_202.f_0.f_0;
t_249 = __nm_cat(t_247, &*{t_248});
t_250 = __nm_cat(x_2, &*{t_249});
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
let mut t_260: Tstrata_types_ErrorKind;
let mut t_261: Arc<String>;
let mut t_262: Arc<String>;
let mut t_263: Arc<String>;
let mut t_264: Arc<String>;
let mut t_265: Arc<String>;
let mut t_266: Arc<String>;
let mut t_267: Arc<String>;
let mut t_268: Arc<String>;
t_260 = k_strata_kernel_rules_validate_record_0aafab07_u_k13ebfd93();
t_261 = k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6();
t_262 = k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83();
t_263 = t_202.f_0.f_0;
t_264 = __nm_cat(t_262, &*{t_263});
t_265 = __nm_cat(x_2, &*{t_264});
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
let mut v_271: Tstrata_types_DomainError;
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
return r_275;
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_o9(mut a3: Tstrata_types_Record, mut t_277: Tstrata_types_WorkflowDef, mut v_281: Tstrata_kernel_rules_Validation) -> Tstrata_types_Result_bdeb424f {
let mut t_282: Tstrata_types_Value;
let mut r_304: Tstrata_types_Result_bdeb424f;
let mut r_306: Tstrata_types_Result_bdeb424f;
t_282 = k_strata_kernel_state_Record_get_4ef205d7_u(a3, t_277.f_2.clone());
{ let __nm_s = t_282;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_285: Arc<String>;
let mut x_286: Tstd_Set_284063f7;
let mut t_287: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_288: u8;
let mut r_300: Tstrata_kernel_rules_Validation;
v_285 = __f0;
x_286 = k_strata_kernel_schema_WorkflowDef_states_4fe6fe87(t_277.clone());
t_287 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_288 = k_std_set_has_d3ea80de_u(t_287, x_286, v_285.clone());
if (t_288) != 0 {
let mut t_289: Arc<String>;
let mut t_290: Arc<String>;
let mut t_291: Arc<String>;
let mut t_292: Arc<String>;
let mut t_293: Arc<String>;
t_289 = k_strata_kernel_rules_validate_record_0aafab07_u_k9d82f5b0();
t_290 = t_277.f_0.f_0;
t_291 = __nm_cat(t_289, &*{t_290});
t_292 = k_strata_kernel_rules_validate_record_0aafab07_u_k6ea105a9();
t_293 = __nm_cat(v_285, &*{t_292});
r_300 = k_strata_kernel_rules_Validation_pass_d5a88897_u(v_281, t_291, t_293);
} else {
let mut t_294: Tstrata_types_ErrorKind;
let mut t_295: Arc<String>;
let mut t_296: Arc<String>;
let mut t_297: Arc<String>;
let mut t_298: Arc<String>;
let mut t_299: Arc<String>;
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
_ => {
r_304 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_281)) };
}
}
}
r_306 = r_304;
return r_306;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_1: Arc<Vec<Tstrata_types_RoleId>>;
let mut x_2: Tstd_Set_a4e5261e;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_17: Arc<Vec<Arc<String>>>;
let mut x_18: Arc<Vec<Arc<String>>>;
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: u8;
let mut r_32: Arc<Vec<Arc<String>>>;
let mut x_33: Arc<Vec<Arc<String>>>;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: u8;
let mut r_47: Arc<Vec<Arc<String>>>;
let mut x_48: Arc<Vec<Arc<String>>>;
let mut t_49: Arc<Vec<Tstrata_types_QueryDef>>;
let mut t_50: Arc<Vec<Arc<String>>>;
let mut t_52: u64;
let mut t_53: u64;
let mut x_162: Arc<Vec<Arc<String>>>;
let mut t_163: Arc<Vec<Tstrata_types_ObjectTypeDef>>;
let mut t_164: Arc<Vec<Arc<String>>>;
let mut t_166: u64;
let mut t_167: u64;
let mut x_337: Arc<Vec<Arc<String>>>;
let mut r_413: Arc<Vec<Arc<String>>>;
let mut x_414: Arc<Vec<Arc<String>>>;
let mut t_415: Arc<Vec<Tstrata_types_TeamDef>>;
let mut t_416: Arc<Vec<Arc<String>>>;
let mut t_418: u64;
let mut t_419: u64;
let mut x_448: Arc<Vec<Arc<String>>>;
let mut t_449: Arc<Vec<Tstrata_types_InvitationDef>>;
let mut t_450: Arc<Vec<Arc<String>>>;
let mut t_452: u64;
let mut t_453: u64;
let mut x_483: Arc<Vec<Arc<String>>>;
let mut x_484: Arc<Vec<Arc<String>>>;
let mut t_485: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_486: Arc<Vec<Arc<String>>>;
let mut t_488: u64;
let mut t_489: u64;
let mut x_586: Arc<Vec<Arc<String>>>;
let mut t_587: Arc<Vec<Tstrata_types_WorkflowDef>>;
let mut t_588: Arc<Vec<Arc<String>>>;
let mut t_590: u64;
let mut t_591: u64;
let mut x_875: Arc<Vec<Arc<String>>>;
let mut x_876: Arc<Vec<Arc<String>>>;
let mut t_877: Arc<Vec<Tstrata_types_QueryDef>>;
let mut t_878: Arc<Vec<Arc<String>>>;
let mut t_880: u64;
let mut t_881: u64;
let mut x_930: Arc<Vec<Arc<String>>>;
let mut t_931: Arc<Vec<Tstrata_types_ViewDef>>;
let mut t_932: Tstd_Set_284063f7;
let mut t_933: Tstd_Tuple2_ef805bd5;
let mut t_934: Tstd_Tuple2_ef805bd5;
let mut t_936: u64;
let mut t_937: u64;
let mut x_1165: Arc<Vec<Arc<String>>>;
let mut t_1166: Arc<Vec<Tstrata_types_ObjectTypeDef>>;
let mut t_1167: Arc<Vec<Arc<String>>>;
let mut t_1169: u64;
let mut t_1170: u64;
let mut x_1173: Arc<Vec<Arc<String>>>;
let mut x_1174: Arc<Vec<Arc<String>>>;
let mut x_1175: Arc<Vec<Arc<String>>>;
let mut x_1176: Arc<Vec<Arc<String>>>;
let mut x_1177: Arc<Vec<Arc<String>>>;
let mut x_1178: Arc<Vec<Arc<String>>>;
let mut x_1179: Arc<Vec<Arc<String>>>;
let mut x_1180: Arc<Vec<Arc<String>>>;
let mut x_1181: Arc<Vec<Arc<String>>>;
let mut x_1182: Arc<Vec<Arc<String>>>;
let mut x_1183: Arc<Vec<Arc<String>>>;
let mut x_1184: Arc<Vec<Arc<String>>>;
let mut x_1185: Arc<Vec<Arc<String>>>;
let mut x_1186: Arc<Vec<Arc<String>>>;
let mut x_1187: Arc<Vec<Arc<String>>>;
t_0 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_1 = k_std_map_keys_ba6a3fde(a0.f_2.clone());
x_2 = k_std_set_of_array_d69bd383_u(t_0, t_1);
t_3 = k_strata_kernel_limits_MAX_OBJECTS_47f36b38(0u8);
t_4 = k_std_map_size_009a48ad(a0.f_1.clone());
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
r_17 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o0(a0.clone());
} else {
r_17 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k93431959();
}
x_18 = r_17;
t_19 = k_strata_kernel_limits_MAX_POLICIES_c54c2726(0u8);
t_20 = k_std_map_size_fe54ebdb(a0.f_6.clone());
t_21 = __nm_blt(t_19, t_20);
if (t_21) != 0 {
r_32 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o25(a0.clone(), x_18);
} else {
r_32 = x_18;
}
x_33 = r_32;
t_34 = k_strata_kernel_limits_MAX_QUERIES_7fcfd84e(0u8);
t_35 = k_std_map_size_dbaeead2(a0.f_8.clone());
t_36 = __nm_blt(t_34, t_35);
if (t_36) != 0 {
r_47 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o26(a0.clone(), x_33);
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
let mut t_51: Tstrata_types_QueryDef;
let mut r_72: Arc<Vec<Arc<String>>>;
let mut x_73: Arc<Vec<Arc<String>>>;
let mut r_159: Arc<Vec<Arc<String>>>;
let mut x_160: Arc<Vec<Arc<String>>>;
let mut x_161: Arc<Vec<Arc<String>>>;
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
let mut v_55: u32;
v_55 = __f0.clone();
r_72 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o1(v_55, t_51.clone(), t_50);
}
_ => {
__nm_trap();
}
}
}
x_73 = r_72;
{ let __nm_s = t_51.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
r_159 = x_73;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
let mut v_74: Tstrata_types_TreeDef;
v_74 = __f0.clone();
r_159 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o2(a0.clone(), t_51, v_74, x_73);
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
let mut t_165: Tstrata_types_ObjectTypeDef;
let mut t_169: Big;
let mut t_170: Big;
let mut t_171: u8;
let mut r_186: Arc<Vec<Arc<String>>>;
let mut x_187: Arc<Vec<Arc<String>>>;
let mut t_188: Tstd_Set_284063f7;
let mut x_189: Tstrata_kernel_expr_TypeEnv;
let mut t_190: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_191: Arc<Vec<Arc<String>>>;
let mut t_193: u64;
let mut t_194: u64;
let mut x_281: Arc<Vec<Arc<String>>>;
let mut x_282: Arc<Vec<Arc<String>>>;
let mut t_283: Arc<Vec<Tstrata_types_ConstraintDef>>;
let mut t_284: Arc<Vec<Arc<String>>>;
let mut t_286: u64;
let mut t_287: u64;
let mut x_320: Arc<Vec<Arc<String>>>;
let mut r_322: u8;
let mut t_326: Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>;
let mut t_327: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_328: u8;
let mut t_329: u8;
let mut r_334: Arc<Vec<Arc<String>>>;
let mut x_335: Arc<Vec<Arc<String>>>;
let mut x_336: Arc<Vec<Arc<String>>>;
if ((((t_166) >= (t_167)) as u8)) != 0 {
break 'l_L_168;
} else {
}
t_165 = t_163[__nm_ix(t_166)].clone();
t_169 = k_strata_kernel_limits_MAX_FIELDS_PER_OBJE_ff14ced2(0u8);
t_170 = k_std_map_size_d50f4068(t_165.f_2.clone());
t_171 = __nm_blt(t_169, t_170);
if (t_171) != 0 {
r_186 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o3(t_165.clone(), t_164);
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
let mut t_192: Tstrata_types_FieldDef;
let mut t_196: Arc<String>;
let mut t_197: Arc<String>;
let mut t_198: Arc<String>;
let mut t_199: Arc<String>;
let mut x_200: Arc<String>;
let mut t_201: Tstd_Option_7c596d00;
let mut r_214: Arc<Vec<Arc<String>>>;
let mut x_215: Arc<Vec<Arc<String>>>;
let mut r_239: Arc<Vec<Arc<String>>>;
let mut x_240: Arc<Vec<Arc<String>>>;
let mut r_255: Arc<Vec<Arc<String>>>;
let mut x_256: Arc<Vec<Arc<String>>>;
let mut r_278: Arc<Vec<Arc<String>>>;
let mut x_279: Arc<Vec<Arc<String>>>;
let mut x_280: Arc<Vec<Arc<String>>>;
if ((((t_193) >= (t_194)) as u8)) != 0 {
break 'l_L_195;
} else {
}
t_192 = t_190[__nm_ix(t_193)].clone();
t_196 = t_165.f_0.f_0.clone();
t_197 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_198 = __nm_cat(t_196, &*{t_197});
t_199 = t_192.f_0.f_0.clone();
x_200 = __nm_cat(t_198, &*{t_199});
t_201 = k_strata_kernel_types_FieldType_ref_target_01044950(t_192.f_2.clone());
{ let __nm_s = t_201;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_214 = t_191;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_202: Tstd_Tuple3_80823475;
v_202 = __f0;
r_214 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o4(a0.clone(), v_202, x_200.clone(), t_191);
}
_ => {
__nm_trap();
}
}
}
x_215 = r_214;
{ let __nm_s = t_192.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_218: Tstrata_types_FieldType;
v_218 = __f0.clone();
r_239 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o5(v_218, x_200.clone(), x_215, t_192.clone());
}
_ => {
r_239 = x_215;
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
let mut v_241: Tstrata_types_Expr;
v_241 = __f0;
r_255 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o6(x_2.clone(), a0.clone(), v_241, x_240, x_200.clone());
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
let mut v_257: Tstrata_types_Expr;
v_257 = __f0;
r_278 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o7(x_189.clone(), v_257, x_256, x_200);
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
t_283 = k_std_map_values_8ee93d36(t_165.f_3.clone());
t_284 = x_282;
t_286 = 0u64;
t_287 = (t_283.len() as u64);
'l_L_288: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
let mut t_285: Tstrata_types_ConstraintDef;
let mut t_289: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv;
let mut t_290: Tstrata_types_Result_5281cd8e;
let mut r_317: Arc<Vec<Arc<String>>>;
let mut x_318: Arc<Vec<Arc<String>>>;
let mut x_319: Arc<Vec<Arc<String>>>;
if ((((t_286) >= (t_287)) as u8)) != 0 {
break 'l_L_288;
} else {
}
t_285 = t_283[__nm_ix(t_286)].clone();
t_289 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_189.clone());
t_290 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_285.f_1.clone(), t_289);
{ let __nm_s = t_290;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_291: Tstrata_types_Shape;
v_291 = __f0;
r_317 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o8(v_291, t_284, t_165.clone(), t_285);
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_307: Arc<String>;
v_307 = __f0;
r_317 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o27(t_165.clone(), t_285, v_307, t_284);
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
{ let __nm_s = t_165.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_322 = 1u8;
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
r_322 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_326 = { (Arc::new(move |_a0: Tstrata_types_FieldDef| -> u8 { k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_323(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>) };
t_327 = k_std_map_values_e3472a93(t_165.f_2.clone());
t_328 = k_std_array_any_8517e7e8_u(t_326, t_327);
t_329 = ((r_322) & (t_328));
if (t_329) != 0 {
r_334 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o28(t_165, x_320);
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
let mut v_338: Tstd_Map_31574068;
v_338 = __f0.clone();
r_413 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o9(v_338, x_337, x_2.clone(), a0.clone());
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
let mut t_417: Tstrata_types_TeamDef;
let mut t_421: Arc<String>;
let mut t_422: Arc<String>;
let mut x_423: Arc<String>;
let mut t_424: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_425: Arc<Vec<Arc<String>>>;
let mut t_427: u64;
let mut t_428: u64;
let mut x_446: Arc<Vec<Arc<String>>>;
let mut x_447: Arc<Vec<Arc<String>>>;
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
let mut t_426: Tstrata_types_RoleId;
let mut t_430: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_431: u8;
let mut t_432: u8;
let mut r_437: Arc<Vec<Arc<String>>>;
let mut x_438: Arc<Vec<Arc<String>>>;
let mut t_439: Tstrata_types_RoleId;
let mut t_440: u8;
let mut r_444: Arc<Vec<Arc<String>>>;
let mut x_445: Arc<Vec<Arc<String>>>;
if ((((t_427) >= (t_428)) as u8)) != 0 {
break 'l_L_429;
} else {
}
t_426 = t_424[__nm_ix(t_427)].clone();
t_430 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_431 = k_std_set_has_4580e789_u(t_430, x_2.clone(), t_426.clone());
t_432 = ((t_431) ^ (1u8));
if (t_432) != 0 {
r_437 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o29(x_423.clone(), t_426.clone(), t_425);
} else {
r_437 = t_425;
}
x_438 = r_437;
t_439 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_440 = k_strata_types_RoleId_eq_72a603d0_u(t_426, t_439);
if (t_440) != 0 {
r_444 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o30(x_423.clone(), x_438);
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
let mut t_451: Tstrata_types_InvitationDef;
let mut t_455: Arc<String>;
let mut t_456: Arc<String>;
let mut x_457: Arc<String>;
let mut t_458: Big;
let mut t_459: Big;
let mut t_460: u8;
let mut r_464: Arc<Vec<Arc<String>>>;
let mut x_465: Arc<Vec<Arc<String>>>;
let mut t_466: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_467: Arc<Vec<Arc<String>>>;
let mut t_469: u64;
let mut t_470: u64;
let mut x_481: Arc<Vec<Arc<String>>>;
let mut x_482: Arc<Vec<Arc<String>>>;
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
r_464 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o31(x_457.clone(), t_450);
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
let mut t_468: Tstrata_types_RoleId;
let mut t_472: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_473: u8;
let mut t_474: u8;
let mut r_479: Arc<Vec<Arc<String>>>;
let mut x_480: Arc<Vec<Arc<String>>>;
if ((((t_469) >= (t_470)) as u8)) != 0 {
break 'l_L_471;
} else {
}
t_468 = t_466[__nm_ix(t_469)].clone();
t_472 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_473 = k_std_set_has_4580e789_u(t_472, x_2.clone(), t_468.clone());
t_474 = ((t_473) ^ (1u8));
if (t_474) != 0 {
r_479 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o32(x_457.clone(), t_468, t_467);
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
let mut t_487: Tstrata_types_PolicyDef;
let mut t_491: Arc<String>;
let mut t_492: Arc<String>;
let mut x_493: Arc<String>;
let mut t_494: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_495: u8;
let mut t_496: u8;
let mut r_502: Arc<Vec<Arc<String>>>;
let mut x_503: Arc<Vec<Arc<String>>>;
let mut t_504: Tstrata_types_RoleId;
let mut t_505: u8;
let mut r_509: Arc<Vec<Arc<String>>>;
let mut x_510: Arc<Vec<Arc<String>>>;
let mut r_518: Tstd_Option_2433a560;
let mut x_519: Tstd_Option_2433a560;
let mut r_532: Arc<Vec<Arc<String>>>;
let mut x_533: Arc<Vec<Arc<String>>>;
let mut x_534: Arc<Vec<Arc<String>>>;
let mut r_537: u8;
let mut x_538: u8;
let mut t_539: Arc<Vec<Tstrata_types_Action>>;
let mut t_540: Arc<Vec<Arc<String>>>;
let mut t_542: u64;
let mut t_543: u64;
let mut x_557: Arc<Vec<Arc<String>>>;
let mut r_583: Arc<Vec<Arc<String>>>;
let mut x_584: Arc<Vec<Arc<String>>>;
let mut x_585: Arc<Vec<Arc<String>>>;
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
r_502 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o33(x_493.clone(), t_487.clone(), t_486);
} else {
r_502 = t_486;
}
x_503 = r_502;
t_504 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_505 = k_strata_types_RoleId_eq_72a603d0_u(t_487.f_1.clone(), t_504);
if (t_505) != 0 {
r_509 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o34(x_493.clone(), x_503);
} else {
r_509 = x_503;
}
x_510 = r_509;
{ let __nm_s = t_487.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_511: Tstrata_types_ObjectTypeId;
v_511 = __f0.clone();
r_518 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o35(a0.clone(), v_511);
}
__nm_Tstrata_types_Resource::C4(__f0) => {
let mut t_517: Tstd_Map_32c06dab;
t_517 = k_strata_kernel_ledger_policy_fields_b1f74f63(0u8);
r_518 = Tstd_Option_2433a560 { v: Arc::new(__nm_Tstd_Option_2433a560::C1(t_517)) };
}
_ => {
r_518 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0c13e0f1();
}
}
}
x_519 = r_518;
{ let __nm_s = t_487.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_520: Tstrata_types_ObjectTypeId;
v_520 = __f0.clone();
r_532 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o10(a0.clone(), v_520, x_493.clone(), x_510);
}
_ => {
r_532 = x_510;
}
}
}
x_533 = r_532;
x_534 = k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u(a0.clone(), t_487.clone(), x_493.clone(), x_533);
{ let __nm_s = t_487.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C2 => {
r_537 = 1u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_537 = 1u8;
}
_ => {
r_537 = 0u8;
}
}
}
x_538 = r_537;
t_539 = k_std_set_elements_39aac489(t_487.f_3.clone());
t_540 = x_534;
t_542 = 0u64;
t_543 = (t_539.len() as u64);
'l_L_544: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
let mut t_541: Tstrata_types_Action;
let mut r_545: u8;
let mut t_546: u8;
let mut t_547: u8;
let mut r_555: Arc<Vec<Arc<String>>>;
let mut x_556: Arc<Vec<Arc<String>>>;
if ((((t_542) >= (t_543)) as u8)) != 0 {
break 'l_L_544;
} else {
}
t_541 = t_539[__nm_ix(t_542)].clone();
{ let __nm_s = t_541.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Action::C4 => {
r_545 = 1u8;
}
_ => {
r_545 = 0u8;
}
}
}
t_546 = (((x_538) == (r_545)) as u8);
t_547 = ((t_546) ^ (1u8));
if (t_547) != 0 {
r_555 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o36(x_493.clone(), t_541, t_540);
} else {
r_555 = t_540;
}
x_556 = r_555;
t_540 = x_556;
t_542 = (t_542).wrapping_add(1u64);
}
x_557 = t_540;
{ let __nm_s = t_487.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_583 = x_557;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_558: Tstrata_types_Expr;
v_558 = __f0.clone();
r_583 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o11(x_519, x_2.clone(), a0.clone(), t_487, v_558, x_493, x_557);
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
let mut t_589: Tstrata_types_WorkflowDef;
let mut t_593: Arc<String>;
let mut t_594: Arc<String>;
let mut x_595: Arc<String>;
let mut t_596: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_597: Tstd_Option_c840c1c2;
let mut r_873: Arc<Vec<Arc<String>>>;
let mut x_874: Arc<Vec<Arc<String>>>;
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
r_873 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o37(x_595, t_589, t_588);
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_603: Tstrata_types_ObjectTypeDef;
v_603 = __f0;
r_873 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o12(v_603, t_589, x_595, t_588, x_2.clone(), a0.clone());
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
let mut t_879: Tstrata_types_QueryDef;
let mut t_883: Arc<String>;
let mut t_884: Arc<String>;
let mut x_885: Arc<String>;
let mut t_886: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_887: Tstd_Option_c840c1c2;
let mut r_928: Arc<Vec<Arc<String>>>;
let mut x_929: Arc<Vec<Arc<String>>>;
if ((((t_880) >= (t_881)) as u8)) != 0 {
break 'l_L_882;
} else {
}
t_879 = t_877[__nm_ix(t_880)].clone();
t_883 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd7c3c568();
t_884 = t_879.f_0.f_0.clone();
x_885 = __nm_cat(t_883, &*{t_884});
t_886 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_887 = k_std_map_get_72d7be2b_u(t_886, a0.f_1.clone(), t_879.f_1.clone());
{ let __nm_s = t_887;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_928 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o38(x_885, t_879, t_878);
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_893: Tstrata_types_ObjectTypeDef;
v_893 = __f0;
r_928 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o19(v_893, t_879, x_2.clone(), a0.clone(), t_878, x_885);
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
let mut t_935: Tstrata_types_ViewDef;
let mut t_939: Arc<String>;
let mut t_940: Arc<String>;
let mut x_941: Arc<String>;
let mut t_942: Arc<String>;
let mut t_943: u8;
let mut t_944: u8;
let mut r_948: Arc<Vec<Arc<String>>>;
let mut x_949: Arc<Vec<Arc<String>>>;
let mut t_950: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_951: u8;
let mut r_958: Arc<Vec<Arc<String>>>;
let mut x_959: Arc<Vec<Arc<String>>>;
let mut t_960: Arc<Vec<Tstd_Tuple2_12d38a66>>;
let mut t_961: Arc<Vec<Arc<String>>>;
let mut t_963: u64;
let mut t_964: u64;
let mut x_1162: Arc<Vec<Arc<String>>>;
let mut t_1163: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1164: Tstd_Set_284063f7;
if ((((t_936) >= (t_937)) as u8)) != 0 {
break 'l_L_938;
} else {
}
t_935 = t_931[__nm_ix(t_936)].clone();
t_939 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf09345c3();
t_940 = t_935.f_0.f_0.clone();
x_941 = __nm_cat(t_939, &*{t_940});
t_942 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k499930fe();
t_943 = k_std_str_starts_with_27c40306_u(t_935.f_1.clone(), t_942);
t_944 = ((t_943) ^ (1u8));
if (t_944) != 0 {
r_948 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o39(x_941.clone(), t_934.clone());
} else {
r_948 = t_934.f_0;
}
x_949 = r_948;
t_950 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_951 = k_std_set_has_d3ea80de_u(t_950, t_934.f_1.clone(), t_935.f_1.clone());
if (t_951) != 0 {
r_958 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o40(x_941.clone(), t_935.clone(), x_949);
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
let mut t_962: Tstd_Tuple2_12d38a66;
let mut t_966: Arc<String>;
let mut t_967: Arc<String>;
let mut x_968: Arc<String>;
let mut t_969: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_970: Tstrata_types_QueryId;
let mut t_971: Tstd_Option_deb6976a;
let mut r_1159: Arc<Vec<Arc<String>>>;
let mut x_1160: Arc<Vec<Arc<String>>>;
let mut x_1161: Arc<Vec<Arc<String>>>;
if ((((t_963) >= (t_964)) as u8)) != 0 {
break 'l_L_965;
} else {
}
t_962 = t_960[__nm_ix(t_963)].clone();
t_966 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_967 = __nm_cat(x_941.clone(), &*{t_966});
x_968 = __nm_cat(t_967, &*{t_962.f_0.clone()});
t_969 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_970 = t_962.f_1.f_0.clone();
t_971 = k_std_map_get_44a7418e_u(t_969, a0.f_8.clone(), t_970);
{ let __nm_s = t_971;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_1159 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o41(x_968, t_962, t_961);
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_977: Tstrata_types_QueryDef;
v_977 = __f0;
r_1159 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o20(v_977, t_962, t_961, x_968, a0.clone(), t_935.clone());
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
let mut t_1168: Tstrata_types_ObjectTypeDef;
let mut x_1172: Arc<Vec<Arc<String>>>;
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
let mut t_2: Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>;
let mut t_3: Arc<Vec<Tstrata_types_WorkflowDef>>;
t_2 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_WorkflowDef| -> u8 { k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>) };
t_3 = k_std_map_values_c92b1204(a0.f_7);
return k_std_array_filter_7fd3ab8b_u(t_2, t_3);
}

pub fn k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u_l_0(mut cp_1: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_WorkflowDef) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_1, cp_1);
}

pub fn k_strata_kernel_scoped_MAX_SCOPED_ROLES_7f55dc31(mut a0: u8) -> Big {
return Big::S(10000i64);
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_Expr) -> Tstd_Option_01f6520e {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_c840c1c2;
let mut r_39: Tstd_Option_01f6520e;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1.clone(), a1.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_2: Tstrata_types_ErrorKind;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Tstd_Tuple2_72ac6b2c;
t_2 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_kbe33143f();
t_3 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_kac85548a();
t_4 = __nm_cat(t_3, &*{a1.f_0});
t_5 = Tstd_Tuple2_72ac6b2c { f_0: t_2, f_1: t_4 };
r_39 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_5)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_6: Tstrata_types_ObjectTypeDef;
let mut t_7: Tstd_Set_284063f7;
let mut t_8: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_9: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_10: Tstd_Set_a4e5261e;
let mut x_11: Tstrata_kernel_expr_TypeEnv;
let mut t_12: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv;
let mut x_13: Tstrata_types_Result_5281cd8e;
let mut r_38: Tstd_Option_01f6520e;
v_6 = __f0;
t_7 = k_std_set_empty_f00da84b();
t_8 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_9 = k_std_map_keys_ba6a3fde(a0.f_2);
t_10 = k_std_set_of_array_d69bd383_u(t_8, t_9);
x_11 = Tstrata_kernel_expr_TypeEnv { f_0: v_6.f_2, f_1: t_7, f_2: t_10, f_3: a0.f_1 };
t_12 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_11);
x_13 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(a2, t_12);
{ let __nm_s = x_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_14: Tstrata_types_Shape;
let mut t_15: Tstrata_types_Shape;
let mut t_16: u8;
let mut r_22: Tstd_Option_01f6520e;
v_14 = __f0;
t_15 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k1b1a6052();
t_16 = k_strata_types_Shape_eq_003b5d33_u(v_14.clone(), t_15);
if (t_16) != 0 {
r_22 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k57b9905f();
} else {
let mut t_17: Tstrata_types_ErrorKind;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Tstd_Tuple2_72ac6b2c;
t_17 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k5d112e11();
t_18 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k9a11b436();
t_19 = k_strata_kernel_debug_types_Shape_d236c0b5(v_14);
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = Tstd_Tuple2_72ac6b2c { f_0: t_17, f_1: t_20 };
r_22 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_21)) };
}
r_38 = r_22;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: u8;
let mut r_37: Tstd_Option_01f6520e;
v_23 = __f0;
t_24 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_kd108e050();
t_25 = k_std_str_contains_d3ca5232_u(v_23.clone(), t_24);
if (t_25) != 0 {
let mut t_26: Tstrata_types_ErrorKind;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Tstd_Tuple2_72ac6b2c;
t_26 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k6b2af690();
t_27 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k0deb764b();
t_28 = __nm_cat(t_27, &*{a1.f_0});
t_29 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k21bafde5();
t_30 = __nm_cat(t_28, &*{t_29});
t_31 = __nm_cat(t_30, &*{v_23});
t_32 = Tstd_Tuple2_72ac6b2c { f_0: t_26, f_1: t_31 };
r_37 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_32)) };
} else {
let mut t_33: Tstrata_types_ErrorKind;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Tstd_Tuple2_72ac6b2c;
t_33 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k5d112e11();
t_34 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_kb362d489();
t_35 = __nm_cat(t_34, &*{v_23});
t_36 = Tstd_Tuple2_72ac6b2c { f_0: t_33, f_1: t_35 };
r_37 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_36)) };
}
r_38 = r_37;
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
return r_39;
}

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k0deb764b__nm_init() -> Arc<String> {
return Arc::new(String::from("the scope names a field "));
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k0deb764b() -> Arc<String> { __nm_konst(14017739942719757051u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k0deb764b", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k0deb764b__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k1b1a6052__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k1b1a6052() -> Tstrata_types_Shape { __nm_konst(151859409924415991u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k1b1a6052", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k1b1a6052__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k21bafde5__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not declare: "));
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k21bafde5() -> Arc<String> { __nm_konst(703191802335265591u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k21bafde5", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k21bafde5__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k57b9905f__nm_init() -> Tstd_Option_01f6520e {
return Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C0) };
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k57b9905f() -> Tstd_Option_01f6520e { __nm_konst(17061554798312351077u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k57b9905f", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k57b9905f__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k5d112e11__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k5d112e11() -> Tstrata_types_ErrorKind { __nm_konst(1943309046847634114u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k5d112e11", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k5d112e11__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k6b2af690__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C28) };
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k6b2af690() -> Tstrata_types_ErrorKind { __nm_konst(10235753917351057173u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k6b2af690", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k6b2af690__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k9a11b436__nm_init() -> Arc<String> {
return Arc::new(String::from("a scope predicate is a truth value, not "));
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k9a11b436() -> Arc<String> { __nm_konst(15710768087015223540u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k9a11b436", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k9a11b436__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kac85548a__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kac85548a() -> Arc<String> { __nm_konst(14216401337143419812u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_kac85548a", k_strata_kernel_scoped_predicate_problem_cb79191d_u_kac85548a__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kb362d489__nm_init() -> Arc<String> {
return Arc::new(String::from("the scope: "));
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kb362d489() -> Arc<String> { __nm_konst(16368470621179999418u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_kb362d489", k_strata_kernel_scoped_predicate_problem_cb79191d_u_kb362d489__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kbe33143f__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kbe33143f() -> Tstrata_types_ErrorKind { __nm_konst(5737526684795204750u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_kbe33143f", k_strata_kernel_scoped_predicate_problem_cb79191d_u_kbe33143f__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kd108e050__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown field"));
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kd108e050() -> Arc<String> { __nm_konst(6956702800675046430u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_kd108e050", k_strata_kernel_scoped_predicate_problem_cb79191d_u_kd108e050__nm_init) }

pub fn k_strata_kernel_scoped_problems_a1b41f88_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_103: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0.f_21.clone();
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_103 = a1;
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
let mut v_0: Arc<Vec<Tstrata_types_ScopedRole>>;
v_0 = __f0.clone();
r_103 = k_strata_kernel_scoped_problems_a1b41f88_u_o0(v_0, a1, a0);
}
_ => {
__nm_trap();
}
}
}
return r_103;
}

fn k_strata_kernel_scoped_problems_a1b41f88_u_k0d1aff5f__nm_init() -> Arc<String> {
return Arc::new(String::from("scoped role "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k0d1aff5f() -> Arc<String> { __nm_konst(17436052673194944179u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k0d1aff5f", k_strata_kernel_scoped_problems_a1b41f88_u_k0d1aff5f__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k0d7ed6de__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k0d7ed6de() -> Arc<String> { __nm_konst(3959273291056804988u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k0d7ed6de", k_strata_kernel_scoped_problems_a1b41f88_u_k0d7ed6de__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k11ae878d__nm_init() -> Arc<String> {
return Arc::new(String::from(" of "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k11ae878d() -> Arc<String> { __nm_konst(5258019429374340046u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k11ae878d", k_strata_kernel_scoped_problems_a1b41f88_u_k11ae878d__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k439d24ba__nm_init() -> Arc<String> {
return Arc::new(String::from(": the role is not narrowed by a scope"));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k439d24ba() -> Arc<String> { __nm_konst(10187533014256102161u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k439d24ba", k_strata_kernel_scoped_problems_a1b41f88_u_k439d24ba__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k537c5a29__nm_init() -> Arc<String> {
return Arc::new(String::from(" times"));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k537c5a29() -> Arc<String> { __nm_konst(15676234518647758090u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k537c5a29", k_strata_kernel_scoped_problems_a1b41f88_u_k537c5a29__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k5647b34c__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown role"));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k5647b34c() -> Arc<String> { __nm_konst(3026168494524707773u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k5647b34c", k_strata_kernel_scoped_problems_a1b41f88_u_k5647b34c__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k6f541b18__nm_init() -> Arc<String> {
return Arc::new(String::from(" is assigned "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k6f541b18() -> Arc<String> { __nm_konst(16836875733721644542u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k6f541b18", k_strata_kernel_scoped_problems_a1b41f88_u_k6f541b18__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k763b13a9__nm_init() -> Arc<String> {
return Arc::new(String::from(" scoped role assignments is more than the maximum of "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k763b13a9() -> Arc<String> { __nm_konst(5063238339480672978u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k763b13a9", k_strata_kernel_scoped_problems_a1b41f88_u_k763b13a9__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_kad5d85f0__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_kad5d85f0() -> Arc<String> { __nm_konst(14431589993830641340u64, "k_strata_kernel_scoped_problems_a1b41f88_u_kad5d85f0", k_strata_kernel_scoped_problems_a1b41f88_u_kad5d85f0__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_kd0c08288__nm_init() -> Arc<String> {
return Arc::new(String::from(" on "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_kd0c08288() -> Arc<String> { __nm_konst(15177502420725724422u64, "k_strata_kernel_scoped_problems_a1b41f88_u_kd0c08288", k_strata_kernel_scoped_problems_a1b41f88_u_kd0c08288__nm_init) }

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_o0(mut v_0: Arc<Vec<Tstrata_types_ScopedRole>>, mut a1: Arc<Vec<Arc<String>>>, mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>> {
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_12: Arc<Vec<Arc<String>>>;
let mut x_13: Arc<Vec<Arc<String>>>;
let mut t_14: Tstd_Map_3ac76d80;
let mut t_15: Tstd_Tuple2_ab385f68;
let mut t_16: Tstd_Tuple2_ab385f68;
let mut t_18: u64;
let mut t_19: u64;
let mut x_74: Tstd_Tuple2_ab385f68;
let mut x_75: Tstd_Map_3ac76d80;
let mut x_76: Arc<Vec<Arc<String>>>;
let mut t_77: Arc<Vec<Tstd_Tuple2_beea50e4>>;
let mut t_78: Arc<Vec<Arc<String>>>;
let mut t_80: u64;
let mut t_81: u64;
let mut r_103: Arc<Vec<Arc<String>>>;
x_1 = __nm_bofu((((v_0.len() as u64)) as u128));
t_2 = k_strata_kernel_scoped_MAX_SCOPED_ROLES_7f55dc31(0u8);
t_3 = __nm_blt(t_2, x_1.clone());
if (t_3) != 0 {
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Big;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
t_4 = k_strata_kernel_scoped_problems_a1b41f88_u_kad5d85f0();
t_5 = __nm_bdec(x_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_scoped_problems_a1b41f88_u_k763b13a9();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_scoped_MAX_SCOPED_ROLES_7f55dc31(0u8);
t_10 = __nm_bdec(t_9);
t_11 = __nm_cat(t_8, &*{t_10});
r_12 = { let mut __t = a1; let __v = t_11; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
} else {
r_12 = a1;
}
x_13 = r_12;
t_14 = k_std_map_empty_6e9bd860();
t_15 = Tstd_Tuple2_ab385f68 { f_0: x_13, f_1: t_14 };
t_16 = t_15;
t_18 = 0u64;
t_19 = (v_0.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.scoped.problems");
let mut t_17: Tstrata_types_ScopedRole;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut x_31: Arc<String>;
let mut t_32: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_33: u8;
let mut t_34: u8;
let mut r_37: Arc<Vec<Arc<String>>>;
let mut x_38: Arc<Vec<Arc<String>>>;
let mut t_39: Tstrata_types_RoleId;
let mut t_40: u8;
let mut t_41: Tstrata_types_RoleId;
let mut t_42: u8;
let mut t_43: u8;
let mut r_46: Arc<Vec<Arc<String>>>;
let mut x_47: Arc<Vec<Arc<String>>>;
let mut t_48: Tstd_Option_01f6520e;
let mut r_53: Arc<Vec<Arc<String>>>;
let mut x_54: Arc<Vec<Arc<String>>>;
let mut t_55: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_56: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>>;
let mut t_57: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_58: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>;
let mut t_59: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_60: Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>;
let mut t_61: Tstd_Tuple3_5490c036;
let mut t_62: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_63: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>>;
let mut t_64: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_65: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>;
let mut t_66: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_67: Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>;
let mut t_68: Tstd_Tuple3_5490c036;
let mut t_69: Big;
let mut t_70: Big;
let mut t_71: Big;
let mut t_72: Big;
let mut t_73: Tstd_Map_3ac76d80;
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = v_0[__nm_ix(t_18)].clone();
t_21 = k_strata_kernel_scoped_problems_a1b41f88_u_k0d1aff5f();
t_22 = t_17.f_1.f_0.clone();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_scoped_problems_a1b41f88_u_k11ae878d();
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = t_17.f_0.f_0.clone();
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = k_strata_kernel_scoped_problems_a1b41f88_u_kd0c08288();
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = t_17.f_2.f_0.clone();
x_31 = __nm_cat(t_29, &*{t_30});
t_32 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_33 = k_std_map_has_17017063_u(t_32, a0.f_2.clone(), t_17.f_1.clone());
t_34 = ((t_33) ^ (1u8));
if (t_34) != 0 {
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
t_35 = k_strata_kernel_scoped_problems_a1b41f88_u_k5647b34c();
t_36 = __nm_cat(x_31.clone(), &*{t_35});
r_37 = { let mut __t = t_16.f_0; let __v = t_36; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
} else {
r_37 = t_16.f_0;
}
x_38 = r_37;
t_39 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_40 = k_strata_types_RoleId_eq_72a603d0_u(t_17.f_1.clone(), t_39);
t_41 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_42 = k_strata_types_RoleId_eq_72a603d0_u(t_17.f_1.clone(), t_41);
t_43 = ((t_40) | (t_42));
if (t_43) != 0 {
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
t_44 = k_strata_kernel_scoped_problems_a1b41f88_u_k439d24ba();
t_45 = __nm_cat(x_31.clone(), &*{t_44});
r_46 = { let mut __t = x_38; let __v = t_45; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
} else {
r_46 = x_38;
}
x_47 = r_46;
t_48 = k_strata_kernel_scoped_predicate_problem_cb79191d_u(a0.clone(), t_17.f_2.clone(), t_17.f_3);
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_01f6520e::C0 => {
r_53 = x_47;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
let mut v_49: Tstd_Tuple2_72ac6b2c;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
v_49 = __f0;
t_50 = k_strata_kernel_scoped_problems_a1b41f88_u_k0d7ed6de();
t_51 = __nm_cat(x_31, &*{t_50});
t_52 = __nm_cat(t_51, &*{v_49.f_1});
r_53 = { let mut __t = x_47; let __v = t_52; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_54 = r_53;
t_55 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_56 = k_std_Tuple3_cmp_10996f90(t_55);
t_57 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_58 = (&*(t_56))(t_57);
t_59 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_60 = (&*(t_58))(t_59);
t_61 = Tstd_Tuple3_5490c036 { f_0: t_17.f_0.clone(), f_1: t_17.f_1.clone(), f_2: t_17.f_2.clone() };
t_62 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_63 = k_std_Tuple3_cmp_10996f90(t_62);
t_64 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_65 = (&*(t_63))(t_64);
t_66 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_67 = (&*(t_65))(t_66);
t_68 = Tstd_Tuple3_5490c036 { f_0: t_17.f_0, f_1: t_17.f_1, f_2: t_17.f_2 };
t_69 = Big::S(0i64);
t_70 = k_std_map_get_or_5107f015_u(t_67, t_16.f_1.clone(), t_68, t_69);
t_71 = Big::S(1i64);
t_72 = __nm_badd(t_70, t_71);
t_73 = k_std_map_insert_4e160822_u(t_60, t_16.f_1, t_61, t_72);
t_16 = Tstd_Tuple2_ab385f68 { f_0: x_54, f_1: t_73 };
t_18 = (t_18).wrapping_add(1u64);
}
x_74 = t_16;
x_75 = x_74.f_1;
x_76 = x_74.f_0;
t_77 = k_std_map_entries_7e78d808(x_75);
t_78 = x_76;
t_80 = 0u64;
t_81 = (t_77.len() as u64);
'l_L_82: loop {
__nm_tick("strata.kernel.scoped.problems");
let mut t_79: Tstd_Tuple2_beea50e4;
let mut t_83: Big;
let mut t_84: u8;
let mut r_102: Arc<Vec<Arc<String>>>;
if ((((t_80) >= (t_81)) as u8)) != 0 {
break 'l_L_82;
} else {
}
t_79 = t_77[__nm_ix(t_80)].clone();
t_83 = Big::S(1i64);
t_84 = __nm_blt(t_83, t_79.f_1.clone());
if (t_84) != 0 {
r_102 = k_strata_kernel_scoped_problems_a1b41f88_u_o1(t_79, t_78);
} else {
r_102 = t_78;
}
t_78 = r_102;
t_80 = (t_80).wrapping_add(1u64);
}
r_103 = t_78;
return r_103;
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_o1(mut t_79: Tstd_Tuple2_beea50e4, mut t_78: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_85: Arc<String>;
let mut t_86: Tstrata_types_RoleId;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_types_PrincipalId;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Tstrata_types_ObjectTypeId;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut r_102: Arc<Vec<Arc<String>>>;
t_85 = k_strata_kernel_scoped_problems_a1b41f88_u_k0d1aff5f();
t_86 = t_79.f_0.f_1.clone();
t_87 = __nm_cat(t_85, &*{t_86.f_0});
t_88 = k_strata_kernel_scoped_problems_a1b41f88_u_k11ae878d();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = t_79.f_0.f_0.clone();
t_91 = __nm_cat(t_89, &*{t_90.f_0});
t_92 = k_strata_kernel_scoped_problems_a1b41f88_u_kd0c08288();
t_93 = __nm_cat(t_91, &*{t_92});
t_94 = t_79.f_0.f_2;
t_95 = __nm_cat(t_93, &*{t_94.f_0});
t_96 = k_strata_kernel_scoped_problems_a1b41f88_u_k6f541b18();
t_97 = __nm_cat(t_95, &*{t_96});
t_98 = __nm_bdec(t_79.f_1);
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = k_strata_kernel_scoped_problems_a1b41f88_u_k537c5a29();
t_101 = __nm_cat(t_99, &*{t_100});
r_102 = { let mut __t = t_78; let __v = t_101; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
return r_102;
}

pub fn k_strata_kernel_search_MAX_SEARCHABLE_FIEL_83e32d6a(mut a0: u8) -> Big {
return Big::S(20i64);
}

pub fn k_strata_kernel_search_problems_833baaed_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeDef>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_map_values_0e7cc881(a0.f_1);
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.search.problems");
let mut t_2: Tstrata_types_ObjectTypeDef;
let mut x_6: Arc<String>;
let mut r_81: Arc<Vec<Arc<String>>>;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
x_6 = t_2.f_0.f_0;
{ let __nm_s = t_2.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_81 = t_1;
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_FieldId>>;
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_13: Arc<Vec<Arc<String>>>;
let mut x_14: Arc<Vec<Arc<String>>>;
let mut t_15: Big;
let mut t_16: u8;
let mut r_28: Arc<Vec<Arc<String>>>;
let mut x_29: Arc<Vec<Arc<String>>>;
let mut t_30: Tstd_Set_9f8c6afd;
let mut t_31: Tstd_Tuple2_bf336508;
let mut t_32: Tstd_Tuple2_bf336508;
let mut t_34: u64;
let mut t_35: u64;
let mut x_80: Tstd_Tuple2_bf336508;
v_7 = __f0;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_beq(x_8.clone(), t_9);
if (t_10) != 0 {
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
t_11 = k_strata_kernel_search_problems_833baaed_u_k1cd12403();
t_12 = __nm_cat(x_6.clone(), &*{t_11});
r_13 = { let mut __t = t_1; let __v = t_12; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_13 = t_1;
}
x_14 = r_13;
t_15 = k_strata_kernel_search_MAX_SEARCHABLE_FIEL_83e32d6a(0u8);
t_16 = __nm_blt(t_15, x_8.clone());
if (t_16) != 0 {
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Big;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
t_17 = k_strata_kernel_search_problems_833baaed_u_ke20c9bfb();
t_18 = k_strata_kernel_search_problems_833baaed_u_kf2f63640();
t_19 = __nm_bdec(x_8);
t_20 = k_strata_kernel_search_problems_833baaed_u_k7c0d579d();
t_21 = k_strata_kernel_search_MAX_SEARCHABLE_FIEL_83e32d6a(0u8);
t_22 = __nm_bdec(t_21);
t_23 = __nm_cat(t_20, &*{t_22});
t_24 = __nm_cat(t_19, &*{t_23});
t_25 = __nm_cat(t_18, &*{t_24});
t_26 = __nm_cat(x_6.clone(), &*{t_25});
t_27 = __nm_cat(t_17, &*{t_26});
r_28 = { let mut __t = x_14; let __v = t_27; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_28 = x_14;
}
x_29 = r_28;
t_30 = k_std_set_empty_2e508217();
t_31 = Tstd_Tuple2_bf336508 { f_0: t_30, f_1: x_29 };
t_32 = t_31;
t_34 = 0u64;
t_35 = (v_7.len() as u64);
'l_L_36: loop {
__nm_tick("strata.kernel.search.problems");
let mut t_33: Tstrata_types_FieldId;
let mut x_37: Arc<String>;
let mut t_38: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut x_39: u8;
let mut r_45: Arc<Vec<Arc<String>>>;
let mut x_46: Arc<Vec<Arc<String>>>;
let mut t_47: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut x_48: Tstd_Option_0e9265c3;
let mut r_76: Arc<Vec<Arc<String>>>;
let mut x_77: Arc<Vec<Arc<String>>>;
let mut t_78: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_79: Tstd_Set_9f8c6afd;
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = v_7[__nm_ix(t_34)].clone();
x_37 = t_33.f_0.clone();
t_38 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_39 = k_std_set_has_f402d93c_u(t_38, t_32.f_0.clone(), t_33.clone());
if (x_39) != 0 {
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
t_40 = k_strata_kernel_search_problems_833baaed_u_k21b44689();
t_41 = k_strata_kernel_search_problems_833baaed_u_k91492176();
t_42 = __nm_cat(x_37.clone(), &*{t_41});
t_43 = __nm_cat(t_40, &*{t_42});
t_44 = __nm_cat(x_6.clone(), &*{t_43});
r_45 = { let mut __t = t_32.f_1; let __v = t_44; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_45 = t_32.f_1;
}
x_46 = r_45;
t_47 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_48 = k_std_map_get_57f6cd71_u(t_47, t_2.f_2.clone(), t_33.clone());
{ let __nm_s = x_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
t_49 = k_strata_kernel_search_problems_833baaed_u_k21b44689();
t_50 = k_strata_kernel_search_problems_833baaed_u_k2160e7cd();
t_51 = __nm_cat(x_37, &*{t_50});
t_52 = __nm_cat(t_49, &*{t_51});
t_53 = __nm_cat(x_6.clone(), &*{t_52});
r_76 = { let mut __t = x_46; let __v = t_53; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_54: Tstrata_types_FieldDef;
let mut x_55: u8;
let mut x_56: Arc<String>;
let mut r_65: Arc<Vec<Arc<String>>>;
let mut x_66: Arc<Vec<Arc<String>>>;
let mut r_75: Arc<Vec<Arc<String>>>;
v_54 = __f0;
x_55 = k_strata_kernel_search_text_like_31815e69(v_54.f_2.clone());
x_56 = k_strata_kernel_types_FieldType_name_f8696b0f(v_54.f_2);
if (x_55) != 0 {
r_65 = x_46;
} else {
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
t_57 = k_strata_kernel_search_problems_833baaed_u_k21b44689();
t_58 = k_strata_kernel_search_problems_833baaed_u_k8cb0b9bc();
t_59 = k_strata_kernel_search_problems_833baaed_u_kd6a99c85();
t_60 = __nm_cat(x_56, &*{t_59});
t_61 = __nm_cat(t_58, &*{t_60});
t_62 = __nm_cat(x_37.clone(), &*{t_61});
t_63 = __nm_cat(t_57, &*{t_62});
t_64 = __nm_cat(x_6.clone(), &*{t_63});
r_65 = { let mut __t = x_46; let __v = t_64; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
}
x_66 = r_65;
{ let __nm_s = v_54.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_75 = x_66;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
let mut v_67: Tstrata_types_PersonalDeclaration;
let mut t_68: u8;
let mut r_74: Arc<Vec<Arc<String>>>;
v_67 = __f0;
t_68 = ((v_67.f_2) ^ (1u8));
if (t_68) != 0 {
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
t_69 = k_strata_kernel_search_problems_833baaed_u_k21b44689();
t_70 = k_strata_kernel_search_problems_833baaed_u_kc6809c39();
t_71 = __nm_cat(x_37, &*{t_70});
t_72 = __nm_cat(t_69, &*{t_71});
t_73 = __nm_cat(x_6.clone(), &*{t_72});
r_74 = { let mut __t = x_66; let __v = t_73; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_74 = x_66;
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
_ => {
__nm_trap();
}
}
}
x_77 = r_76;
t_78 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_79 = k_std_set_insert_7629e770_u(t_78, t_32.f_0, t_33);
t_32 = Tstd_Tuple2_bf336508 { f_0: t_79, f_1: x_77 };
t_34 = (t_34).wrapping_add(1u64);
}
x_80 = t_32;
r_81 = x_80.f_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_81;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_search_problems_833baaed_u_k1cd12403__nm_init() -> Arc<String> {
return Arc::new(String::from(": a searchable declaration names a field"));
}

pub fn k_strata_kernel_search_problems_833baaed_u_k1cd12403() -> Arc<String> { __nm_konst(3526825316409657648u64, "k_strata_kernel_search_problems_833baaed_u_k1cd12403", k_strata_kernel_search_problems_833baaed_u_k1cd12403__nm_init) }

fn k_strata_kernel_search_problems_833baaed_u_k2160e7cd__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a field"));
}

pub fn k_strata_kernel_search_problems_833baaed_u_k2160e7cd() -> Arc<String> { __nm_konst(10291831210692715226u64, "k_strata_kernel_search_problems_833baaed_u_k2160e7cd", k_strata_kernel_search_problems_833baaed_u_k2160e7cd__nm_init) }

fn k_strata_kernel_search_problems_833baaed_u_k21b44689__nm_init() -> Arc<String> {
return Arc::new(String::from(": searchable field "));
}

pub fn k_strata_kernel_search_problems_833baaed_u_k21b44689() -> Arc<String> { __nm_konst(10873821327382069929u64, "k_strata_kernel_search_problems_833baaed_u_k21b44689", k_strata_kernel_search_problems_833baaed_u_k21b44689__nm_init) }

fn k_strata_kernel_search_problems_833baaed_u_k7c0d579d__nm_init() -> Arc<String> {
return Arc::new(String::from(" searchable fields, more than the maximum of "));
}

pub fn k_strata_kernel_search_problems_833baaed_u_k7c0d579d() -> Arc<String> { __nm_konst(9520229137857758148u64, "k_strata_kernel_search_problems_833baaed_u_k7c0d579d", k_strata_kernel_search_problems_833baaed_u_k7c0d579d__nm_init) }

fn k_strata_kernel_search_problems_833baaed_u_k8cb0b9bc__nm_init() -> Arc<String> {
return Arc::new(String::from(" of type "));
}

pub fn k_strata_kernel_search_problems_833baaed_u_k8cb0b9bc() -> Arc<String> { __nm_konst(11050255789090191518u64, "k_strata_kernel_search_problems_833baaed_u_k8cb0b9bc", k_strata_kernel_search_problems_833baaed_u_k8cb0b9bc__nm_init) }

fn k_strata_kernel_search_problems_833baaed_u_k91492176__nm_init() -> Arc<String> {
return Arc::new(String::from(" is named twice"));
}

pub fn k_strata_kernel_search_problems_833baaed_u_k91492176() -> Arc<String> { __nm_konst(7696740894444832648u64, "k_strata_kernel_search_problems_833baaed_u_k91492176", k_strata_kernel_search_problems_833baaed_u_k91492176__nm_init) }

fn k_strata_kernel_search_problems_833baaed_u_kc6809c39__nm_init() -> Arc<String> {
return Arc::new(String::from(" is personal and its declaration is not searchable (D-6585)"));
}

pub fn k_strata_kernel_search_problems_833baaed_u_kc6809c39() -> Arc<String> { __nm_konst(5781531830781759808u64, "k_strata_kernel_search_problems_833baaed_u_kc6809c39", k_strata_kernel_search_problems_833baaed_u_kc6809c39__nm_init) }

fn k_strata_kernel_search_problems_833baaed_u_kd6a99c85__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not text"));
}

pub fn k_strata_kernel_search_problems_833baaed_u_kd6a99c85() -> Arc<String> { __nm_konst(3559054512329549429u64, "k_strata_kernel_search_problems_833baaed_u_kd6a99c85", k_strata_kernel_search_problems_833baaed_u_kd6a99c85__nm_init) }

fn k_strata_kernel_search_problems_833baaed_u_ke20c9bfb__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_search_problems_833baaed_u_ke20c9bfb() -> Arc<String> { __nm_konst(3334885804631972573u64, "k_strata_kernel_search_problems_833baaed_u_ke20c9bfb", k_strata_kernel_search_problems_833baaed_u_ke20c9bfb__nm_init) }

fn k_strata_kernel_search_problems_833baaed_u_kf2f63640__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_search_problems_833baaed_u_kf2f63640() -> Arc<String> { __nm_konst(13232854829108948151u64, "k_strata_kernel_search_problems_833baaed_u_kf2f63640", k_strata_kernel_search_problems_833baaed_u_kf2f63640__nm_init) }

pub fn k_strata_kernel_search_text_like_31815e69(mut a0: Tstrata_types_FieldType) -> u8 {
let mut r_13: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_2: Tstrata_types_FieldType;
let mut r_9: u8;
v_2 = __f0;
{ let __nm_s = v_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_9 = 1u8;
}
_ => {
r_9 = 0u8;
}
}
}
r_13 = r_9;
}
_ => {
r_13 = 0u8;
}
}
}
return r_13;
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u(mut a0: Arc<String>, mut a1: Tstrata_types_SettingDef, mut a2: Tstrata_types_SettingAllowed, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_180: Arc<Vec<Arc<String>>>;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingAllowed::C0(__f0) => {
let mut v_0: Arc<Vec<Tstrata_types_Value>>;
v_0 = __f0;
r_180 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_o0(a1, v_0, a0, a3);
}
__nm_Tstrata_types_SettingAllowed::C1(__f0, __f1) => {
let mut v_49: i64;
let mut v_50: i64;
v_49 = __f0;
v_50 = __f1;
r_180 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_o1(a1, v_49, v_50, a0, a3);
}
__nm_Tstrata_types_SettingAllowed::C2(__f0) => {
r_180 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_o4(a1, a0, a3);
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

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_o0(mut a1: Tstrata_types_SettingDef, mut v_0: Arc<Vec<Tstrata_types_Value>>, mut a0: Arc<String>, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_3: Arc<dyn Fn(Tstrata_types_Value) -> u8>;
let mut t_4: u8;
let mut t_5: u8;
let mut r_48: Arc<Vec<Arc<String>>>;
let mut r_180: Arc<Vec<Arc<String>>>;
t_3 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_settings_allowed_definitio_e1578d48_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
t_4 = k_std_array_any_8ead2542_u(t_3, v_0.clone());
t_5 = ((t_4) ^ (1u8));
if (t_5) != 0 {
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: u8;
let mut r_11: Arc<Vec<Arc<String>>>;
let mut t_12: Arc<Vec<Arc<String>>>;
let mut t_14: u64;
let mut t_15: u64;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
t_6 = __nm_bofu((((v_0.len() as u64)) as u128));
t_7 = Big::S(0i64);
t_8 = __nm_beq(t_6, t_7);
if (t_8) != 0 {
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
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
let mut t_13: Tstrata_types_Value;
let mut t_17: Arc<String>;
let mut t_18: Tstd_Option_01f6520e;
let mut r_25: Arc<Vec<Arc<String>>>;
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
let mut v_19: Tstd_Tuple2_72ac6b2c;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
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
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: u8;
let mut r_33: Arc<Vec<Arc<String>>>;
let mut t_34: Arc<Vec<Arc<String>>>;
let mut t_36: u64;
let mut t_37: u64;
t_28 = __nm_bofu((((v_0.len() as u64)) as u128));
t_29 = Big::S(0i64);
t_30 = __nm_beq(t_28, t_29);
if (t_30) != 0 {
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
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
let mut t_35: Tstrata_types_Value;
let mut t_39: Arc<String>;
let mut t_40: Tstd_Option_01f6520e;
let mut r_47: Arc<Vec<Arc<String>>>;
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
let mut v_41: Tstd_Tuple2_72ac6b2c;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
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
return r_180;
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_o1(mut a1: Tstrata_types_SettingDef, mut v_49: i64, mut v_50: i64, mut a0: Arc<String>, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_61: u8;
let mut t_62: u8;
let mut r_167: Arc<Vec<Arc<String>>>;
let mut r_180: Arc<Vec<Arc<String>>>;
{ let __nm_s = a1.f_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_52: i64;
let mut t_53: u8;
let mut t_54: u8;
v_52 = __f0.clone();
t_53 = (((v_49) <= (v_52)) as u8);
t_54 = (((v_52) <= (v_50)) as u8);
r_61 = ((t_53) & (t_54));
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_56: i64;
let mut t_57: u8;
let mut t_58: u8;
v_56 = __f0.clone();
t_57 = (((v_49) <= (v_56)) as u8);
t_58 = (((v_56) <= (v_50)) as u8);
r_61 = ((t_57) & (t_58));
}
_ => {
r_61 = 0u8;
}
}
}
t_62 = ((r_61) ^ (1u8));
if (t_62) != 0 {
r_167 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_o2(v_50, v_49, a1, a0, a3);
} else {
r_167 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_o3(v_50, v_49, a1, a0, a3);
}
r_180 = r_167;
return r_180;
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_o2(mut v_50: i64, mut v_49: i64, mut a1: Tstrata_types_SettingDef, mut a0: Arc<String>, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_63: u8;
let mut r_108: Arc<Vec<Arc<String>>>;
let mut t_109: Arc<String>;
let mut t_110: Big;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
let mut t_113: Big;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut r_167: Arc<Vec<Arc<String>>>;
t_63 = (((v_50) < (v_49)) as u8);
if (t_63) != 0 {
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: u8;
let mut t_67: u8;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: u8;
let mut t_71: u8;
let mut t_72: u8;
let mut r_79: Arc<Vec<Arc<String>>>;
let mut t_80: Arc<String>;
let mut t_81: Big;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Big;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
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
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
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
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: u8;
let mut t_95: u8;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: u8;
let mut t_99: u8;
let mut t_100: u8;
let mut r_107: Arc<Vec<Arc<String>>>;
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
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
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
return r_167;
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_o3(mut v_50: i64, mut v_49: i64, mut a1: Tstrata_types_SettingDef, mut a0: Arc<String>, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_121: u8;
let mut r_166: Arc<Vec<Arc<String>>>;
let mut r_167: Arc<Vec<Arc<String>>>;
t_121 = (((v_50) < (v_49)) as u8);
if (t_121) != 0 {
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut t_124: u8;
let mut t_125: u8;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: u8;
let mut t_129: u8;
let mut t_130: u8;
let mut r_137: Arc<Vec<Arc<String>>>;
let mut t_138: Arc<String>;
let mut t_139: Big;
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Big;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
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
let mut t_131: Arc<String>;
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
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
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: u8;
let mut t_153: u8;
let mut t_154: Arc<String>;
let mut t_155: Arc<String>;
let mut t_156: u8;
let mut t_157: u8;
let mut t_158: u8;
let mut r_165: Arc<Vec<Arc<String>>>;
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
let mut t_159: Arc<String>;
let mut t_160: Arc<String>;
let mut t_161: Arc<String>;
let mut t_162: Arc<String>;
let mut t_163: Arc<String>;
let mut t_164: Arc<String>;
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
return r_167;
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_o4(mut a1: Tstrata_types_SettingDef, mut a0: Arc<String>, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_169: Arc<String>;
let mut t_170: Arc<String>;
let mut t_171: u8;
let mut t_172: u8;
let mut r_179: Arc<Vec<Arc<String>>>;
let mut r_180: Arc<Vec<Arc<String>>>;
t_169 = a1.f_2.f_0.clone();
t_170 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kbf9584fd();
t_171 = __nm_seq(&*{t_169}, &*{t_170});
t_172 = ((t_171) ^ (1u8));
if (t_172) != 0 {
let mut t_173: Arc<String>;
let mut t_174: Arc<String>;
let mut t_175: Arc<String>;
let mut t_176: Arc<String>;
let mut t_177: Arc<String>;
let mut t_178: Arc<String>;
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
return r_180;
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>, mut a2: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_80: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0.f_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d569fa66::C0 => {
r_80 = a2;
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
let mut v_0: Tstd_Map_ca3cda9c;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_12: Arc<Vec<Arc<String>>>;
let mut x_13: Arc<Vec<Arc<String>>>;
let mut t_14: Arc<Vec<Tstd_Tuple2_ce2945c9>>;
let mut t_15: Arc<Vec<Arc<String>>>;
let mut t_17: u64;
let mut t_18: u64;
v_0 = __f0;
x_1 = k_std_map_size_335da5fe(v_0.clone());
t_2 = k_strata_kernel_limits_MAX_SETTINGS_2869536e(0u8);
t_3 = __nm_blt(t_2, x_1.clone());
if (t_3) != 0 {
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Big;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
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
let mut t_16: Tstd_Tuple2_ce2945c9;
let mut t_20: Arc<String>;
let mut t_21: Tstrata_types_SettingId;
let mut x_22: Arc<String>;
let mut t_23: Tstrata_types_SettingId;
let mut t_24: u8;
let mut t_25: u8;
let mut r_30: Arc<Vec<Arc<String>>>;
let mut x_31: Arc<Vec<Arc<String>>>;
let mut t_32: Tstd_Set_be3942e6;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: u8;
let mut r_38: Arc<Vec<Arc<String>>>;
let mut x_39: Arc<Vec<Arc<String>>>;
let mut t_40: Tstd_Option_0a901e80;
let mut r_43: u8;
let mut r_46: Arc<Vec<Arc<String>>>;
let mut x_47: Arc<Vec<Arc<String>>>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: u8;
let mut r_54: Arc<Vec<Arc<String>>>;
let mut x_55: Arc<Vec<Arc<String>>>;
let mut t_59: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_60: u8;
let mut r_63: Arc<Vec<Arc<String>>>;
let mut x_64: Arc<Vec<Arc<String>>>;
let mut t_65: Tstrata_types_SettingType;
let mut t_66: Tstrata_types_Value;
let mut t_67: Tstd_Option_01f6520e;
let mut r_74: Arc<Vec<Arc<String>>>;
let mut x_75: Arc<Vec<Arc<String>>>;
let mut t_76: Tstd_Option_94b86190;
let mut r_78: Arc<Vec<Arc<String>>>;
let mut x_79: Arc<Vec<Arc<String>>>;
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
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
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
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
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
let mut v_41: Tstrata_types_SettingLevel;
let mut r_42: u8;
v_41 = __f0;
{ let __nm_s = v_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C2 => {
r_42 = 1u8;
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_42 = 1u8;
}
_ => {
r_42 = 0u8;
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
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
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
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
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
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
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
let mut v_68: Tstd_Tuple2_72ac6b2c;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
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
let mut v_77: Tstrata_types_SettingAllowed;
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
let mut t_58: Arc<String>;
t_58 = cp_57.f_0.f_0;
return __nm_seq(&*{a0}, &*{t_58});
}

pub fn k_strata_kernel_settings_definition_proble_3256fd2f_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f(0u8);
return k_strata_kernel_settings_definition_proble_17431caa_u(a0, t_0, a1);
}

pub fn k_strata_kernel_settings_is_open_4b796051_u(mut a0: Tstrata_types_SettingDef, mut a1: Tstrata_types_SettingLevel) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>;
let mut t_1: u8;
let mut r_6: u8;
t_0 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_1 = k_std_set_has_bc5e3875_u(t_0, a0.f_4, a1.clone());
if (t_1) != 0 {
let mut r_5: u8;
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0a901e80::C0 => {
r_5 = 1u8;
}
__nm_Tstd_Option_0a901e80::C1(__f0) => {
let mut v_2: Tstrata_types_SettingLevel;
let mut t_3: u8;
let mut t_4: u8;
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

pub fn k_strata_kernel_settings_rank_94d462f4(mut a0: Tstrata_types_SettingLevel) -> u8 {
let mut r_0: u8;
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

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u(mut a0: Arc<String>, mut a1: Tstrata_types_Value) -> Tstd_Option_01f6520e {
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut r_111: Tstd_Option_01f6520e;
t_0 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k1fde4a0b();
t_1 = __nm_seq(&*{a0.clone()}, &*{t_0});
if (t_1) != 0 {
r_111 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_o0(a1, a0);
} else {
r_111 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_o1(a0, a1);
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

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_o0(mut a1: Tstrata_types_Value, mut a0: Arc<String>) -> Tstd_Option_01f6520e {
let mut r_8: u8;
let mut r_22: Tstd_Option_01f6520e;
let mut r_111: Tstd_Option_01f6520e;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C1(__f0) => {
r_8 = 1u8;
}
_ => {
r_8 = 0u8;
}
}
}
if (r_8) != 0 {
let mut t_9: Tstd_Option_ac72a09a;
let mut r_13: Tstd_Option_01f6520e;
t_9 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_13 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_10: Arc<String>;
let mut t_11: Tstrata_types_ErrorKind;
let mut t_12: Tstd_Tuple2_72ac6b2c;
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
let mut t_14: Tstrata_types_ErrorKind;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Tstd_Tuple2_72ac6b2c;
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
return r_111;
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_o1(mut a0: Arc<String>, mut a1: Tstrata_types_Value) -> Tstd_Option_01f6520e {
let mut t_23: Arc<String>;
let mut t_24: u8;
let mut r_110: Tstd_Option_01f6520e;
let mut r_111: Tstd_Option_01f6520e;
t_23 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k5cfd33a4();
t_24 = __nm_seq(&*{a0.clone()}, &*{t_23});
if (t_24) != 0 {
let mut r_31: u8;
let mut r_45: Tstd_Option_01f6520e;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C2(__f0) => {
r_31 = 1u8;
}
_ => {
r_31 = 0u8;
}
}
}
if (r_31) != 0 {
let mut t_32: Tstd_Option_ac72a09a;
let mut r_36: Tstd_Option_01f6520e;
t_32 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_36 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_33: Arc<String>;
let mut t_34: Tstrata_types_ErrorKind;
let mut t_35: Tstd_Tuple2_72ac6b2c;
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
let mut t_37: Tstrata_types_ErrorKind;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Tstd_Tuple2_72ac6b2c;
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
let mut t_46: Arc<String>;
let mut t_47: u8;
let mut r_109: Tstd_Option_01f6520e;
t_46 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k0d116383();
t_47 = __nm_seq(&*{a0.clone()}, &*{t_46});
if (t_47) != 0 {
let mut r_54: u8;
let mut r_68: Tstd_Option_01f6520e;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C3(__f0) => {
r_54 = 1u8;
}
_ => {
r_54 = 0u8;
}
}
}
if (r_54) != 0 {
let mut t_55: Tstd_Option_ac72a09a;
let mut r_59: Tstd_Option_01f6520e;
t_55 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_59 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_56: Arc<String>;
let mut t_57: Tstrata_types_ErrorKind;
let mut t_58: Tstd_Tuple2_72ac6b2c;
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
let mut t_60: Tstrata_types_ErrorKind;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Tstd_Tuple2_72ac6b2c;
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
let mut t_69: Arc<String>;
let mut t_70: u8;
let mut r_108: Tstd_Option_01f6520e;
t_69 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_ke92fb87c();
t_70 = __nm_seq(&*{a0.clone()}, &*{t_69});
if (t_70) != 0 {
let mut r_77: u8;
let mut r_91: Tstd_Option_01f6520e;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C4(__f0) => {
r_77 = 1u8;
}
_ => {
r_77 = 0u8;
}
}
}
if (r_77) != 0 {
let mut t_78: Tstd_Option_ac72a09a;
let mut r_82: Tstd_Option_01f6520e;
t_78 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_82 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_79: Arc<String>;
let mut t_80: Tstrata_types_ErrorKind;
let mut t_81: Tstd_Tuple2_72ac6b2c;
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
let mut t_83: Tstrata_types_ErrorKind;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstd_Tuple2_72ac6b2c;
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
let mut t_92: Tstd_Option_19fb4d02;
let mut r_107: Tstd_Option_01f6520e;
t_92 = k_strata_kernel_declared_types_lookup_5619b262(a0.clone());
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19fb4d02::C0 => {
let mut t_93: Tstrata_types_ErrorKind;
let mut t_94: Arc<String>;
let mut t_95: Tstd_Tuple2_72ac6b2c;
t_93 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432();
t_94 = k_strata_kernel_settings_unknown_type_34f4eaeb(a0);
t_95 = Tstd_Tuple2_72ac6b2c { f_0: t_93, f_1: t_94 };
r_107 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_95)) };
}
__nm_Tstd_Option_19fb4d02::C1(__f0) => {
let mut v_96: Tstrata_kernel_declared_types_DeclaredType;
let mut t_97: Tstd_Option_ac72a09a;
let mut r_106: Tstd_Option_01f6520e;
v_96 = __f0;
t_97 = k_strata_kernel_declared_types_value_probl_ddbc156d_u(v_96, a1.clone());
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_98: Tstd_Option_ac72a09a;
let mut r_102: Tstd_Option_01f6520e;
t_98 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_102 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Tstrata_types_ErrorKind;
let mut t_101: Tstd_Tuple2_72ac6b2c;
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
let mut v_103: Arc<String>;
let mut t_104: Tstrata_types_ErrorKind;
let mut t_105: Tstd_Tuple2_72ac6b2c;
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
return r_111;
}

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut r_9: Arc<String>;
t_0 = k_strata_kernel_settings_unknown_type_34f4eaeb_k0c31b627();
t_1 = __nm_seq(&*{a0.clone()}, &*{t_0});
if (t_1) != 0 {
r_9 = k_strata_kernel_settings_unknown_type_34f4eaeb_k34d33c1e();
} else {
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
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

pub fn k_strata_kernel_templates_is_name_127d28c7(mut a0: Arc<String>) -> u8 {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_19: u8;
t_0 = Big::S(64i64);
t_1 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_2 = __nm_blt(t_0, t_1);
if (t_2) != 0 {
r_19 = 0u8;
} else {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_18: u8;
t_3 = k_std_str_char_len_96e96389(a0.clone());
t_4 = Big::S(1i64);
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
r_18 = 0u8;
} else {
let mut t_6: Big;
let mut t_7: u32;
let mut t_8: u8;
let mut r_17: u8;
t_6 = Big::S(0i64);
t_7 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_6);
t_8 = k_std_char_is_ascii_lower_bf9a6c9e(t_7);
if (t_8) != 0 {
let mut t_16: Arc<dyn Fn(u32) -> u8>;
t_16 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_templates_is_name_127d28c7_l_9(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_17 = k_std_str_all_chars_2cab6ee1_u(a0, t_16);
} else {
r_17 = 0u8;
}
r_18 = r_17;
}
r_19 = r_18;
}
return r_19;
}

pub fn k_strata_kernel_templates_is_name_127d28c7_l_9(mut a0: u32) -> u8 {
let mut t_10: u8;
let mut r_15: u8;
t_10 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_10) != 0 {
r_15 = 1u8;
} else {
let mut t_11: u8;
let mut r_14: u8;
t_11 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_11) != 0 {
r_14 = 1u8;
} else {
let mut t_12: Big;
let mut t_13: Big;
t_12 = k_std_char_code_b1b749bb(a0);
t_13 = Big::S(95i64);
r_14 = __nm_beq(t_12, t_13);
}
r_15 = r_14;
}
return r_15;
}

pub fn k_strata_kernel_templates_line_problem_416253c7(mut a0: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<String>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_14: Tstd_Option_ac72a09a;
t_0 = k_std_str_trim_f3b21b62(a0.clone());
t_1 = __nm_bofu(((__nm_sblen(&*{t_0})) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
r_14 = k_strata_kernel_templates_line_problem_416253c7_k3eddbbec();
} else {
let mut t_7: Arc<dyn Fn(u32) -> u8>;
let mut t_8: u8;
let mut r_13: Tstd_Option_ac72a09a;
t_7 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_templates_line_problem_416253c7_l_4(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_8 = k_std_str_any_chars_0109a723_u(a0.clone(), t_7);
if (t_8) != 0 {
r_13 = k_strata_kernel_templates_line_problem_416253c7_k9faf65df();
} else {
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: u8;
let mut r_12: Tstd_Option_ac72a09a;
t_9 = Big::S(998i64);
t_10 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
t_11 = __nm_blt(t_9, t_10);
if (t_11) != 0 {
r_12 = k_strata_kernel_templates_line_problem_416253c7_k6fc69d73();
} else {
r_12 = k_strata_kernel_templates_line_problem_416253c7_ke852a63e();
}
r_13 = r_12;
}
r_14 = r_13;
}
return r_14;
}

fn k_strata_kernel_templates_line_problem_416253c7_k3eddbbec__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("is empty")))) };
}

pub fn k_strata_kernel_templates_line_problem_416253c7_k3eddbbec() -> Tstd_Option_ac72a09a { __nm_konst(3279297275686951148u64, "k_strata_kernel_templates_line_problem_416253c7_k3eddbbec", k_strata_kernel_templates_line_problem_416253c7_k3eddbbec__nm_init) }

fn k_strata_kernel_templates_line_problem_416253c7_k6fc69d73__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("is longer than 998 bytes")))) };
}

pub fn k_strata_kernel_templates_line_problem_416253c7_k6fc69d73() -> Tstd_Option_ac72a09a { __nm_konst(2481517174210335212u64, "k_strata_kernel_templates_line_problem_416253c7_k6fc69d73", k_strata_kernel_templates_line_problem_416253c7_k6fc69d73__nm_init) }

fn k_strata_kernel_templates_line_problem_416253c7_k9faf65df__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("has a line break")))) };
}

pub fn k_strata_kernel_templates_line_problem_416253c7_k9faf65df() -> Tstd_Option_ac72a09a { __nm_konst(3198851456639603495u64, "k_strata_kernel_templates_line_problem_416253c7_k9faf65df", k_strata_kernel_templates_line_problem_416253c7_k9faf65df__nm_init) }

fn k_strata_kernel_templates_line_problem_416253c7_ke852a63e__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_templates_line_problem_416253c7_ke852a63e() -> Tstd_Option_ac72a09a { __nm_konst(17262528475514070197u64, "k_strata_kernel_templates_line_problem_416253c7_ke852a63e", k_strata_kernel_templates_line_problem_416253c7_ke852a63e__nm_init) }

pub fn k_strata_kernel_templates_line_problem_416253c7_l_4(mut a0: u32) -> u8 {
let mut t_5: u8;
let mut t_6: u8;
t_5 = (((a0) == (13u32)) as u8);
t_6 = (((a0) == (10u32)) as u8);
return ((t_5) | (t_6));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_1: Arc<Vec<Tstrata_types_AutomationDef>>;
let mut r_3: Arc<Vec<Tstd_Tuple2_f132b38e>>;
let mut r_5: Arc<Vec<Tstd_Tuple2_07461b06>>;
let mut r_7: Arc<Vec<Tstd_Tuple2_e0dbabe7>>;
let mut t_8: Arc<Vec<Arc<String>>>;
let mut t_10: u64;
let mut t_11: u64;
let mut t_29: Arc<Vec<Arc<String>>>;
let mut t_31: u64;
let mut t_32: u64;
let mut t_40: Arc<Vec<Arc<String>>>;
let mut t_42: u64;
let mut t_43: u64;
let mut t_191: Arc<Vec<Arc<String>>>;
let mut t_193: u64;
let mut t_194: u64;
{ let __nm_s = a0.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_1 = k_strata_kernel_templates_problems_ca8fa7cd_u_kcdcd708d();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
let mut v_0: Tstd_Map_2d8a65c3;
v_0 = __f0.clone();
r_1 = k_std_map_values_e7ba4442(v_0);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_18.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b7b7d024::C0 => {
r_3 = k_strata_kernel_templates_problems_ca8fa7cd_u_k4dca2866();
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
let mut v_2: Tstd_Map_19a9c94d;
v_2 = __f0.clone();
r_3 = k_std_map_entries_b3d51411(v_2);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_5 = k_strata_kernel_templates_problems_ca8fa7cd_u_k182e5277();
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_4: Tstd_Map_6067714f;
v_4 = __f0.clone();
r_5 = k_std_map_entries_c50de35e(v_4);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_7 = k_strata_kernel_templates_problems_ca8fa7cd_u_kbfe6b3c2();
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_6: Tstd_Map_89c59361;
v_6 = __f0.clone();
r_7 = k_std_map_entries_7e9dbede(v_6);
}
_ => {
__nm_trap();
}
}
}
t_8 = a1;
t_10 = 0u64;
t_11 = (r_7.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.templates.problems");
let mut t_9: Tstd_Tuple2_e0dbabe7;
let mut t_13: Arc<String>;
let mut t_14: Tstrata_types_TemplateId;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Tstd_Tuple2_c93ae201;
let mut t_18: Tstrata_types_StructuredBlocks;
let mut x_19: Arc<Vec<Arc<String>>>;
let mut r_22: u8;
let mut r_28: Arc<Vec<Arc<String>>>;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = r_7[__nm_ix(t_10)].clone();
t_13 = k_strata_kernel_templates_problems_ca8fa7cd_u_k35a98011();
t_14 = t_9.f_1.f_0.clone();
t_15 = k_strata_kernel_templates_problems_ca8fa7cd_u_kd061921c();
t_16 = t_9.f_1.f_1.clone();
t_17 = Tstd_Tuple2_c93ae201 { f_0: t_15, f_1: t_16 };
t_18 = t_9.f_1.f_2;
x_19 = k_strata_kernel_templates_template_problem_e0a49b13_u(a0.clone(), t_13, t_9.f_0.clone(), t_14, t_17, t_18.f_0, t_8);
{ let __nm_s = a0.f_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_22 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_20: Tstd_Map_6067714f;
let mut t_21: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_20 = __f0.clone();
t_21 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_22 = k_std_map_has_ed48918e_u(t_21, v_20, t_9.f_0.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_22) != 0 {
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
t_23 = k_strata_kernel_templates_problems_ca8fa7cd_u_k0a879ab1();
t_24 = t_9.f_0.f_0;
t_25 = k_strata_kernel_templates_problems_ca8fa7cd_u_k8dafc9ab();
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = __nm_cat(t_23, &*{t_26});
r_28 = { let mut __t = x_19; let __v = t_27; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_28 = x_19;
}
t_8 = r_28;
t_10 = (t_10).wrapping_add(1u64);
}
t_29 = t_8;
t_31 = 0u64;
t_32 = (r_5.len() as u64);
'l_L_33: loop {
__nm_tick("strata.kernel.templates.problems");
let mut t_30: Tstd_Tuple2_07461b06;
let mut t_34: Arc<String>;
let mut t_35: Tstrata_types_TemplateId;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Tstd_Tuple2_c93ae201;
let mut t_39: Tstrata_types_StructuredBlocks;
if ((((t_31) >= (t_32)) as u8)) != 0 {
break 'l_L_33;
} else {
}
t_30 = r_5[__nm_ix(t_31)].clone();
t_34 = k_strata_kernel_templates_problems_ca8fa7cd_u_k39fb133f();
t_35 = t_30.f_1.f_0.clone();
t_36 = k_strata_kernel_templates_problems_ca8fa7cd_u_ka6a565e4();
t_37 = t_30.f_1.f_1.clone();
t_38 = Tstd_Tuple2_c93ae201 { f_0: t_36, f_1: t_37 };
t_39 = t_30.f_1.f_2;
t_29 = k_strata_kernel_templates_template_problem_e0a49b13_u(a0.clone(), t_34, t_30.f_0, t_35, t_38, t_39.f_0, t_29);
t_31 = (t_31).wrapping_add(1u64);
}
t_40 = t_29;
t_42 = 0u64;
t_43 = (r_3.len() as u64);
'l_L_44: loop {
__nm_tick("strata.kernel.templates.problems");
let mut t_41: Tstd_Tuple2_f132b38e;
let mut t_45: Big;
let mut t_46: Arc<String>;
let mut t_47: Big;
let mut t_48: u8;
let mut r_190: Arc<Vec<Arc<String>>>;
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
t_41 = r_3[__nm_ix(t_42)].clone();
t_45 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_46 = t_41.f_1.f_2.clone();
t_47 = __nm_bofu(((__nm_sblen(&*{t_46})) as u128));
t_48 = __nm_blt(t_45, t_47);
if (t_48) != 0 {
r_190 = k_strata_kernel_templates_problems_ca8fa7cd_u_o0(t_41, t_40);
} else {
r_190 = k_strata_kernel_templates_problems_ca8fa7cd_u_o1(t_41, t_40);
}
t_40 = r_190;
t_42 = (t_42).wrapping_add(1u64);
}
t_191 = t_40;
t_193 = 0u64;
t_194 = (r_1.len() as u64);
'l_L_195: loop {
__nm_tick("strata.kernel.templates.problems");
let mut t_192: Tstrata_types_AutomationDef;
let mut t_196: Arc<Vec<Tstd_Tuple2_f4f1e80d>>;
let mut t_197: Arc<Vec<Arc<String>>>;
let mut t_199: u64;
let mut t_200: u64;
if ((((t_193) >= (t_194)) as u8)) != 0 {
break 'l_L_195;
} else {
}
t_192 = r_1[__nm_ix(t_193)].clone();
t_196 = k_std_map_entries_34121954(t_192.f_5.clone());
t_197 = t_191;
t_199 = 0u64;
t_200 = (t_196.len() as u64);
'l_L_201: loop {
__nm_tick("strata.kernel.templates.problems");
let mut t_198: Tstd_Tuple2_f4f1e80d;
let mut t_202: Tstrata_types_AutomationStep;
let mut r_377: Arc<Vec<Arc<String>>>;
if ((((t_199) >= (t_200)) as u8)) != 0 {
break 'l_L_201;
} else {
}
t_198 = t_196[__nm_ix(t_199)].clone();
t_202 = t_198.f_1.f_0.clone();
{ let __nm_s = t_202;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
let mut v_214: Tstrata_types_TemplateId;
v_214 = __f0;
r_377 = k_strata_kernel_templates_problems_ca8fa7cd_u_o2(a0.clone(), v_214, t_192.clone(), t_198, t_197);
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
let mut v_262: Tstrata_types_TemplateId;
v_262 = __f0;
r_377 = k_strata_kernel_templates_problems_ca8fa7cd_u_o3(a0.clone(), v_262, t_192.clone(), t_198, t_197);
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_310: Tstrata_types_TemplateId;
v_310 = __f1;
r_377 = k_strata_kernel_templates_problems_ca8fa7cd_u_o4(a0.clone(), v_310, t_192.clone(), t_198, t_197);
}
_ => {
r_377 = t_197;
}
}
}
t_197 = r_377;
t_199 = (t_199).wrapping_add(1u64);
}
t_191 = t_197;
t_193 = (t_193).wrapping_add(1u64);
}
return t_191;
}

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k0a879ab1__nm_init() -> Arc<String> {
return Arc::new(String::from("template "));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k0a879ab1() -> Arc<String> { __nm_konst(3993664658064521135u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k0a879ab1", k_strata_kernel_templates_problems_ca8fa7cd_u_k0a879ab1__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k11aa2b80__nm_init() -> Arc<String> {
return Arc::new(String::from(": the fallback is longer than "));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k11aa2b80() -> Arc<String> { __nm_konst(14826489754325381358u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k11aa2b80", k_strata_kernel_templates_problems_ca8fa7cd_u_k11aa2b80__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k182e5277__nm_init() -> Arc<Vec<Tstd_Tuple2_07461b06>> {
return Arc::new(Vec::<Tstd_Tuple2_07461b06>::new());
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k182e5277() -> Arc<Vec<Tstd_Tuple2_07461b06>> { __nm_konst(6373543006696383512u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k182e5277", k_strata_kernel_templates_problems_ca8fa7cd_u_k182e5277__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k35a98011__nm_init() -> Arc<String> {
return Arc::new(String::from("mail"));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k35a98011() -> Arc<String> { __nm_konst(11295809861752038153u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k35a98011", k_strata_kernel_templates_problems_ca8fa7cd_u_k35a98011__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k39fb133f__nm_init() -> Arc<String> {
return Arc::new(String::from("notice"));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k39fb133f() -> Arc<String> { __nm_konst(3270614382950879979u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k39fb133f", k_strata_kernel_templates_problems_ca8fa7cd_u_k39fb133f__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb() -> Arc<String> { __nm_konst(1361103960468159168u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb", k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k4b8a613f__nm_init() -> Arc<String> {
return Arc::new(String::from(" bytes"));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k4b8a613f() -> Arc<String> { __nm_konst(16474834880220828124u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k4b8a613f", k_strata_kernel_templates_problems_ca8fa7cd_u_k4b8a613f__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k4dca2866__nm_init() -> Arc<Vec<Tstd_Tuple2_f132b38e>> {
return Arc::new(Vec::<Tstd_Tuple2_f132b38e>::new());
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k4dca2866() -> Arc<Vec<Tstd_Tuple2_f132b38e>> { __nm_konst(11375167359326630537u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k4dca2866", k_strata_kernel_templates_problems_ca8fa7cd_u_k4dca2866__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2__nm_init() -> Arc<String> {
return Arc::new(String::from(": is stored under another name, "));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2() -> Arc<String> { __nm_konst(9342833142290456403u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2", k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e__nm_init() -> Arc<String> {
return Arc::new(String::from("token "));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e() -> Arc<String> { __nm_konst(4714852509417533921u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e", k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k7b6f064f__nm_init() -> Arc<String> {
return Arc::new(String::from(": creates a notice from the mail template "));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k7b6f064f() -> Arc<String> { __nm_konst(65172564755409591u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k7b6f064f", k_strata_kernel_templates_problems_ca8fa7cd_u_k7b6f064f__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k8dafc9ab__nm_init() -> Arc<String> {
return Arc::new(String::from(": is both a mail template and a notice template"));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k8dafc9ab() -> Arc<String> { __nm_konst(17873346563891979845u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k8dafc9ab", k_strata_kernel_templates_problems_ca8fa7cd_u_k8dafc9ab__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_ka6a565e4__nm_init() -> Arc<String> {
return Arc::new(String::from("title"));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_ka6a565e4() -> Arc<String> { __nm_konst(1403165408458112078u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_ka6a565e4", k_strata_kernel_templates_problems_ca8fa7cd_u_ka6a565e4__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_kb70f721b__nm_init() -> Arc<String> {
return Arc::new(String::from(": sends the notice template "));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_kb70f721b() -> Arc<String> { __nm_konst(10634418965804328744u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_kb70f721b", k_strata_kernel_templates_problems_ca8fa7cd_u_kb70f721b__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081__nm_init() -> Arc<String> {
return Arc::new(String::from("automation "));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081() -> Arc<String> { __nm_konst(7866603369032132832u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081", k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_kbfb057ea__nm_init() -> Arc<String> {
return Arc::new(String::from(" as mail"));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_kbfb057ea() -> Arc<String> { __nm_konst(6602820749337335598u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_kbfb057ea", k_strata_kernel_templates_problems_ca8fa7cd_u_kbfb057ea__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_kbfe6b3c2__nm_init() -> Arc<Vec<Tstd_Tuple2_e0dbabe7>> {
return Arc::new(Vec::<Tstd_Tuple2_e0dbabe7>::new());
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_kbfe6b3c2() -> Arc<Vec<Tstd_Tuple2_e0dbabe7>> { __nm_konst(11287415860027139651u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_kbfe6b3c2", k_strata_kernel_templates_problems_ca8fa7cd_u_kbfe6b3c2__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_kcdcd708d__nm_init() -> Arc<Vec<Tstrata_types_AutomationDef>> {
return Arc::new(Vec::<Tstrata_types_AutomationDef>::new());
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_kcdcd708d() -> Arc<Vec<Tstrata_types_AutomationDef>> { __nm_konst(1596463199577415286u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_kcdcd708d", k_strata_kernel_templates_problems_ca8fa7cd_u_kcdcd708d__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_kd061921c__nm_init() -> Arc<String> {
return Arc::new(String::from("subject"));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_kd061921c() -> Arc<String> { __nm_konst(7260733191454905489u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_kd061921c", k_strata_kernel_templates_problems_ca8fa7cd_u_kd061921c__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_ke02f97b5__nm_init() -> Arc<String> {
return Arc::new(String::from(": expression: "));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_ke02f97b5() -> Arc<String> { __nm_konst(17503732913253750007u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_ke02f97b5", k_strata_kernel_templates_problems_ca8fa7cd_u_ke02f97b5__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_kecdc1812__nm_init() -> Arc<String> {
return Arc::new(String::from(": the name is lower-case letters, digits and underscores, beginning with a letter"));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_kecdc1812() -> Arc<String> { __nm_konst(9141932201550158195u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_kecdc1812", k_strata_kernel_templates_problems_ca8fa7cd_u_kecdc1812__nm_init) }

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_o0(mut t_41: Tstd_Tuple2_f132b38e, mut t_40: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_49: Tstrata_types_Expression;
let mut t_50: Tstrata_types_Result_51e0da99;
let mut r_114: Arc<Vec<Arc<String>>>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Big;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut r_190: Arc<Vec<Arc<String>>>;
t_49 = t_41.f_1.f_1.clone();
t_50 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(t_49.f_0);
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut t_52: Arc<String>;
let mut t_53: u8;
let mut t_54: u8;
let mut r_79: Arc<Vec<Arc<String>>>;
t_52 = t_41.f_1.f_0.clone();
t_53 = k_strata_kernel_templates_is_name_127d28c7(t_52);
t_54 = ((t_53) ^ (1u8));
if (t_54) != 0 {
let mut t_55: Arc<String>;
let mut t_56: u8;
let mut t_57: u8;
let mut r_64: Arc<Vec<Arc<String>>>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
t_55 = t_41.f_1.f_0.clone();
t_56 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_55});
t_57 = ((t_56) ^ (1u8));
if (t_57) != 0 {
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
t_58 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_59 = __nm_cat(t_58, &*{t_41.f_0.clone()});
t_60 = k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2();
t_61 = t_41.f_1.f_0;
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = __nm_cat(t_59, &*{t_62});
r_64 = { let mut __t = t_40; let __v = t_63; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_64 = t_40;
}
t_65 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_66 = __nm_cat(t_65, &*{t_41.f_0.clone()});
t_67 = k_strata_kernel_templates_problems_ca8fa7cd_u_kecdc1812();
t_68 = __nm_cat(t_66, &*{t_67});
r_79 = { let mut __t = r_64; let __v = t_68; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_69: Arc<String>;
let mut t_70: u8;
let mut t_71: u8;
let mut r_78: Arc<Vec<Arc<String>>>;
t_69 = t_41.f_1.f_0.clone();
t_70 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_69});
t_71 = ((t_70) ^ (1u8));
if (t_71) != 0 {
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
t_72 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_73 = __nm_cat(t_72, &*{t_41.f_0.clone()});
t_74 = k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2();
t_75 = t_41.f_1.f_0;
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = __nm_cat(t_73, &*{t_76});
r_78 = { let mut __t = t_40; let __v = t_77; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_78 = t_40;
}
r_79 = r_78;
}
r_114 = r_79;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: u8;
let mut t_83: u8;
let mut r_108: Arc<Vec<Arc<String>>>;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
let mut t_113: Arc<String>;
v_80 = __f0;
t_81 = t_41.f_1.f_0.clone();
t_82 = k_strata_kernel_templates_is_name_127d28c7(t_81);
t_83 = ((t_82) ^ (1u8));
if (t_83) != 0 {
let mut t_84: Arc<String>;
let mut t_85: u8;
let mut t_86: u8;
let mut r_93: Arc<Vec<Arc<String>>>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
t_84 = t_41.f_1.f_0.clone();
t_85 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_84});
t_86 = ((t_85) ^ (1u8));
if (t_86) != 0 {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
t_87 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_88 = __nm_cat(t_87, &*{t_41.f_0.clone()});
t_89 = k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2();
t_90 = t_41.f_1.f_0;
t_91 = __nm_cat(t_89, &*{t_90});
t_92 = __nm_cat(t_88, &*{t_91});
r_93 = { let mut __t = t_40; let __v = t_92; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_93 = t_40;
}
t_94 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_95 = __nm_cat(t_94, &*{t_41.f_0.clone()});
t_96 = k_strata_kernel_templates_problems_ca8fa7cd_u_kecdc1812();
t_97 = __nm_cat(t_95, &*{t_96});
r_108 = { let mut __t = r_93; let __v = t_97; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_98: Arc<String>;
let mut t_99: u8;
let mut t_100: u8;
let mut r_107: Arc<Vec<Arc<String>>>;
t_98 = t_41.f_1.f_0.clone();
t_99 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_98});
t_100 = ((t_99) ^ (1u8));
if (t_100) != 0 {
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
t_101 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_102 = __nm_cat(t_101, &*{t_41.f_0.clone()});
t_103 = k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2();
t_104 = t_41.f_1.f_0;
t_105 = __nm_cat(t_103, &*{t_104});
t_106 = __nm_cat(t_102, &*{t_105});
r_107 = { let mut __t = t_40; let __v = t_106; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_107 = t_40;
}
r_108 = r_107;
}
t_109 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_110 = __nm_cat(t_109, &*{t_41.f_0.clone()});
t_111 = k_strata_kernel_templates_problems_ca8fa7cd_u_ke02f97b5();
t_112 = __nm_cat(t_111, &*{v_80});
t_113 = __nm_cat(t_110, &*{t_112});
r_114 = { let mut __t = r_108; let __v = t_113; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_115 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_116 = __nm_cat(t_115, &*{t_41.f_0});
t_117 = k_strata_kernel_templates_problems_ca8fa7cd_u_k11aa2b80();
t_118 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_119 = __nm_bdec(t_118);
t_120 = k_strata_kernel_templates_problems_ca8fa7cd_u_k4b8a613f();
t_121 = __nm_cat(t_119, &*{t_120});
t_122 = __nm_cat(t_117, &*{t_121});
t_123 = __nm_cat(t_116, &*{t_122});
r_190 = { let mut __t = r_114; let __v = t_123; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
return r_190;
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_o1(mut t_41: Tstd_Tuple2_f132b38e, mut t_40: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_124: Tstrata_types_Expression;
let mut t_125: Tstrata_types_Result_51e0da99;
let mut r_189: Arc<Vec<Arc<String>>>;
let mut r_190: Arc<Vec<Arc<String>>>;
t_124 = t_41.f_1.f_1.clone();
t_125 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(t_124.f_0);
{ let __nm_s = t_125;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut t_127: Arc<String>;
let mut t_128: u8;
let mut t_129: u8;
let mut r_154: Arc<Vec<Arc<String>>>;
t_127 = t_41.f_1.f_0.clone();
t_128 = k_strata_kernel_templates_is_name_127d28c7(t_127);
t_129 = ((t_128) ^ (1u8));
if (t_129) != 0 {
let mut t_130: Arc<String>;
let mut t_131: u8;
let mut t_132: u8;
let mut r_139: Arc<Vec<Arc<String>>>;
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
t_130 = t_41.f_1.f_0.clone();
t_131 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_130});
t_132 = ((t_131) ^ (1u8));
if (t_132) != 0 {
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
t_133 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_134 = __nm_cat(t_133, &*{t_41.f_0.clone()});
t_135 = k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2();
t_136 = t_41.f_1.f_0;
t_137 = __nm_cat(t_135, &*{t_136});
t_138 = __nm_cat(t_134, &*{t_137});
r_139 = { let mut __t = t_40; let __v = t_138; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_139 = t_40;
}
t_140 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_141 = __nm_cat(t_140, &*{t_41.f_0});
t_142 = k_strata_kernel_templates_problems_ca8fa7cd_u_kecdc1812();
t_143 = __nm_cat(t_141, &*{t_142});
r_154 = { let mut __t = r_139; let __v = t_143; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_144: Arc<String>;
let mut t_145: u8;
let mut t_146: u8;
let mut r_153: Arc<Vec<Arc<String>>>;
t_144 = t_41.f_1.f_0.clone();
t_145 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_144});
t_146 = ((t_145) ^ (1u8));
if (t_146) != 0 {
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
t_147 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_148 = __nm_cat(t_147, &*{t_41.f_0});
t_149 = k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2();
t_150 = t_41.f_1.f_0;
t_151 = __nm_cat(t_149, &*{t_150});
t_152 = __nm_cat(t_148, &*{t_151});
r_153 = { let mut __t = t_40; let __v = t_152; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_153 = t_40;
}
r_154 = r_153;
}
r_189 = r_154;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_155: Arc<String>;
let mut t_156: Arc<String>;
let mut t_157: u8;
let mut t_158: u8;
let mut r_183: Arc<Vec<Arc<String>>>;
let mut t_184: Arc<String>;
let mut t_185: Arc<String>;
let mut t_186: Arc<String>;
let mut t_187: Arc<String>;
let mut t_188: Arc<String>;
v_155 = __f0;
t_156 = t_41.f_1.f_0.clone();
t_157 = k_strata_kernel_templates_is_name_127d28c7(t_156);
t_158 = ((t_157) ^ (1u8));
if (t_158) != 0 {
let mut t_159: Arc<String>;
let mut t_160: u8;
let mut t_161: u8;
let mut r_168: Arc<Vec<Arc<String>>>;
let mut t_169: Arc<String>;
let mut t_170: Arc<String>;
let mut t_171: Arc<String>;
let mut t_172: Arc<String>;
t_159 = t_41.f_1.f_0.clone();
t_160 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_159});
t_161 = ((t_160) ^ (1u8));
if (t_161) != 0 {
let mut t_162: Arc<String>;
let mut t_163: Arc<String>;
let mut t_164: Arc<String>;
let mut t_165: Arc<String>;
let mut t_166: Arc<String>;
let mut t_167: Arc<String>;
t_162 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_163 = __nm_cat(t_162, &*{t_41.f_0.clone()});
t_164 = k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2();
t_165 = t_41.f_1.f_0;
t_166 = __nm_cat(t_164, &*{t_165});
t_167 = __nm_cat(t_163, &*{t_166});
r_168 = { let mut __t = t_40; let __v = t_167; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_168 = t_40;
}
t_169 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_170 = __nm_cat(t_169, &*{t_41.f_0.clone()});
t_171 = k_strata_kernel_templates_problems_ca8fa7cd_u_kecdc1812();
t_172 = __nm_cat(t_170, &*{t_171});
r_183 = { let mut __t = r_168; let __v = t_172; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_173: Arc<String>;
let mut t_174: u8;
let mut t_175: u8;
let mut r_182: Arc<Vec<Arc<String>>>;
t_173 = t_41.f_1.f_0.clone();
t_174 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_173});
t_175 = ((t_174) ^ (1u8));
if (t_175) != 0 {
let mut t_176: Arc<String>;
let mut t_177: Arc<String>;
let mut t_178: Arc<String>;
let mut t_179: Arc<String>;
let mut t_180: Arc<String>;
let mut t_181: Arc<String>;
t_176 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_177 = __nm_cat(t_176, &*{t_41.f_0.clone()});
t_178 = k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2();
t_179 = t_41.f_1.f_0;
t_180 = __nm_cat(t_178, &*{t_179});
t_181 = __nm_cat(t_177, &*{t_180});
r_182 = { let mut __t = t_40; let __v = t_181; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_182 = t_40;
}
r_183 = r_182;
}
t_184 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_185 = __nm_cat(t_184, &*{t_41.f_0});
t_186 = k_strata_kernel_templates_problems_ca8fa7cd_u_ke02f97b5();
t_187 = __nm_cat(t_186, &*{v_155});
t_188 = __nm_cat(t_185, &*{t_187});
r_189 = { let mut __t = r_183; let __v = t_188; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_190 = r_189;
return r_190;
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_o2(mut a0: Tstrata_types_TenantSchema, mut v_214: Tstrata_types_TemplateId, mut t_192: Tstrata_types_AutomationDef, mut t_198: Tstd_Tuple2_f4f1e80d, mut t_197: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_221: u8;
let mut r_224: u8;
let mut t_225: u8;
let mut t_226: u8;
let mut t_227: u8;
let mut r_261: Arc<Vec<Arc<String>>>;
let mut r_377: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0.f_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_221 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_219: Tstd_Map_6067714f;
let mut t_220: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_219 = __f0.clone();
t_220 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_221 = k_std_map_has_ed48918e_u(t_220, v_219, v_214.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_224 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_222: Tstd_Map_89c59361;
let mut t_223: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_222 = __f0.clone();
t_223 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_224 = k_std_map_has_5bd37e71_u(t_223, v_222, v_214.clone());
}
_ => {
__nm_trap();
}
}
}
t_225 = ((r_224) ^ (1u8));
t_226 = ((r_221) & (t_225));
t_227 = ((1u8) & (t_226));
if (t_227) != 0 {
let mut t_228: Arc<String>;
let mut t_229: Arc<String>;
let mut t_230: Arc<String>;
let mut t_231: Arc<String>;
let mut t_232: Arc<String>;
let mut t_233: Arc<String>;
let mut t_234: Arc<String>;
let mut t_235: Arc<String>;
let mut t_236: Arc<String>;
let mut t_237: Arc<String>;
let mut t_238: Arc<String>;
let mut t_239: Arc<String>;
t_228 = k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081();
t_229 = t_192.f_0.f_0;
t_230 = k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb();
t_231 = t_198.f_0.f_0;
t_232 = __nm_cat(t_230, &*{t_231});
t_233 = __nm_cat(t_229, &*{t_232});
t_234 = __nm_cat(t_228, &*{t_233});
t_235 = k_strata_kernel_templates_problems_ca8fa7cd_u_kb70f721b();
t_236 = k_strata_kernel_templates_problems_ca8fa7cd_u_kbfb057ea();
t_237 = __nm_cat(v_214.f_0, &*{t_236});
t_238 = __nm_cat(t_235, &*{t_237});
t_239 = __nm_cat(t_234, &*{t_238});
r_261 = { let mut __t = t_197; let __v = t_239; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_240: u8;
let mut r_243: u8;
let mut r_246: u8;
let mut t_247: u8;
let mut t_248: u8;
let mut t_249: u8;
let mut r_260: Arc<Vec<Arc<String>>>;
t_240 = ((1u8) ^ (1u8));
{ let __nm_s = a0.f_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4aadd276::C0 => {
r_243 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_241: Tstd_Map_89c59361;
let mut t_242: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_241 = __f0;
t_242 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_243 = k_std_map_has_5bd37e71_u(t_242, v_241, v_214.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08182db2::C0 => {
r_246 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_244: Tstd_Map_6067714f;
let mut t_245: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_244 = __f0;
t_245 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_246 = k_std_map_has_ed48918e_u(t_245, v_244, v_214.clone());
}
_ => {
__nm_trap();
}
}
}
t_247 = ((r_246) ^ (1u8));
t_248 = ((r_243) & (t_247));
t_249 = ((t_240) & (t_248));
if (t_249) != 0 {
let mut t_250: Arc<String>;
let mut t_251: Arc<String>;
let mut t_252: Arc<String>;
let mut t_253: Arc<String>;
let mut t_254: Arc<String>;
let mut t_255: Arc<String>;
let mut t_256: Arc<String>;
let mut t_257: Arc<String>;
let mut t_258: Arc<String>;
let mut t_259: Arc<String>;
t_250 = k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081();
t_251 = t_192.f_0.f_0;
t_252 = k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb();
t_253 = t_198.f_0.f_0;
t_254 = __nm_cat(t_252, &*{t_253});
t_255 = __nm_cat(t_251, &*{t_254});
t_256 = __nm_cat(t_250, &*{t_255});
t_257 = k_strata_kernel_templates_problems_ca8fa7cd_u_k7b6f064f();
t_258 = __nm_cat(t_257, &*{v_214.f_0});
t_259 = __nm_cat(t_256, &*{t_258});
r_260 = { let mut __t = t_197; let __v = t_259; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_260 = t_197;
}
r_261 = r_260;
}
r_377 = r_261;
return r_377;
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_o3(mut a0: Tstrata_types_TenantSchema, mut v_262: Tstrata_types_TemplateId, mut t_192: Tstrata_types_AutomationDef, mut t_198: Tstd_Tuple2_f4f1e80d, mut t_197: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_268: u8;
let mut r_271: u8;
let mut t_272: u8;
let mut t_273: u8;
let mut t_274: u8;
let mut r_308: Arc<Vec<Arc<String>>>;
let mut r_377: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0.f_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_268 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_266: Tstd_Map_6067714f;
let mut t_267: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_266 = __f0.clone();
t_267 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_268 = k_std_map_has_ed48918e_u(t_267, v_266, v_262.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_271 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_269: Tstd_Map_89c59361;
let mut t_270: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_269 = __f0.clone();
t_270 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_271 = k_std_map_has_5bd37e71_u(t_270, v_269, v_262.clone());
}
_ => {
__nm_trap();
}
}
}
t_272 = ((r_271) ^ (1u8));
t_273 = ((r_268) & (t_272));
t_274 = ((0u8) & (t_273));
if (t_274) != 0 {
let mut t_275: Arc<String>;
let mut t_276: Arc<String>;
let mut t_277: Arc<String>;
let mut t_278: Arc<String>;
let mut t_279: Arc<String>;
let mut t_280: Arc<String>;
let mut t_281: Arc<String>;
let mut t_282: Arc<String>;
let mut t_283: Arc<String>;
let mut t_284: Arc<String>;
let mut t_285: Arc<String>;
let mut t_286: Arc<String>;
t_275 = k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081();
t_276 = t_192.f_0.f_0;
t_277 = k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb();
t_278 = t_198.f_0.f_0;
t_279 = __nm_cat(t_277, &*{t_278});
t_280 = __nm_cat(t_276, &*{t_279});
t_281 = __nm_cat(t_275, &*{t_280});
t_282 = k_strata_kernel_templates_problems_ca8fa7cd_u_kb70f721b();
t_283 = k_strata_kernel_templates_problems_ca8fa7cd_u_kbfb057ea();
t_284 = __nm_cat(v_262.f_0, &*{t_283});
t_285 = __nm_cat(t_282, &*{t_284});
t_286 = __nm_cat(t_281, &*{t_285});
r_308 = { let mut __t = t_197; let __v = t_286; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_287: u8;
let mut r_290: u8;
let mut r_293: u8;
let mut t_294: u8;
let mut t_295: u8;
let mut t_296: u8;
let mut r_307: Arc<Vec<Arc<String>>>;
t_287 = ((0u8) ^ (1u8));
{ let __nm_s = a0.f_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4aadd276::C0 => {
r_290 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_288: Tstd_Map_89c59361;
let mut t_289: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_288 = __f0;
t_289 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_290 = k_std_map_has_5bd37e71_u(t_289, v_288, v_262.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08182db2::C0 => {
r_293 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_291: Tstd_Map_6067714f;
let mut t_292: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_291 = __f0;
t_292 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_293 = k_std_map_has_ed48918e_u(t_292, v_291, v_262.clone());
}
_ => {
__nm_trap();
}
}
}
t_294 = ((r_293) ^ (1u8));
t_295 = ((r_290) & (t_294));
t_296 = ((t_287) & (t_295));
if (t_296) != 0 {
let mut t_297: Arc<String>;
let mut t_298: Arc<String>;
let mut t_299: Arc<String>;
let mut t_300: Arc<String>;
let mut t_301: Arc<String>;
let mut t_302: Arc<String>;
let mut t_303: Arc<String>;
let mut t_304: Arc<String>;
let mut t_305: Arc<String>;
let mut t_306: Arc<String>;
t_297 = k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081();
t_298 = t_192.f_0.f_0;
t_299 = k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb();
t_300 = t_198.f_0.f_0;
t_301 = __nm_cat(t_299, &*{t_300});
t_302 = __nm_cat(t_298, &*{t_301});
t_303 = __nm_cat(t_297, &*{t_302});
t_304 = k_strata_kernel_templates_problems_ca8fa7cd_u_k7b6f064f();
t_305 = __nm_cat(t_304, &*{v_262.f_0});
t_306 = __nm_cat(t_303, &*{t_305});
r_307 = { let mut __t = t_197; let __v = t_306; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_307 = t_197;
}
r_308 = r_307;
}
r_377 = r_308;
return r_377;
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_o4(mut a0: Tstrata_types_TenantSchema, mut v_310: Tstrata_types_TemplateId, mut t_192: Tstrata_types_AutomationDef, mut t_198: Tstd_Tuple2_f4f1e80d, mut t_197: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_318: u8;
let mut r_321: u8;
let mut t_322: u8;
let mut t_323: u8;
let mut t_324: u8;
let mut r_358: Arc<Vec<Arc<String>>>;
let mut r_377: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0.f_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_318 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_316: Tstd_Map_6067714f;
let mut t_317: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_316 = __f0.clone();
t_317 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_318 = k_std_map_has_ed48918e_u(t_317, v_316, v_310.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_321 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_319: Tstd_Map_89c59361;
let mut t_320: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_319 = __f0.clone();
t_320 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_321 = k_std_map_has_5bd37e71_u(t_320, v_319, v_310.clone());
}
_ => {
__nm_trap();
}
}
}
t_322 = ((r_321) ^ (1u8));
t_323 = ((r_318) & (t_322));
t_324 = ((1u8) & (t_323));
if (t_324) != 0 {
let mut t_325: Arc<String>;
let mut t_326: Arc<String>;
let mut t_327: Arc<String>;
let mut t_328: Arc<String>;
let mut t_329: Arc<String>;
let mut t_330: Arc<String>;
let mut t_331: Arc<String>;
let mut t_332: Arc<String>;
let mut t_333: Arc<String>;
let mut t_334: Arc<String>;
let mut t_335: Arc<String>;
let mut t_336: Arc<String>;
t_325 = k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081();
t_326 = t_192.f_0.f_0;
t_327 = k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb();
t_328 = t_198.f_0.f_0;
t_329 = __nm_cat(t_327, &*{t_328});
t_330 = __nm_cat(t_326, &*{t_329});
t_331 = __nm_cat(t_325, &*{t_330});
t_332 = k_strata_kernel_templates_problems_ca8fa7cd_u_kb70f721b();
t_333 = k_strata_kernel_templates_problems_ca8fa7cd_u_kbfb057ea();
t_334 = __nm_cat(v_310.f_0, &*{t_333});
t_335 = __nm_cat(t_332, &*{t_334});
t_336 = __nm_cat(t_331, &*{t_335});
r_358 = { let mut __t = t_197; let __v = t_336; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_337: u8;
let mut r_340: u8;
let mut r_343: u8;
let mut t_344: u8;
let mut t_345: u8;
let mut t_346: u8;
let mut r_357: Arc<Vec<Arc<String>>>;
t_337 = ((1u8) ^ (1u8));
{ let __nm_s = a0.f_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4aadd276::C0 => {
r_340 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_338: Tstd_Map_89c59361;
let mut t_339: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_338 = __f0;
t_339 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_340 = k_std_map_has_5bd37e71_u(t_339, v_338, v_310.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08182db2::C0 => {
r_343 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_341: Tstd_Map_6067714f;
let mut t_342: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_341 = __f0;
t_342 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_343 = k_std_map_has_ed48918e_u(t_342, v_341, v_310.clone());
}
_ => {
__nm_trap();
}
}
}
t_344 = ((r_343) ^ (1u8));
t_345 = ((r_340) & (t_344));
t_346 = ((t_337) & (t_345));
if (t_346) != 0 {
let mut t_347: Arc<String>;
let mut t_348: Arc<String>;
let mut t_349: Arc<String>;
let mut t_350: Arc<String>;
let mut t_351: Arc<String>;
let mut t_352: Arc<String>;
let mut t_353: Arc<String>;
let mut t_354: Arc<String>;
let mut t_355: Arc<String>;
let mut t_356: Arc<String>;
t_347 = k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081();
t_348 = t_192.f_0.f_0;
t_349 = k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb();
t_350 = t_198.f_0.f_0;
t_351 = __nm_cat(t_349, &*{t_350});
t_352 = __nm_cat(t_348, &*{t_351});
t_353 = __nm_cat(t_347, &*{t_352});
t_354 = k_strata_kernel_templates_problems_ca8fa7cd_u_k7b6f064f();
t_355 = __nm_cat(t_354, &*{v_310.f_0});
t_356 = __nm_cat(t_353, &*{t_355});
r_357 = { let mut __t = t_197; let __v = t_356; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_357 = t_197;
}
r_358 = r_357;
}
r_377 = r_358;
return r_377;
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_TemplateId, mut a3: Tstrata_types_TemplateId, mut a4: Tstd_Tuple2_c93ae201, mut a5: Arc<String>, mut a6: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut x_0: Tstrata_kernel_blocks_Analysis;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut r_65: Arc<Vec<Arc<String>>>;
let mut t_66: Arc<Vec<Arc<String>>>;
let mut t_68: u64;
let mut t_69: u64;
let mut t_77: Arc<Vec<Arc<String>>>;
let mut t_79: u64;
let mut t_80: u64;
x_0 = k_strata_kernel_blocks_analyse_7967b7b1(a5);
t_1 = k_std_set_elements_d9bfcab4(x_0.f_1);
t_2 = k_strata_kernel_templates_line_problem_416253c7(a4.f_1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_65 = k_strata_kernel_templates_template_problem_e0a49b13_u_o0(a3, a2.clone(), a1.clone(), a6);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_29: Arc<String>;
v_29 = __f0;
r_65 = k_strata_kernel_templates_template_problem_e0a49b13_u_o1(a3, a2.clone(), a1.clone(), a6, v_29, a4);
}
_ => {
__nm_trap();
}
}
}
t_66 = r_65;
t_68 = 0u64;
t_69 = (x_0.f_0.len() as u64);
'l_L_70: loop {
__nm_tick("strata.kernel.templates.template_problems");
let mut t_67: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = x_0.f_0[__nm_ix(t_68)].clone();
t_71 = k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14();
t_72 = __nm_cat(t_71, &*{a2.f_0.clone()});
t_73 = __nm_cat(a1.clone(), &*{t_72});
t_74 = k_strata_kernel_templates_template_problem_e0a49b13_u_kcef139eb();
t_75 = __nm_cat(t_74, &*{t_67});
t_76 = __nm_cat(t_73, &*{t_75});
{ let __v = t_76; __nm_push("strata.kernel.templates.template_problems", &mut t_66, __v); }
t_68 = (t_68).wrapping_add(1u64);
}
t_77 = t_66;
t_79 = 0u64;
t_80 = (t_1.len() as u64);
'l_L_81: loop {
__nm_tick("strata.kernel.templates.template_problems");
let mut t_78: Arc<String>;
let mut r_84: u8;
let mut t_85: u8;
let mut r_94: Arc<Vec<Arc<String>>>;
if ((((t_79) >= (t_80)) as u8)) != 0 {
break 'l_L_81;
} else {
}
t_78 = t_1[__nm_ix(t_79)].clone();
{ let __nm_s = a0.f_18.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b7b7d024::C0 => {
r_84 = 0u8;
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
let mut v_82: Tstd_Map_19a9c94d;
let mut t_83: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
v_82 = __f0.clone();
t_83 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_84 = k_std_map_has_e04d1dcc_u(t_83, v_82, t_78.clone());
}
_ => {
__nm_trap();
}
}
}
t_85 = ((r_84) ^ (1u8));
if (t_85) != 0 {
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
t_86 = k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14();
t_87 = __nm_cat(t_86, &*{a2.f_0.clone()});
t_88 = __nm_cat(a1.clone(), &*{t_87});
t_89 = k_strata_kernel_templates_template_problem_e0a49b13_u_kd9d3c593();
t_90 = k_strata_kernel_templates_template_problem_e0a49b13_u_ka4fcc78d();
t_91 = __nm_cat(t_78, &*{t_90});
t_92 = __nm_cat(t_89, &*{t_91});
t_93 = __nm_cat(t_88, &*{t_92});
r_94 = { let mut __t = t_77; let __v = t_93; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_94 = t_77;
}
t_77 = r_94;
t_79 = (t_79).wrapping_add(1u64);
}
return t_77;
}

fn k_strata_kernel_templates_template_problem_e0a49b13_u_k1e979fe8__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_k1e979fe8() -> Arc<String> { __nm_konst(8573100545199821740u64, "k_strata_kernel_templates_template_problem_e0a49b13_u_k1e979fe8", k_strata_kernel_templates_template_problem_e0a49b13_u_k1e979fe8__nm_init) }

fn k_strata_kernel_templates_template_problem_e0a49b13_u_k5247bac0__nm_init() -> Arc<String> {
return Arc::new(String::from(": the "));
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_k5247bac0() -> Arc<String> { __nm_konst(18352944686841301984u64, "k_strata_kernel_templates_template_problem_e0a49b13_u_k5247bac0", k_strata_kernel_templates_template_problem_e0a49b13_u_k5247bac0__nm_init) }

fn k_strata_kernel_templates_template_problem_e0a49b13_u_k59196bf8__nm_init() -> Arc<String> {
return Arc::new(String::from(": is stored under another id, "));
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_k59196bf8() -> Arc<String> { __nm_konst(2528632934866145018u64, "k_strata_kernel_templates_template_problem_e0a49b13_u_k59196bf8", k_strata_kernel_templates_template_problem_e0a49b13_u_k59196bf8__nm_init) }

fn k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14__nm_init() -> Arc<String> {
return Arc::new(String::from(" template "));
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14() -> Arc<String> { __nm_konst(14540407481279769460u64, "k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14", k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14__nm_init) }

fn k_strata_kernel_templates_template_problem_e0a49b13_u_ka0ac3956__nm_init() -> Arc<String> {
return Arc::new(String::from(": the id is lower-case letters, digits and underscores, beginning with a letter"));
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_ka0ac3956() -> Arc<String> { __nm_konst(15077215817711039638u64, "k_strata_kernel_templates_template_problem_e0a49b13_u_ka0ac3956", k_strata_kernel_templates_template_problem_e0a49b13_u_ka0ac3956__nm_init) }

fn k_strata_kernel_templates_template_problem_e0a49b13_u_ka4fcc78d__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the tenant does not define"));
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_ka4fcc78d() -> Arc<String> { __nm_konst(10047070336690684134u64, "k_strata_kernel_templates_template_problem_e0a49b13_u_ka4fcc78d", k_strata_kernel_templates_template_problem_e0a49b13_u_ka4fcc78d__nm_init) }

fn k_strata_kernel_templates_template_problem_e0a49b13_u_kcef139eb__nm_init() -> Arc<String> {
return Arc::new(String::from(": the body "));
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_kcef139eb() -> Arc<String> { __nm_konst(15430602505756929648u64, "k_strata_kernel_templates_template_problem_e0a49b13_u_kcef139eb", k_strata_kernel_templates_template_problem_e0a49b13_u_kcef139eb__nm_init) }

fn k_strata_kernel_templates_template_problem_e0a49b13_u_kd9d3c593__nm_init() -> Arc<String> {
return Arc::new(String::from(": the body places the token "));
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_kd9d3c593() -> Arc<String> { __nm_konst(12031190952541214350u64, "k_strata_kernel_templates_template_problem_e0a49b13_u_kd9d3c593", k_strata_kernel_templates_template_problem_e0a49b13_u_kd9d3c593__nm_init) }

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_o0(mut a3: Tstrata_types_TemplateId, mut a2: Tstrata_types_TemplateId, mut a1: Arc<String>, mut a6: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_3: u8;
let mut t_4: u8;
let mut r_28: Arc<Vec<Arc<String>>>;
let mut r_65: Arc<Vec<Arc<String>>>;
t_3 = k_strata_kernel_templates_is_name_127d28c7(a3.f_0.clone());
t_4 = ((t_3) ^ (1u8));
if (t_4) != 0 {
let mut t_5: u8;
let mut t_6: u8;
let mut r_13: Arc<Vec<Arc<String>>>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
t_5 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_6 = ((t_5) ^ (1u8));
if (t_6) != 0 {
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
t_7 = k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14();
t_8 = __nm_cat(t_7, &*{a2.f_0.clone()});
t_9 = __nm_cat(a1.clone(), &*{t_8});
t_10 = k_strata_kernel_templates_template_problem_e0a49b13_u_k59196bf8();
t_11 = __nm_cat(t_10, &*{a3.f_0});
t_12 = __nm_cat(t_9, &*{t_11});
r_13 = { let mut __t = a6; let __v = t_12; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_13 = a6;
}
t_14 = k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14();
t_15 = __nm_cat(t_14, &*{a2.f_0});
t_16 = __nm_cat(a1, &*{t_15});
t_17 = k_strata_kernel_templates_template_problem_e0a49b13_u_ka0ac3956();
t_18 = __nm_cat(t_16, &*{t_17});
r_28 = { let mut __t = r_13; let __v = t_18; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
let mut t_19: u8;
let mut t_20: u8;
let mut r_27: Arc<Vec<Arc<String>>>;
t_19 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_20 = ((t_19) ^ (1u8));
if (t_20) != 0 {
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
t_21 = k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14();
t_22 = __nm_cat(t_21, &*{a2.f_0});
t_23 = __nm_cat(a1, &*{t_22});
t_24 = k_strata_kernel_templates_template_problem_e0a49b13_u_k59196bf8();
t_25 = __nm_cat(t_24, &*{a3.f_0});
t_26 = __nm_cat(t_23, &*{t_25});
r_27 = { let mut __t = a6; let __v = t_26; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_27 = a6;
}
r_28 = r_27;
}
r_65 = r_28;
return r_65;
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_o1(mut a3: Tstrata_types_TemplateId, mut a2: Tstrata_types_TemplateId, mut a1: Arc<String>, mut a6: Arc<Vec<Arc<String>>>, mut v_29: Arc<String>, mut a4: Tstd_Tuple2_c93ae201) -> Arc<Vec<Arc<String>>> {
let mut t_30: u8;
let mut t_31: u8;
let mut r_55: Arc<Vec<Arc<String>>>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut r_65: Arc<Vec<Arc<String>>>;
t_30 = k_strata_kernel_templates_is_name_127d28c7(a3.f_0.clone());
t_31 = ((t_30) ^ (1u8));
if (t_31) != 0 {
let mut t_32: u8;
let mut t_33: u8;
let mut r_40: Arc<Vec<Arc<String>>>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
t_32 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_33 = ((t_32) ^ (1u8));
if (t_33) != 0 {
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
t_34 = k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14();
t_35 = __nm_cat(t_34, &*{a2.f_0.clone()});
t_36 = __nm_cat(a1.clone(), &*{t_35});
t_37 = k_strata_kernel_templates_template_problem_e0a49b13_u_k59196bf8();
t_38 = __nm_cat(t_37, &*{a3.f_0});
t_39 = __nm_cat(t_36, &*{t_38});
r_40 = { let mut __t = a6; let __v = t_39; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_40 = a6;
}
t_41 = k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14();
t_42 = __nm_cat(t_41, &*{a2.f_0.clone()});
t_43 = __nm_cat(a1.clone(), &*{t_42});
t_44 = k_strata_kernel_templates_template_problem_e0a49b13_u_ka0ac3956();
t_45 = __nm_cat(t_43, &*{t_44});
r_55 = { let mut __t = r_40; let __v = t_45; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
let mut t_46: u8;
let mut t_47: u8;
let mut r_54: Arc<Vec<Arc<String>>>;
t_46 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_47 = ((t_46) ^ (1u8));
if (t_47) != 0 {
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
t_48 = k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14();
t_49 = __nm_cat(t_48, &*{a2.f_0.clone()});
t_50 = __nm_cat(a1.clone(), &*{t_49});
t_51 = k_strata_kernel_templates_template_problem_e0a49b13_u_k59196bf8();
t_52 = __nm_cat(t_51, &*{a3.f_0});
t_53 = __nm_cat(t_50, &*{t_52});
r_54 = { let mut __t = a6; let __v = t_53; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_54 = a6;
}
r_55 = r_54;
}
t_56 = k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14();
t_57 = __nm_cat(t_56, &*{a2.f_0});
t_58 = __nm_cat(a1, &*{t_57});
t_59 = k_strata_kernel_templates_template_problem_e0a49b13_u_k5247bac0();
t_60 = k_strata_kernel_templates_template_problem_e0a49b13_u_k1e979fe8();
t_61 = __nm_cat(t_60, &*{v_29});
t_62 = __nm_cat(a4.f_0, &*{t_61});
t_63 = __nm_cat(t_59, &*{t_62});
t_64 = __nm_cat(t_58, &*{t_63});
r_65 = { let mut __t = r_55; let __v = t_64; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
return r_65;
}

fn k_strata_kernel_transition_plan_migration_8c767184_u_k5bbc3958__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_k5bbc3958() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(14778813949744052294u64, "k_strata_kernel_transition_plan_migration_8c767184_u_k5bbc3958", k_strata_kernel_transition_plan_migration_8c767184_u_k5bbc3958__nm_init) }

fn k_strata_kernel_transition_plan_migration_8c767184_u_k70a3d6e7__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_k70a3d6e7() -> Arc<Vec<Arc<String>>> { __nm_konst(13469386344965613014u64, "k_strata_kernel_transition_plan_migration_8c767184_u_k70a3d6e7", k_strata_kernel_transition_plan_migration_8c767184_u_k70a3d6e7__nm_init) }

