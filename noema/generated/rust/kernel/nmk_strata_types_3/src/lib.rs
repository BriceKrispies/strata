#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_strata_kernel_json::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;

#[derive(Clone)]
pub struct Tstd_Map_5d3037b4 {
pub f_0: Arc<Vec<Tstd_Tuple2_cd5cfc42>>,
}

impl Tstd_Map_5d3037b4 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_5d3037b4 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Map_b1363a86 {
pub f_0: Arc<Vec<Tstd_Tuple2_b29f2922>>,
}

impl Tstd_Map_b1363a86 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_b1363a86 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_15e9a4e0 {
C0,
C1(Tstrata_types_UiPresentation),
}
#[derive(Clone)]
pub struct Tstd_Option_15e9a4e0 { pub v: Arc<__nm_Tstd_Option_15e9a4e0> }

impl Tstd_Option_15e9a4e0 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_cd5cfc42 {
pub f_0: Tstrata_types_TenantId,
pub f_1: Tstrata_types_TenantState,
}

impl Tstd_Tuple2_cd5cfc42 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_cd5cfc42 { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } } } }
}

pub fn k_std_Map_eq_9fcea270_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut a1: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>, mut a2: Tstd_Map_37b1562c, mut a3: Tstd_Map_37b1562c) -> u8 {
let mut t_0: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> u8>>>;
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> u8>>;
t_0 = k_std_Tuple2_eq_89e34995(a0);
t_1 = (&*(t_0))(a1);
return k_std_eq_array_ed58c948_u(t_1, a2.f_0, a3.f_0);
}

pub fn k_std_Option_eq_21f47bbb_u(mut a0: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>, mut a1: Tstd_Option_bf1896d2, mut a2: Tstd_Option_bf1896d2) -> u8 {
let mut r_1: Big;
let mut x_2: Big;
let mut r_4: Big;
let mut x_5: Big;
let mut t_6: u8;
let mut r_12: u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_bf1896d2::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_bf1896d2::C1(__f0) => {
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_bf1896d2::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_bf1896d2::C1(__f0) => {
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
let mut r_11: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bf1896d2::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_bf1896d2::C1(__f0) => {
let mut v_7: Tstrata_types_SummaryGroup;
let mut r_10: u8;
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bf1896d2::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_bf1896d2::C1(__f0) => {
let mut v_8: Tstrata_types_SummaryGroup;
let mut t_9: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>;
v_8 = __f0;
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_std_Tuple2_eq_89e34995(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> u8>> { k_std_Tuple2_eq_89e34995_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> u8>>>) };
}

pub fn k_std_Tuple2_eq_89e34995_l_0(mut cp_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> u8>> {
return { let __c0 = cp_12; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_2dbfe524| -> Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> u8> { k_std_Tuple2_eq_89e34995_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> u8>>) };
}

pub fn k_std_Tuple2_eq_89e34995_l_1(mut cp_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut cp_11: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>, mut a0: Tstd_Tuple2_2dbfe524) -> Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> u8> {
return { let __c0 = a0; let __c1 = cp_10; let __c2 = cp_11; (Arc::new(move |_a0: Tstd_Tuple2_2dbfe524| -> u8 { k_std_Tuple2_eq_89e34995_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> u8>) };
}

pub fn k_std_Tuple2_eq_89e34995_l_2(mut cp_3: Tstd_Tuple2_2dbfe524, mut cp_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>, mut cp_7: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>, mut a0: Tstd_Tuple2_2dbfe524) -> u8 {
let mut t_5: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_6: u8;
let mut r_9: u8;
t_5 = (&*(cp_4))(cp_3.f_0);
t_6 = (&*(t_5))(a0.f_0);
if (t_6) != 0 {
let mut t_8: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>;
t_8 = (&*(cp_7))(cp_3.f_1);
r_9 = (&*(t_8))(a0.f_1);
} else {
r_9 = 0u8;
}
return r_9;
}

pub fn k_std_array_bsearch_a0dc4cf8_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId>, mut a2: Arc<Vec<Tstd_Tuple2_b29f2922>>, mut a3: Tstrata_types_ObjectTypeId) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_146af2cf_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_df4e5c2e_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_cd5cfc42) -> Tstrata_types_TenantId>, mut a2: Arc<Vec<Tstd_Tuple2_cd5cfc42>>, mut a3: Tstrata_types_TenantId) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_4755f8ab_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_146af2cf_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId>, mut a2: Arc<Vec<Tstd_Tuple2_b29f2922>>, mut a3: Tstrata_types_ObjectTypeId, mut a4: Big, mut a5: Big) -> Big {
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
let mut t_7: Tstd_Tuple2_b29f2922;
let mut t_8: Tstrata_types_ObjectTypeId;
let mut t_9: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>;
let mut t_10: Tstd_Ordering;
let mut r_13: Big;
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_b29f2922>>;
let mut tcp_a3: Tstrata_types_ObjectTypeId;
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

pub fn k_std_array_bsearch_go_4755f8ab_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_cd5cfc42) -> Tstrata_types_TenantId>, mut a2: Arc<Vec<Tstd_Tuple2_cd5cfc42>>, mut a3: Tstrata_types_TenantId, mut a4: Big, mut a5: Big) -> Big {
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
let mut t_7: Tstd_Tuple2_cd5cfc42;
let mut t_8: Tstrata_types_TenantId;
let mut t_9: Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>;
let mut t_10: Tstd_Ordering;
let mut r_13: Big;
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_cd5cfc42) -> Tstrata_types_TenantId>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_cd5cfc42>>;
let mut tcp_a3: Tstrata_types_TenantId;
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

pub fn k_std_array_concat_9dd95094_u(mut a0: Arc<Vec<Tstd_Tuple2_b29f2922>>, mut a1: Arc<Vec<Tstd_Tuple2_b29f2922>>) -> Arc<Vec<Tstd_Tuple2_b29f2922>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_b29f2922>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: Tstd_Tuple2_b29f2922;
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

pub fn k_std_array_insert_at_0ea19471_u(mut a0: Arc<Vec<Tstd_Tuple2_b29f2922>>, mut a1: Big, mut a2: Tstd_Tuple2_b29f2922) -> Arc<Vec<Tstd_Tuple2_b29f2922>> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Tstd_Tuple2_b29f2922>>;
let mut t_3: Arc<Vec<Tstd_Tuple2_b29f2922>>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Arc<Vec<Tstd_Tuple2_b29f2922>>;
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
return k_std_array_concat_9dd95094_u(t_3, t_7);
}

pub fn k_std_eq_array_ed58c948_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> u8>>, mut a1: Arc<Vec<Tstd_Tuple2_2dbfe524>>, mut a2: Arc<Vec<Tstd_Tuple2_2dbfe524>>) -> u8 {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_16: u8;
t_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
let mut t_3: Big;
let mut t_4: Tstd_Tuple2_1cc43dc5;
let mut t_5: Tstd_Tuple2_1cc43dc5;
let mut t_7: u64;
let mut t_8: u64;
t_3 = Big::S(0i64);
t_4 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("std.eq.array");
let mut t_6: Tstd_Tuple2_2dbfe524;
let mut r_13: u8;
let mut t_14: Big;
let mut t_15: Big;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
if (t_5.f_0) != 0 {
let mut t_10: Arc<dyn Fn(Tstd_Tuple2_2dbfe524) -> u8>;
let mut t_11: Big;
let mut t_12: Tstd_Tuple2_2dbfe524;
t_10 = (&*(a0.clone()))(t_6);
t_11 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_5.f_1.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_5.f_1.clone())))) != 0 {
__nm_fail("std.eq.array", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_12 = a2[__nm_ix(((__nm_btos(t_5.f_1.clone())) as u64))].clone();
r_13 = (&*(t_10))(t_12);
} else {
r_13 = 0u8;
}
t_14 = Big::S(1i64);
t_15 = __nm_badd(t_5.f_1, t_14);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_13, f_1: t_15 };
t_7 = (t_7).wrapping_add(1u64);
}
r_16 = t_5.f_0;
} else {
r_16 = 0u8;
}
return r_16;
}

pub fn k_std_fst_28c398cd(mut a0: Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId {
return a0.f_0;
}

pub fn k_std_fst_de2480f6(mut a0: Tstd_Tuple2_cd5cfc42) -> Tstrata_types_TenantId {
return a0.f_0;
}

fn k_std_map_empty_6bcee23c__nm_init() -> Tstd_Map_b1363a86 {
return k_std_map_empty_6bcee23c_ka603facd();
}

pub fn k_std_map_empty_6bcee23c() -> Tstd_Map_b1363a86 { __nm_konst(6732587319491292006u64, "k_std_map_empty_6bcee23c", k_std_map_empty_6bcee23c__nm_init) }

fn k_std_map_empty_6bcee23c_ka603facd__nm_init() -> Tstd_Map_b1363a86 {
let mut t_0: Arc<Vec<Tstd_Tuple2_b29f2922>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_b29f2922>::new());
return Tstd_Map_b1363a86 { f_0: t_0 };
}

pub fn k_std_map_empty_6bcee23c_ka603facd() -> Tstd_Map_b1363a86 { __nm_konst(10464605822876251267u64, "k_std_map_empty_6bcee23c_ka603facd", k_std_map_empty_6bcee23c_ka603facd__nm_init) }

pub fn k_std_map_entries_14fe859f(mut a0: Tstd_Map_b1363a86) -> Arc<Vec<Tstd_Tuple2_b29f2922>> {
return a0.f_0;
}

pub fn k_std_map_entries_304afdd2(mut a0: Tstd_Map_5d3037b4) -> Arc<Vec<Tstd_Tuple2_cd5cfc42>> {
return a0.f_0;
}

pub fn k_std_map_get_ed2bccf9_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>, mut a1: Tstd_Map_5d3037b4, mut a2: Tstrata_types_TenantId) -> Tstd_Option_6085bea9 {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_6: Tstd_Option_6085bea9;
x_0 = k_std_map_search_51ba3388_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
let mut t_3: Arc<Vec<Tstd_Tuple2_cd5cfc42>>;
let mut t_4: Big;
let mut t_5: Tstd_Tuple2_cd5cfc42;
t_3 = k_std_map_entries_304afdd2(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_ed2bccf9_u_ke59dd601();
}
return r_6;
}

fn k_std_map_get_ed2bccf9_u_ke59dd601__nm_init() -> Tstd_Option_6085bea9 {
return Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C0) };
}

pub fn k_std_map_get_ed2bccf9_u_ke59dd601() -> Tstd_Option_6085bea9 { __nm_konst(11440892767040138333u64, "k_std_map_get_ed2bccf9_u_ke59dd601", k_std_map_get_ed2bccf9_u_ke59dd601__nm_init) }

pub fn k_std_map_get_or_34316e41_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a1: Tstd_Map_b1363a86, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstd_Set_9f8c6afd) -> Tstd_Set_9f8c6afd {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_6: Tstd_Set_9f8c6afd;
x_0 = k_std_map_search_20b87fb3_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
let mut t_3: Arc<Vec<Tstd_Tuple2_b29f2922>>;
let mut t_4: Big;
let mut t_5: Tstd_Tuple2_b29f2922;
t_3 = k_std_map_entries_14fe859f(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get_or", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = t_5.f_1;
} else {
r_6 = a3;
}
return r_6;
}

pub fn k_std_map_insert_85145a77_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a1: Tstd_Map_b1363a86, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstd_Set_9f8c6afd) -> Tstd_Map_b1363a86 {
let mut x_0: Arc<Vec<Tstd_Tuple2_b29f2922>>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_10: Arc<Vec<Tstd_Tuple2_b29f2922>>;
x_0 = k_std_map_entries_14fe859f(a1.clone());
x_1 = k_std_map_search_20b87fb3_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
let mut t_4: Tstd_Tuple2_b29f2922;
let mut t_5: Big;
t_4 = Tstd_Tuple2_b29f2922 { f_0: a2, f_1: a3 };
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
let mut t_9: Tstd_Tuple2_b29f2922;
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_b29f2922 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_0ea19471_u(x_0, t_8, t_9);
}
return Tstd_Map_b1363a86 { f_0: r_10 };
}

pub fn k_std_map_search_20b87fb3_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a1: Tstd_Map_b1363a86, mut a2: Tstrata_types_ObjectTypeId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId>;
let mut t_1: Arc<Vec<Tstd_Tuple2_b29f2922>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_b29f2922| -> Tstrata_types_ObjectTypeId { k_std_fst_28c398cd(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId>) };
t_1 = k_std_map_entries_14fe859f(a1);
return k_std_array_bsearch_a0dc4cf8_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_51ba3388_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>, mut a1: Tstd_Map_5d3037b4, mut a2: Tstrata_types_TenantId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_cd5cfc42) -> Tstrata_types_TenantId>;
let mut t_1: Arc<Vec<Tstd_Tuple2_cd5cfc42>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_cd5cfc42| -> Tstrata_types_TenantId { k_std_fst_de2480f6(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_cd5cfc42) -> Tstrata_types_TenantId>) };
t_1 = k_std_map_entries_304afdd2(a1);
return k_std_array_bsearch_df4e5c2e_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_size_cea9dac4(mut a0: Tstd_Map_37b1562c) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_2dbfe524>>;
t_0 = k_std_map_entries_51111d9c(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_values_42310500(mut a0: Tstd_Map_19a9c94d) -> Arc<Vec<Tstrata_types_TokenDecl>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_f132b38e>>;
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_f132b38e) -> Tstrata_types_TokenDecl>;
let mut t_2: Arc<Vec<Tstrata_types_TokenDecl>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_map_entries_b3d51411(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_f132b38e| -> Tstrata_types_TokenDecl { k_std_snd_28f066bf(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_f132b38e) -> Tstrata_types_TokenDecl>) };
t_2 = Arc::new(Vec::<Tstrata_types_TokenDecl>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.values");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.values", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_snd_28f066bf(mut a0: Tstd_Tuple2_f132b38e) -> Tstrata_types_TokenDecl {
return a0.f_1;
}

pub fn k_strata_kernel_json_array_0bc4c523_u(mut a0: Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_types_ScopedRole>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>>;
let mut t_1: u64;
let mut t_2: u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_array_1531dde8(mut a0: Arc<dyn Fn(Tstrata_types_Permission) -> Tstrata_types_Json>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Permission>>) -> Tstrata_types_Json> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Permission>>| -> Tstrata_types_Json { k_strata_kernel_json_array_1531dde8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Permission>>) -> Tstrata_types_Json>) };
}

pub fn k_strata_kernel_json_array_1531dde8_l_0(mut cp_1: Arc<dyn Fn(Tstrata_types_Permission) -> Tstrata_types_Json>, mut a0: Arc<Vec<Tstrata_types_Permission>>) -> Tstrata_types_Json {
let mut t_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: u64;
let mut t_4: u64;
t_2 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(cp_1.clone()))(a0[__nm_ix(t_3)].clone()); __nm_push("strata.kernel.json.array", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_2)) };
}

pub fn k_strata_kernel_json_array_1b77d195_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerBucket) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_types_LedgerBucket>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>>;
let mut t_1: u64;
let mut t_2: u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_array_2469ccc9_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_types_LedgerLimit>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>>;
let mut t_1: u64;
let mut t_2: u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_array_3bc20e29_u(mut a0: Arc<dyn Fn(Tstrata_types_SummaryCount) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_types_SummaryCount>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>>;
let mut t_1: u64;
let mut t_2: u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_array_496eba6b_u(mut a0: Arc<dyn Fn(Tstrata_types_UiOption) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_types_UiOption>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>>;
let mut t_1: u64;
let mut t_2: u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_array_4a1571ed_u(mut a0: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_types_AggregateDef>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>>;
let mut t_1: u64;
let mut t_2: u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_array_592effdc_u(mut a0: Arc<dyn Fn(Tstrata_types_UiField) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_types_UiField>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>>;
let mut t_1: u64;
let mut t_2: u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_array_65029e43(mut a0: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_Json>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_types_Json> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_LedgerEntry>>| -> Tstrata_types_Json { k_strata_kernel_json_array_65029e43_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_types_Json>) };
}

pub fn k_strata_kernel_json_array_65029e43_l_0(mut cp_1: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_Json>, mut a0: Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_types_Json {
let mut t_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: u64;
let mut t_4: u64;
t_2 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(cp_1.clone()))(a0[__nm_ix(t_3)].clone()); __nm_push("strata.kernel.json.array", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_2)) };
}

pub fn k_strata_kernel_json_array_881dceff_u(mut a0: Arc<dyn Fn(Tstrata_types_OrderKey) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_types_OrderKey>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>>;
let mut t_1: u64;
let mut t_2: u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_array_8f9fb9c4_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_types_FieldId>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>>;
let mut t_1: u64;
let mut t_2: u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_array_9f8c296a_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_types_WorkflowTransition>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>>;
let mut t_1: u64;
let mut t_2: u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_array_b42372ea_u(mut a0: Arc<dyn Fn(Tstrata_types_EntityRef) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_types_EntityRef>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>>;
let mut t_1: u64;
let mut t_2: u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_array_d5c5f0b0_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPeriodTotal) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_types_LedgerPeriodTotal>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>>;
let mut t_1: u64;
let mut t_2: u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_kernel_json_option_08851ab2_u(mut a0: Arc<dyn Fn(u32) -> Tstrata_types_Json>, mut a1: Tstd_Option_e029f5cd) -> Tstrata_types_Json {
let mut r_1: Tstrata_types_Json;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_1 = k_strata_kernel_json_option_08851ab2_u_kd4ec92ac();
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_0: u32;
v_0 = __f0;
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_json_option_08851ab2_u_kd4ec92ac__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_kernel_json_option_08851ab2_u_kd4ec92ac() -> Tstrata_types_Json { __nm_konst(2792556543850940315u64, "k_strata_kernel_json_option_08851ab2_u_kd4ec92ac", k_strata_kernel_json_option_08851ab2_u_kd4ec92ac__nm_init) }

pub fn k_strata_kernel_json_option_a17bb4f0_u(mut a0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>, mut a1: Tstd_Option_1e1b3699) -> Tstrata_types_Json {
let mut r_1: Tstrata_types_Json;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_1 = k_strata_kernel_json_option_a17bb4f0_u_kc90e275e();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_0: Tstrata_types_PrincipalId;
v_0 = __f0;
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_json_option_a17bb4f0_u_kc90e275e__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_kernel_json_option_a17bb4f0_u_kc90e275e() -> Tstrata_types_Json { __nm_konst(9359931162828241173u64, "k_strata_kernel_json_option_a17bb4f0_u_kc90e275e", k_strata_kernel_json_option_a17bb4f0_u_kc90e275e__nm_init) }

pub fn k_strata_kernel_json_option_e916e3b3_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantState) -> Tstrata_types_Json>, mut a1: Tstd_Option_6085bea9) -> Tstrata_types_Json {
let mut r_1: Tstrata_types_Json;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_1 = k_strata_kernel_json_option_e916e3b3_u_kaf73030a();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_0: Tstrata_types_TenantState;
v_0 = __f0;
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_json_option_e916e3b3_u_kaf73030a__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_kernel_json_option_e916e3b3_u_kaf73030a() -> Tstrata_types_Json { __nm_konst(3294652455705538053u64, "k_strata_kernel_json_option_e916e3b3_u_kaf73030a", k_strata_kernel_json_option_e916e3b3_u_kaf73030a__nm_init) }

pub fn k_strata_kernel_json_set_1109a5ec_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstrata_types_Json>, mut a1: Tstd_Set_be3942e6) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_SettingLevel>>;
let mut t_1: Arc<Vec<Tstrata_types_Json>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = k_std_set_elements_f70c683a(a1);
t_1 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_2 = 0u64;
t_3 = (t_0.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.json.set");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
{ let __v = (&*(a0.clone()))(t_0[__nm_ix(t_2)].clone()); __nm_push("strata.kernel.json.set", &mut t_1, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_1)) };
}

pub fn k_strata_kernel_json_set_45e06ab7_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstrata_types_Json>, mut a1: Tstd_Set_ce3f58bf) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_ObjectAction>>;
let mut t_1: Arc<Vec<Tstrata_types_Json>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = k_std_set_elements_1cbeed7f(a1);
t_1 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_2 = 0u64;
t_3 = (t_0.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.json.set");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
{ let __v = (&*(a0.clone()))(t_0[__nm_ix(t_2)].clone()); __nm_push("strata.kernel.json.set", &mut t_1, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_1)) };
}

pub fn k_strata_kernel_json_set_c76955f2_u(mut a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>, mut a1: Tstd_Set_284063f7) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Tstrata_types_Json>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = k_std_set_elements_d9bfcab4(a1);
t_1 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_2 = 0u64;
t_3 = (t_0.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.json.set");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
{ let __v = (&*(a0.clone()))(t_0[__nm_ix(t_2)].clone()); __nm_push("strata.kernel.json.set", &mut t_1, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_1)) };
}

pub fn k_strata_kernel_json_set_d0aadafa_u(mut a0: Arc<dyn Fn(Tstrata_types_Action) -> Tstrata_types_Json>, mut a1: Tstd_Set_52c34521) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Action>>;
let mut t_1: Arc<Vec<Tstrata_types_Json>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = k_std_set_elements_39aac489(a1);
t_1 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_2 = 0u64;
t_3 = (t_0.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.json.set");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
{ let __v = (&*(a0.clone()))(t_0[__nm_ix(t_2)].clone()); __nm_push("strata.kernel.json.set", &mut t_1, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_1)) };
}

pub fn k_strata_types_TenantId_cmp_d2fee46c(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantId| -> Tstd_Ordering { k_strata_types_TenantId_cmp_d2fee46c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>) };
}

fn k_strata_types_TenantId_cmp_d2fee46c_k7ea48680__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_types_TenantId_cmp_d2fee46c_k7ea48680() -> Tstd_Ordering { __nm_konst(4532026625655888773u64, "k_strata_types_TenantId_cmp_d2fee46c_k7ea48680", k_strata_types_TenantId_cmp_d2fee46c_k7ea48680__nm_init) }

fn k_strata_types_TenantId_cmp_d2fee46c_ke83b847c__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_types_TenantId_cmp_d2fee46c_ke83b847c() -> Tstd_Ordering { __nm_konst(14083481425228420569u64, "k_strata_types_TenantId_cmp_d2fee46c_ke83b847c", k_strata_types_TenantId_cmp_d2fee46c_ke83b847c__nm_init) }

fn k_strata_types_TenantId_cmp_d2fee46c_kfb3c9882__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_types_TenantId_cmp_d2fee46c_kfb3c9882() -> Tstd_Ordering { __nm_konst(13523445539402139904u64, "k_strata_types_TenantId_cmp_d2fee46c_kfb3c9882", k_strata_types_TenantId_cmp_d2fee46c_kfb3c9882__nm_init) }

pub fn k_strata_types_TenantId_cmp_d2fee46c_l_0(mut cp_1: Tstrata_types_TenantId, mut a0: Tstrata_types_TenantId) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering;
let mut r_3: Tstd_Ordering;
t_2 = k_std_cmp_str_ffdd67d4_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_types_TenantId_cmp_d2fee46c_ke83b847c();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_TenantId_cmp_d2fee46c_kfb3c9882();
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_types_TenantId_cmp_d2fee46c_k7ea48680();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

