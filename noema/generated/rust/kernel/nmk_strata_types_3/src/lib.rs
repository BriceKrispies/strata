#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;

#[derive(Clone)]
pub struct Tstd_Tuple2_076e5d9b {
pub f_0: Tstrata_types_ObjectTypeId,
pub f_1: Arc<Vec<Tstrata_types_FieldId>>,
}

impl Tstd_Tuple2_076e5d9b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_076e5d9b { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_dd2f6112 {
C0(Tstrata_types_State),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_dd2f6112 { pub v: Arc<__nm_Tstrata_types_Result_dd2f6112> }

impl Tstrata_types_Result_dd2f6112 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_dd2f6112 { v: Arc::new(__nm_Tstrata_types_Result_dd2f6112::C0(Tstrata_types_State { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C0) }, f_2: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } })) } }
}

pub fn k_std_Option_eq_74413702_u(mut a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> u8>>, mut a1: Tstd_Option_9c2dd50d, mut a2: Tstd_Option_9c2dd50d) -> u8 {
let mut r_1: Big;
let mut x_2: Big;
let mut r_4: Big;
let mut x_5: Big;
let mut t_6: u8;
let mut r_12: u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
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
__nm_Tstd_Option_9c2dd50d::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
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
__nm_Tstd_Option_9c2dd50d::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
let mut v_7: Tstrata_types_RecordId;
let mut r_10: u8;
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
let mut v_8: Tstrata_types_RecordId;
let mut t_9: Arc<dyn Fn(Tstrata_types_RecordId) -> u8>;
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

pub fn k_std_Option_eq_c10bd7ed_u(mut a0: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<dyn Fn(Tstrata_types_IndexPosition) -> u8>>, mut a1: Tstd_Option_7793767e, mut a2: Tstd_Option_7793767e) -> u8 {
let mut r_1: Big;
let mut x_2: Big;
let mut r_4: Big;
let mut x_5: Big;
let mut t_6: u8;
let mut r_12: u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7793767e::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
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
__nm_Tstd_Option_7793767e::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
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
__nm_Tstd_Option_7793767e::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
let mut v_7: Tstrata_types_IndexPosition;
let mut r_10: u8;
v_7 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
let mut v_8: Tstrata_types_IndexPosition;
let mut t_9: Arc<dyn Fn(Tstrata_types_IndexPosition) -> u8>;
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

pub fn k_std_array_any_ccbab6d9_u(mut a0: Arc<dyn Fn(Tstrata_types_StateNeed) -> u8>, mut a1: Arc<Vec<Tstrata_types_StateNeed>>) -> u8 {
let mut t_0: u8;
let mut t_2: u64;
let mut t_3: u64;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
let mut t_1: Tstrata_types_StateNeed;
let mut r_5: u8;
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = 1u8;
} else {
r_5 = (&*(a0.clone()))(t_1);
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_bsearch_df4e5c2e_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_cd5cfc42) -> Tstrata_types_TenantId>, mut a2: Arc<Vec<Tstd_Tuple2_cd5cfc42>>, mut a3: Tstrata_types_TenantId) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_4755f8ab_u(a0, a1, a2, a3, t_0, t_1);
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
__nm_fail("std.map.get", &*{"array: out of bounds"});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(t_5.f_1)) };
} else {
r_6 = __nm_c7260486d3b578ad1();
}
return r_6;
}

pub fn k_std_map_search_51ba3388_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>, mut a1: Tstd_Map_5d3037b4, mut a2: Tstrata_types_TenantId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_cd5cfc42) -> Tstrata_types_TenantId>;
let mut t_1: Arc<Vec<Tstd_Tuple2_cd5cfc42>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_cd5cfc42| -> Tstrata_types_TenantId { k_std_fst_de2480f6(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_cd5cfc42) -> Tstrata_types_TenantId>) };
t_1 = k_std_map_entries_304afdd2(a1);
return k_std_array_bsearch_df4e5c2e_u(a0, t_0, t_1, a2);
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
r_1 = __nm_c7d9f479e4b67435e();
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

pub fn k_strata_kernel_json_option_a17bb4f0_u(mut a0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>, mut a1: Tstd_Option_1e1b3699) -> Tstrata_types_Json {
let mut r_1: Tstrata_types_Json;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_1 = __nm_c7d9f479e4b67435e();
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

pub fn k_strata_kernel_json_option_e916e3b3_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantState) -> Tstrata_types_Json>, mut a1: Tstd_Option_6085bea9) -> Tstrata_types_Json {
let mut r_1: Tstrata_types_Json;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_1 = __nm_c7d9f479e4b67435e();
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

pub fn k_strata_types_IndexBound_eq_5dea31f5_u(mut a0: Tstrata_types_IndexBound, mut a1: Tstrata_types_IndexBound) -> u8 {
let mut t_0: u8;
let mut r_1: u8;
t_0 = k_strata_types_Value_eq_f48447d0_u(a0.f_0, a1.f_0);
if (t_0) != 0 {
r_1 = k_std_eq_bool_1051e979_u(a0.f_1, a1.f_1);
} else {
r_1 = 0u8;
}
return r_1;
}

pub fn k_strata_types_IndexPosition_eq_0067135f(mut a0: Tstrata_types_IndexPosition) -> Arc<dyn Fn(Tstrata_types_IndexPosition) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> u8 { k_strata_types_IndexPosition_eq_0067135f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> u8>) };
}

pub fn k_strata_types_IndexPosition_eq_0067135f_l_0(mut cp_1: Tstrata_types_IndexPosition, mut a0: Tstrata_types_IndexPosition) -> u8 {
let mut t_2: u8;
let mut r_3: u8;
t_2 = k_strata_types_Value_eq_f48447d0_u(cp_1.f_0, a0.f_0);
if (t_2) != 0 {
r_3 = k_strata_types_RecordId_eq_5262f089_u(cp_1.f_1, a0.f_1);
} else {
r_3 = 0u8;
}
return r_3;
}

pub fn k_strata_types_LedgerNeed_eq_446b6b52_u(mut a0: Tstrata_types_LedgerNeed, mut a1: Tstrata_types_LedgerNeed) -> u8 {
let mut r_19: Big;
let mut x_20: Big;
let mut r_40: Big;
let mut x_41: Big;
let mut t_42: u8;
let mut r_246: u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_LedgerNeed::C0(__f0) => {
r_19 = Big::S(0i64);
}
__nm_Tstrata_types_LedgerNeed::C1(__f0, __f1) => {
r_19 = Big::S(1i64);
}
__nm_Tstrata_types_LedgerNeed::C2(__f0, __f1, __f2) => {
r_19 = Big::S(2i64);
}
__nm_Tstrata_types_LedgerNeed::C3(__f0, __f1, __f2, __f3, __f4) => {
r_19 = Big::S(3i64);
}
__nm_Tstrata_types_LedgerNeed::C4(__f0) => {
r_19 = Big::S(4i64);
}
__nm_Tstrata_types_LedgerNeed::C5(__f0) => {
r_19 = Big::S(5i64);
}
__nm_Tstrata_types_LedgerNeed::C6(__f0, __f1, __f2) => {
r_19 = Big::S(6i64);
}
__nm_Tstrata_types_LedgerNeed::C7 => {
r_19 = Big::S(7i64);
}
__nm_Tstrata_types_LedgerNeed::C8(__f0, __f1, __f2) => {
r_19 = Big::S(8i64);
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_LedgerNeed::C0(__f0) => {
r_40 = Big::S(0i64);
}
__nm_Tstrata_types_LedgerNeed::C1(__f0, __f1) => {
r_40 = Big::S(1i64);
}
__nm_Tstrata_types_LedgerNeed::C2(__f0, __f1, __f2) => {
r_40 = Big::S(2i64);
}
__nm_Tstrata_types_LedgerNeed::C3(__f0, __f1, __f2, __f3, __f4) => {
r_40 = Big::S(3i64);
}
__nm_Tstrata_types_LedgerNeed::C4(__f0) => {
r_40 = Big::S(4i64);
}
__nm_Tstrata_types_LedgerNeed::C5(__f0) => {
r_40 = Big::S(5i64);
}
__nm_Tstrata_types_LedgerNeed::C6(__f0, __f1, __f2) => {
r_40 = Big::S(6i64);
}
__nm_Tstrata_types_LedgerNeed::C7 => {
r_40 = Big::S(7i64);
}
__nm_Tstrata_types_LedgerNeed::C8(__f0, __f1, __f2) => {
r_40 = Big::S(8i64);
}
_ => {
__nm_trap();
}
}
}
x_41 = r_40;
t_42 = __nm_beq(x_20, x_41);
if (t_42) != 0 {
let mut r_245: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerNeed::C0(__f0) => {
let mut v_43: Tstrata_types_LedgerAccountId;
let mut r_63: u8;
v_43 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerNeed::C0(__f0) => {
let mut v_44: Tstrata_types_LedgerAccountId;
v_44 = __f0;
r_63 = k_strata_types_LedgerAccountId_eq_9271b7db_u(v_43, v_44);
}
_ => {
r_63 = 0u8;
}
}
}
r_245 = r_63;
}
__nm_Tstrata_types_LedgerNeed::C1(__f0, __f1) => {
let mut v_64: Tstrata_types_LedgerAccountId;
let mut v_65: Arc<String>;
let mut r_87: u8;
v_64 = __f0;
v_65 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerNeed::C1(__f0, __f1) => {
let mut v_67: Tstrata_types_LedgerAccountId;
let mut v_68: Arc<String>;
let mut t_69: u8;
let mut r_70: u8;
v_67 = __f0;
v_68 = __f1;
t_69 = k_strata_types_LedgerAccountId_eq_9271b7db_u(v_64, v_67);
if (t_69) != 0 {
r_70 = k_std_eq_str_3d2bf7a2_u(v_65, v_68);
} else {
r_70 = 0u8;
}
r_87 = r_70;
}
_ => {
r_87 = 0u8;
}
}
}
r_245 = r_87;
}
__nm_Tstrata_types_LedgerNeed::C2(__f0, __f1, __f2) => {
let mut v_88: Tstrata_types_LedgerAccountId;
let mut v_89: Tstd_Option_dc91a3d8;
let mut v_90: u32;
let mut r_115: u8;
v_88 = __f0;
v_89 = __f1;
v_90 = __f2;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerNeed::C2(__f0, __f1, __f2) => {
let mut v_94: Tstrata_types_LedgerAccountId;
let mut v_95: Tstd_Option_dc91a3d8;
let mut v_96: u32;
let mut t_97: u8;
let mut r_101: u8;
v_94 = __f0;
v_95 = __f1;
v_96 = __f2;
t_97 = k_strata_types_LedgerAccountId_eq_9271b7db_u(v_88, v_94);
if (t_97) != 0 {
let mut t_98: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> u8>>;
let mut t_99: u8;
let mut r_100: u8;
t_98 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> u8> { k_std_eq_u64_3c6fe15f(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> u8>>) };
t_99 = k_std_Option_eq_9945b480_u(t_98, v_89, v_95);
if (t_99) != 0 {
r_100 = k_std_eq_u32_707facfb_u(v_90, v_96);
} else {
r_100 = 0u8;
}
r_101 = r_100;
} else {
r_101 = 0u8;
}
r_115 = r_101;
}
_ => {
r_115 = 0u8;
}
}
}
r_245 = r_115;
}
__nm_Tstrata_types_LedgerNeed::C3(__f0, __f1, __f2, __f3, __f4) => {
let mut v_116: Tstrata_types_LedgerUnit;
let mut v_117: Tstrata_types_LedgerScope;
let mut v_118: Tstrata_types_LedgerOrder;
let mut v_119: u32;
let mut v_120: u32;
let mut r_148: u8;
v_116 = __f0;
v_117 = __f1;
v_118 = __f2;
v_119 = __f3;
v_120 = __f4;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerNeed::C3(__f0, __f1, __f2, __f3, __f4) => {
let mut v_127: Tstrata_types_LedgerUnit;
let mut v_128: Tstrata_types_LedgerScope;
let mut v_129: Tstrata_types_LedgerOrder;
let mut v_130: u32;
let mut v_131: u32;
let mut t_132: u8;
let mut r_139: u8;
v_127 = __f0;
v_128 = __f1;
v_129 = __f2;
v_130 = __f3;
v_131 = __f4;
t_132 = k_strata_types_LedgerUnit_eq_f08e7539_u(v_116, v_127);
if (t_132) != 0 {
let mut t_133: u8;
let mut r_138: u8;
t_133 = k_strata_types_LedgerScope_eq_0e7e183a_u(v_117, v_128);
if (t_133) != 0 {
let mut t_134: u8;
let mut r_137: u8;
t_134 = k_strata_types_LedgerOrder_eq_d88a5f31_u(v_118, v_129);
if (t_134) != 0 {
let mut t_135: u8;
let mut r_136: u8;
t_135 = k_std_eq_u32_707facfb_u(v_119, v_130);
if (t_135) != 0 {
r_136 = k_std_eq_u32_707facfb_u(v_120, v_131);
} else {
r_136 = 0u8;
}
r_137 = r_136;
} else {
r_137 = 0u8;
}
r_138 = r_137;
} else {
r_138 = 0u8;
}
r_139 = r_138;
} else {
r_139 = 0u8;
}
r_148 = r_139;
}
_ => {
r_148 = 0u8;
}
}
}
r_245 = r_148;
}
__nm_Tstrata_types_LedgerNeed::C4(__f0) => {
let mut v_149: Tstrata_types_LedgerUnit;
let mut r_169: u8;
v_149 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerNeed::C4(__f0) => {
let mut v_161: Tstrata_types_LedgerUnit;
v_161 = __f0;
r_169 = k_strata_types_LedgerUnit_eq_f08e7539_u(v_149, v_161);
}
_ => {
r_169 = 0u8;
}
}
}
r_245 = r_169;
}
__nm_Tstrata_types_LedgerNeed::C5(__f0) => {
let mut v_170: Tstrata_types_LedgerPoolName;
let mut r_190: u8;
v_170 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerNeed::C5(__f0) => {
let mut v_183: Tstrata_types_LedgerPoolName;
v_183 = __f0;
r_190 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(v_170, v_183);
}
_ => {
r_190 = 0u8;
}
}
}
r_245 = r_190;
}
__nm_Tstrata_types_LedgerNeed::C6(__f0, __f1, __f2) => {
let mut v_191: Tstrata_types_LedgerOwner;
let mut v_192: Tstrata_types_LedgerUnit;
let mut v_193: Tstrata_types_LedgerScope;
let mut r_217: u8;
v_191 = __f0;
v_192 = __f1;
v_193 = __f2;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerNeed::C6(__f0, __f1, __f2) => {
let mut v_207: Tstrata_types_LedgerOwner;
let mut v_208: Tstrata_types_LedgerUnit;
let mut v_209: Tstrata_types_LedgerScope;
let mut t_210: u8;
let mut r_213: u8;
v_207 = __f0;
v_208 = __f1;
v_209 = __f2;
t_210 = k_strata_types_LedgerOwner_eq_b29c5b6e_u(v_191, v_207);
if (t_210) != 0 {
let mut t_211: u8;
let mut r_212: u8;
t_211 = k_strata_types_LedgerUnit_eq_f08e7539_u(v_192, v_208);
if (t_211) != 0 {
r_212 = k_strata_types_LedgerScope_eq_0e7e183a_u(v_193, v_209);
} else {
r_212 = 0u8;
}
r_213 = r_212;
} else {
r_213 = 0u8;
}
r_217 = r_213;
}
_ => {
r_217 = 0u8;
}
}
}
r_245 = r_217;
}
__nm_Tstrata_types_LedgerNeed::C7 => {
r_245 = 1u8;
}
__nm_Tstrata_types_LedgerNeed::C8(__f0, __f1, __f2) => {
let mut v_218: Tstrata_types_LedgerUnit;
let mut v_219: i64;
let mut v_220: u32;
let mut r_244: u8;
v_218 = __f0;
v_219 = __f1;
v_220 = __f2;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerNeed::C8(__f0, __f1, __f2) => {
let mut v_237: Tstrata_types_LedgerUnit;
let mut v_238: i64;
let mut v_239: u32;
let mut t_240: u8;
let mut r_243: u8;
v_237 = __f0;
v_238 = __f1;
v_239 = __f2;
t_240 = k_strata_types_LedgerUnit_eq_f08e7539_u(v_218, v_237);
if (t_240) != 0 {
let mut t_241: u8;
let mut r_242: u8;
t_241 = k_std_eq_i64_efb48aa2_u(v_219, v_238);
if (t_241) != 0 {
r_242 = k_std_eq_u32_707facfb_u(v_220, v_239);
} else {
r_242 = 0u8;
}
r_243 = r_242;
} else {
r_243 = 0u8;
}
r_244 = r_243;
}
_ => {
r_244 = 0u8;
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
} else {
r_246 = 0u8;
}
return r_246;
}

pub fn k_strata_types_LedgerOrder_eq_d88a5f31_u(mut a0: Tstrata_types_LedgerOrder, mut a1: Tstrata_types_LedgerOrder) -> u8 {
let mut r_0: Big;
let mut x_1: Big;
let mut r_2: Big;
let mut x_3: Big;
let mut t_4: u8;
let mut r_6: u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOrder::C0 => {
r_0 = Big::S(0i64);
}
__nm_Tstrata_types_LedgerOrder::C1 => {
r_0 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_1 = r_0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOrder::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_types_LedgerOrder::C1 => {
r_2 = Big::S(1i64);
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

pub fn k_strata_types_RecordId_eq_5262f089(mut a0: Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_RecordId| -> u8 { k_strata_types_RecordId_eq_5262f089_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> u8>) };
}

pub fn k_strata_types_RecordId_eq_5262f089_l_0(mut cp_1: Tstrata_types_RecordId, mut a0: Tstrata_types_RecordId) -> u8 {
return k_std_eq_u64_3c6fe15f_u(cp_1.f_0, a0.f_0);
}

pub fn k_strata_types_StateNeed_eq_cf2c84e5_u(mut a0: Tstrata_types_StateNeed, mut a1: Tstrata_types_StateNeed) -> u8 {
let mut r_27: Big;
let mut x_28: Big;
let mut r_56: Big;
let mut x_57: Big;
let mut t_58: u8;
let mut r_380: u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
r_27 = Big::S(0i64);
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
r_27 = Big::S(1i64);
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
r_27 = Big::S(2i64);
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
r_27 = Big::S(3i64);
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
r_27 = Big::S(4i64);
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
r_27 = Big::S(5i64);
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
r_27 = Big::S(6i64);
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
r_27 = Big::S(7i64);
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
r_27 = Big::S(8i64);
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
r_56 = Big::S(0i64);
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
r_56 = Big::S(1i64);
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
r_56 = Big::S(2i64);
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
r_56 = Big::S(3i64);
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
r_56 = Big::S(4i64);
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
r_56 = Big::S(5i64);
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
r_56 = Big::S(6i64);
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
r_56 = Big::S(7i64);
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
r_56 = Big::S(8i64);
}
_ => {
__nm_trap();
}
}
}
x_57 = r_56;
t_58 = __nm_beq(x_28, x_57);
if (t_58) != 0 {
r_380 = k_strata_types_StateNeed_eq_cf2c84e5_u_o0(a0, a1);
} else {
r_380 = 0u8;
}
return r_380;
}

pub fn k_strata_types_StateNeed_eq_cf2c84e5_u_o0(mut a0: Tstrata_types_StateNeed, mut a1: Tstrata_types_StateNeed) -> u8 {
let mut r_379: u8;
let mut r_380: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
let mut v_59: Tstrata_types_ObjectTypeId;
let mut v_60: Tstrata_types_RecordId;
let mut r_90: u8;
v_59 = __f0;
v_60 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
let mut v_61: Tstrata_types_ObjectTypeId;
let mut v_62: Tstrata_types_RecordId;
let mut t_63: u8;
let mut r_64: u8;
v_61 = __f0;
v_62 = __f1;
t_63 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_59, v_61);
if (t_63) != 0 {
r_64 = k_strata_types_RecordId_eq_5262f089_u(v_60, v_62);
} else {
r_64 = 0u8;
}
r_90 = r_64;
}
_ => {
r_90 = 0u8;
}
}
}
r_379 = r_90;
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
let mut v_91: Tstrata_types_ObjectTypeId;
let mut v_92: Tstrata_types_FieldId;
let mut v_93: Tstrata_types_Value;
let mut r_125: u8;
v_91 = __f0;
v_92 = __f1;
v_93 = __f2;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
let mut v_96: Tstrata_types_ObjectTypeId;
let mut v_97: Tstrata_types_FieldId;
let mut v_98: Tstrata_types_Value;
let mut t_99: u8;
let mut r_102: u8;
v_96 = __f0;
v_97 = __f1;
v_98 = __f2;
t_99 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_91, v_96);
if (t_99) != 0 {
let mut t_100: u8;
let mut r_101: u8;
t_100 = k_strata_types_FieldId_eq_929a38f5_u(v_92, v_97);
if (t_100) != 0 {
r_101 = k_strata_types_Value_eq_f48447d0_u(v_93, v_98);
} else {
r_101 = 0u8;
}
r_102 = r_101;
} else {
r_102 = 0u8;
}
r_125 = r_102;
}
_ => {
r_125 = 0u8;
}
}
}
r_379 = r_125;
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
let mut v_126: Tstrata_types_ObjectTypeId;
let mut r_154: u8;
v_126 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C2(__f0) => {
let mut v_132: Tstrata_types_ObjectTypeId;
v_132 = __f0;
r_154 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_126, v_132);
}
_ => {
r_154 = 0u8;
}
}
}
r_379 = r_154;
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
let mut v_155: Tstrata_types_ObjectTypeId;
let mut v_156: Tstd_Option_9c2dd50d;
let mut v_157: u32;
let mut r_190: u8;
v_155 = __f0;
v_156 = __f1;
v_157 = __f2;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
let mut v_164: Tstrata_types_ObjectTypeId;
let mut v_165: Tstd_Option_9c2dd50d;
let mut v_166: u32;
let mut t_167: u8;
let mut r_171: u8;
v_164 = __f0;
v_165 = __f1;
v_166 = __f2;
t_167 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_155, v_164);
if (t_167) != 0 {
let mut t_168: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> u8>>;
let mut t_169: u8;
let mut r_170: u8;
t_168 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> u8> { k_strata_types_RecordId_eq_5262f089(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> u8>>) };
t_169 = k_std_Option_eq_74413702_u(t_168, v_156, v_165);
if (t_169) != 0 {
r_170 = k_std_eq_u32_707facfb_u(v_157, v_166);
} else {
r_170 = 0u8;
}
r_171 = r_170;
} else {
r_171 = 0u8;
}
r_190 = r_171;
}
_ => {
r_190 = 0u8;
}
}
}
r_379 = r_190;
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
let mut v_191: Tstrata_types_ObjectTypeId;
let mut v_192: Tstd_Map_53439446;
let mut r_224: u8;
v_191 = __f0;
v_192 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
let mut v_202: Tstrata_types_ObjectTypeId;
let mut v_203: Tstd_Map_53439446;
let mut t_204: u8;
let mut r_207: u8;
v_202 = __f0;
v_203 = __f1;
t_204 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_191, v_202);
if (t_204) != 0 {
let mut t_205: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>;
let mut t_206: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>;
t_205 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_206 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { k_strata_types_Value_eq_f48447d0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>) };
r_207 = k_std_Map_eq_827d1900_u(t_205, t_206, v_192, v_203);
} else {
r_207 = 0u8;
}
r_224 = r_207;
}
_ => {
r_224 = 0u8;
}
}
}
r_379 = r_224;
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
let mut v_225: Tstrata_types_LedgerNeed;
let mut r_253: u8;
v_225 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C5(__f0) => {
let mut v_237: Tstrata_types_LedgerNeed;
v_237 = __f0;
r_253 = k_strata_types_LedgerNeed_eq_446b6b52_u(v_225, v_237);
}
_ => {
r_253 = 0u8;
}
}
}
r_379 = r_253;
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_254: Tstrata_types_ObjectTypeId;
let mut v_255: Tstrata_types_FieldId;
let mut v_256: Tstrata_types_IndexBound;
let mut v_257: Tstrata_types_IndexBound;
let mut v_258: u8;
let mut v_259: Tstd_Option_7793767e;
let mut v_260: u32;
let mut r_301: u8;
v_254 = __f0;
v_255 = __f1;
v_256 = __f2;
v_257 = __f3;
v_258 = __f4;
v_259 = __f5;
v_260 = __f6;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_273: Tstrata_types_ObjectTypeId;
let mut v_274: Tstrata_types_FieldId;
let mut v_275: Tstrata_types_IndexBound;
let mut v_276: Tstrata_types_IndexBound;
let mut v_277: u8;
let mut v_278: Tstd_Option_7793767e;
let mut v_279: u32;
let mut t_280: u8;
let mut r_292: u8;
v_273 = __f0;
v_274 = __f1;
v_275 = __f2;
v_276 = __f3;
v_277 = __f4;
v_278 = __f5;
v_279 = __f6;
t_280 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_254, v_273);
if (t_280) != 0 {
let mut t_281: u8;
let mut r_291: u8;
t_281 = k_strata_types_FieldId_eq_929a38f5_u(v_255, v_274);
if (t_281) != 0 {
let mut t_282: u8;
let mut r_290: u8;
t_282 = k_strata_types_IndexBound_eq_5dea31f5_u(v_256, v_275);
if (t_282) != 0 {
let mut t_283: u8;
let mut r_289: u8;
t_283 = k_strata_types_IndexBound_eq_5dea31f5_u(v_257, v_276);
if (t_283) != 0 {
let mut t_284: u8;
let mut r_288: u8;
t_284 = k_std_eq_bool_1051e979_u(v_258, v_277);
if (t_284) != 0 {
let mut t_285: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<dyn Fn(Tstrata_types_IndexPosition) -> u8>>;
let mut t_286: u8;
let mut r_287: u8;
t_285 = { (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Arc<dyn Fn(Tstrata_types_IndexPosition) -> u8> { k_strata_types_IndexPosition_eq_0067135f(_a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<dyn Fn(Tstrata_types_IndexPosition) -> u8>>) };
t_286 = k_std_Option_eq_c10bd7ed_u(t_285, v_259, v_278);
if (t_286) != 0 {
r_287 = k_std_eq_u32_707facfb_u(v_260, v_279);
} else {
r_287 = 0u8;
}
r_288 = r_287;
} else {
r_288 = 0u8;
}
r_289 = r_288;
} else {
r_289 = 0u8;
}
r_290 = r_289;
} else {
r_290 = 0u8;
}
r_291 = r_290;
} else {
r_291 = 0u8;
}
r_292 = r_291;
} else {
r_292 = 0u8;
}
r_301 = r_292;
}
_ => {
r_301 = 0u8;
}
}
}
r_379 = r_301;
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_302: Tstrata_types_ObjectTypeId;
let mut v_303: Tstrata_types_FieldId;
let mut v_304: Tstrata_types_Value;
let mut v_305: Arc<String>;
let mut v_306: u8;
let mut v_307: Tstd_Option_7793767e;
let mut v_308: u32;
let mut r_349: u8;
v_302 = __f0;
v_303 = __f1;
v_304 = __f2;
v_305 = __f3;
v_306 = __f4;
v_307 = __f5;
v_308 = __f6;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_328: Tstrata_types_ObjectTypeId;
let mut v_329: Tstrata_types_FieldId;
let mut v_330: Tstrata_types_Value;
let mut v_331: Arc<String>;
let mut v_332: u8;
let mut v_333: Tstd_Option_7793767e;
let mut v_334: u32;
let mut t_335: u8;
let mut r_347: u8;
v_328 = __f0;
v_329 = __f1;
v_330 = __f2;
v_331 = __f3;
v_332 = __f4;
v_333 = __f5;
v_334 = __f6;
t_335 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_302, v_328);
if (t_335) != 0 {
let mut t_336: u8;
let mut r_346: u8;
t_336 = k_strata_types_FieldId_eq_929a38f5_u(v_303, v_329);
if (t_336) != 0 {
let mut t_337: u8;
let mut r_345: u8;
t_337 = k_strata_types_Value_eq_f48447d0_u(v_304, v_330);
if (t_337) != 0 {
let mut t_338: u8;
let mut r_344: u8;
t_338 = k_std_eq_str_3d2bf7a2_u(v_305, v_331);
if (t_338) != 0 {
let mut t_339: u8;
let mut r_343: u8;
t_339 = k_std_eq_bool_1051e979_u(v_306, v_332);
if (t_339) != 0 {
let mut t_340: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<dyn Fn(Tstrata_types_IndexPosition) -> u8>>;
let mut t_341: u8;
let mut r_342: u8;
t_340 = { (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Arc<dyn Fn(Tstrata_types_IndexPosition) -> u8> { k_strata_types_IndexPosition_eq_0067135f(_a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<dyn Fn(Tstrata_types_IndexPosition) -> u8>>) };
t_341 = k_std_Option_eq_c10bd7ed_u(t_340, v_307, v_333);
if (t_341) != 0 {
r_342 = k_std_eq_u32_707facfb_u(v_308, v_334);
} else {
r_342 = 0u8;
}
r_343 = r_342;
} else {
r_343 = 0u8;
}
r_344 = r_343;
} else {
r_344 = 0u8;
}
r_345 = r_344;
} else {
r_345 = 0u8;
}
r_346 = r_345;
} else {
r_346 = 0u8;
}
r_347 = r_346;
} else {
r_347 = 0u8;
}
r_349 = r_347;
}
_ => {
r_349 = 0u8;
}
}
}
r_379 = r_349;
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
let mut v_350: Arc<String>;
let mut r_378: u8;
v_350 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C8(__f0) => {
let mut v_377: Arc<String>;
v_377 = __f0;
r_378 = k_std_eq_str_3d2bf7a2_u(v_350, v_377);
}
_ => {
r_378 = 0u8;
}
}
}
r_379 = r_378;
}
_ => {
__nm_trap();
}
}
}
r_380 = r_379;
return r_380;
}

struct __nm_Ks {
__nm_c7260486d3b578ad1: std::cell::RefCell<Option<Tstd_Option_6085bea9>>,
__nm_c7d9f479e4b67435e: std::cell::RefCell<Option<Tstrata_types_Json>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c7260486d3b578ad1: std::cell::RefCell::new(None), __nm_c7d9f479e4b67435e: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c7260486d3b578ad1() -> Tstd_Option_6085bea9 { __NM_KS.with(|k| __nm_kget(&k.__nm_c7260486d3b578ad1, || Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C0) })) }
#[inline]
fn __nm_c7d9f479e4b67435e() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.__nm_c7d9f479e4b67435e, || Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) })) }

