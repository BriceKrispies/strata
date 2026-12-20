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
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_canon::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_json_de::*;
use nmk_strata_kernel_json_str::*;
use nmk_strata_kernel_json_types_1::*;
use nmk_strata_kernel_limits::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_query_plan::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_audience_AudienceClass {
C0,
C1(Tstd_Set_a4e5261e),
C2(Tstrata_types_Principal),
}
#[derive(Clone)]
pub struct Tstrata_kernel_audience_AudienceClass { pub v: Arc<__nm_Tstrata_kernel_audience_AudienceClass> }

impl Tstrata_kernel_audience_AudienceClass {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_audience_Fields {
C0,
C1(Arc<Vec<Tstrata_types_FieldId>>),
}
#[derive(Clone)]
pub struct Tstrata_kernel_audience_Fields { pub v: Arc<__nm_Tstrata_kernel_audience_Fields> }

impl Tstrata_kernel_audience_Fields {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_audience_Fields { v: Arc::new(__nm_Tstrata_kernel_audience_Fields::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_audience_Footprint {
pub f_0: Tstrata_types_TenantSchema,
pub f_1: Tstd_Set_ea0251ef,
pub f_2: Arc<Vec<Tstrata_types_PolicyDef>>,
pub f_3: Arc<Vec<Tstrata_types_Expr>>,
pub f_4: u8,
}

impl Tstrata_kernel_audience_Footprint {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_audience_Footprint { f_0: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_1: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: 0u8 } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_audience_Reading {
C0(Tstrata_types_QueryId),
C1(Tstrata_types_ViewId),
C2(Tstrata_types_QueryId, Tstrata_types_AggregateId),
}
#[derive(Clone)]
pub struct Tstrata_kernel_audience_Reading { pub v: Arc<__nm_Tstrata_kernel_audience_Reading> }

impl Tstrata_kernel_audience_Reading {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_audience_Reading { v: Arc::new(__nm_Tstrata_kernel_audience_Reading::C0(Tstrata_types_QueryId { f_0: Arc::new(String::new()) })) } }
}

pub fn k_strata_kernel_audience_AudienceClass_is__f341b0cc(mut a0: Tstrata_kernel_audience_AudienceClass) -> u8 {
let mut v_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_1: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut r_2: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_audience_AudienceClass::C0 => {
r_2 = 1u8;
}
__nm_Tstrata_kernel_audience_AudienceClass::C1(__f0) => {
v_0 = __f0;
r_2 = 1u8;
}
__nm_Tstrata_kernel_audience_AudienceClass::C2(__f0) => {
v_1 = __f0;
r_2 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_audience_AudienceClass_key_4165a991(mut a0: Tstrata_kernel_audience_AudienceClass) -> Tstd_Option_ac72a09a {
let mut v_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut v_6: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut r_7: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_audience_AudienceClass::C0 => {
r_7 = k_strata_kernel_audience_AudienceClass_key_4165a991_k6d3931a1();
}
__nm_Tstrata_kernel_audience_AudienceClass::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_audience_AudienceClass_key_4165a991_k57e73a57();
t_2 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_3 = k_strata_kernel_json_set_31bb4736_u(t_2, v_0);
t_4 = k_strata_kernel_json_text_9f83c7e0(t_3);
t_5 = __nm_cat(t_1, &*{t_4});
r_7 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_5)) };
}
__nm_Tstrata_kernel_audience_AudienceClass::C2(__f0) => {
v_6 = __f0;
r_7 = k_strata_kernel_audience_AudienceClass_key_4165a991_k663c674f();
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

fn k_strata_kernel_audience_AudienceClass_key_4165a991_k57e73a57__nm_init() -> Arc<String> {
return Arc::new(String::from("roles:"));
}

pub fn k_strata_kernel_audience_AudienceClass_key_4165a991_k57e73a57() -> Arc<String> { __nm_konst(18404760815339907463u64, "k_strata_kernel_audience_AudienceClass_key_4165a991_k57e73a57", k_strata_kernel_audience_AudienceClass_key_4165a991_k57e73a57__nm_init) }

fn k_strata_kernel_audience_AudienceClass_key_4165a991_k663c674f__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_audience_AudienceClass_key_4165a991_k663c674f() -> Tstd_Option_ac72a09a { __nm_konst(257735920449422518u64, "k_strata_kernel_audience_AudienceClass_key_4165a991_k663c674f", k_strata_kernel_audience_AudienceClass_key_4165a991_k663c674f__nm_init) }

fn k_strata_kernel_audience_AudienceClass_key_4165a991_k6d3931a1__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("system")))) };
}

pub fn k_strata_kernel_audience_AudienceClass_key_4165a991_k6d3931a1() -> Tstd_Option_ac72a09a { __nm_konst(4194827563351592938u64, "k_strata_kernel_audience_AudienceClass_key_4165a991_k6d3931a1", k_strata_kernel_audience_AudienceClass_key_4165a991_k6d3931a1__nm_init) }

pub fn k_strata_kernel_audience_Footprint_add_agg_a11b32f4_u(mut a0: Tstrata_kernel_audience_Footprint, mut a1: Tstrata_types_QueryId, mut a2: Tstrata_types_AggregateId) -> Tstrata_kernel_audience_Footprint {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_2: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_3: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_4: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_5: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_6: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_7: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: u8 = 0u8;
let mut r_12: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_13: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_14: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut x_15: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_16: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut x_17: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_18: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_19: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_20: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_22: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_23: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_24: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_25: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_26: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_27: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut t_28: Tstrata_kernel_audience_Fields = Tstrata_kernel_audience_Fields::__nm_zero();
let mut r_29: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut r_30: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_1 = a0.f_0.f_8.clone();
t_2 = k_std_map_get_44a7418e_u(t_0, t_1, a1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_30 = Tstrata_kernel_audience_Footprint { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: 1u8 };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_3 = __f0;
x_4 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_3.clone());
t_5 = k_strata_kernel_audience_Footprint_add_agg_a11b32f4_u_k28e75727();
t_6 = t_5;
t_8 = 0u64;
t_9 = (x_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.audience.Footprint.add_aggregate");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = x_4[__nm_ix(t_8)].clone();
{ let __nm_s = t_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_11 = k_strata_types_AggregateId_eq_ff20ac64_u(t_7.f_0.clone(), a2.clone());
if (t_11) != 0 {
r_12 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_7)) };
} else {
r_12 = k_strata_kernel_audience_Footprint_add_agg_a11b32f4_u_k28e75727();
}
r_14 = r_12;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_13 = __f0.clone();
r_14 = t_6;
}
_ => {
__nm_trap();
}
}
}
t_6 = r_14;
t_8 = (t_8).wrapping_add(1u64);
}
x_15 = t_6;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_414b82b7::C0 => {
r_29 = Tstrata_kernel_audience_Footprint { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: 1u8 };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_16 = __f0;
x_17 = k_strata_kernel_aggregates_declared_of_bb9a615b(v_3.clone());
{ let __nm_s = v_16.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_19 = x_17;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_18 = __f0;
r_19 = { let mut __t = x_17; let __v = v_18; __nm_push("strata.kernel.audience.Footprint.add_aggregate", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
{ let __nm_s = v_16.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_22 = x_20;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_21 = __f0;
r_22 = { let mut __t = x_20; let __v = v_21; __nm_push("strata.kernel.audience.Footprint.add_aggregate", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_23 = r_22;
{ let __nm_s = v_16.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_25 = x_23;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_24 = __f0;
r_25 = { let mut __t = x_23; let __v = v_24; __nm_push("strata.kernel.audience.Footprint.add_aggregate", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
t_27 = Tstrata_kernel_audience_Footprint { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4 };
t_28 = Tstrata_kernel_audience_Fields { v: Arc::new(__nm_Tstrata_kernel_audience_Fields::C1(x_26)) };
r_29 = k_strata_kernel_audience_Footprint_add_que_4e7c896c_u(t_27, v_3, t_28);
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
return r_30;
}

fn k_strata_kernel_audience_Footprint_add_agg_a11b32f4_u_k28e75727__nm_init() -> Tstd_Option_414b82b7 {
return Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}

pub fn k_strata_kernel_audience_Footprint_add_agg_a11b32f4_u_k28e75727() -> Tstd_Option_414b82b7 { __nm_konst(11440464860726568742u64, "k_strata_kernel_audience_Footprint_add_agg_a11b32f4_u_k28e75727", k_strata_kernel_audience_Footprint_add_agg_a11b32f4_u_k28e75727__nm_init) }

pub fn k_strata_kernel_audience_Footprint_add_obj_1459a138_u(mut a0: Tstrata_kernel_audience_Footprint, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_kernel_audience_Fields) -> Tstrata_kernel_audience_Footprint {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_5: u8 = 0u8;
let mut x_6: u8 = 0u8;
let mut t_7: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut r_8: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut x_9: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_10: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_19: u8 = 0u8;
let mut t_20: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_21: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut r_24: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut r_25: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut x_26: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut v_27: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_32: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut r_33: u8 = 0u8;
let mut x_34: u8 = 0u8;
let mut t_35: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_37: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut v_41: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_44: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut r_45: u8 = 0u8;
let mut x_46: u8 = 0u8;
let mut t_47: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_49: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut r_50: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut x_51: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut r_52: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_0.f_1.clone();
t_2 = k_std_map_get_72d7be2b_u(t_0, t_1, a1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_52 = Tstrata_kernel_audience_Footprint { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: 1u8 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_3 = __f0;
t_4 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_5 = k_std_set_has_8a7a6b7d_u(t_4, a0.f_1.clone(), a1.clone());
x_6 = ((t_5) ^ (1u8));
if (x_6) != 0 {
t_7 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_8 = k_std_set_insert_05310601_u(t_7, a0.f_1, a1.clone());
} else {
r_8 = a0.f_1;
}
x_9 = r_8;
if (x_6) != 0 {
t_10 = a0.f_0.f_6.clone();
t_11 = k_std_map_values_8f64977d(t_10);
t_12 = a0.f_2;
t_14 = 0u64;
t_15 = (t_11.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.audience.Footprint.add_object");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_11[__nm_ix(t_14)].clone();
{ let __nm_s = t_13.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_17 = __f0.clone();
r_19 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_17, a1.clone());
}
__nm_Tstrata_types_Resource::C1 => {
r_19 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_19 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_19 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_18 = __f0.clone();
r_19 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_20 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_21 = k_strata_kernel_audience_Footprint_add_obj_1459a138_u_kc4aaf26e();
t_22 = k_std_set_has_996aac9e_u(t_20, t_13.f_3.clone(), t_21);
t_23 = ((r_19) & (t_22));
if (t_23) != 0 {
r_24 = { let mut __t = t_12; let __v = t_13; __nm_push("strata.kernel.audience.Footprint.add_object", &mut __t, __v); __t };
} else {
r_24 = t_12;
}
t_12 = r_24;
t_14 = (t_14).wrapping_add(1u64);
}
r_25 = t_12;
} else {
r_25 = a0.f_2;
}
x_26 = r_25;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_audience_Fields::C0 => {
r_33 = 0u8;
}
__nm_Tstrata_kernel_audience_Fields::C1(__f0) => {
v_27 = __f0.clone();
t_32 = { let __c0 = v_3.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_audience_Footprint_add_obj_1459a138_u_l_28(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
r_33 = k_std_array_any_5fb98682_u(t_32, v_27);
}
_ => {
__nm_trap();
}
}
}
x_34 = ((a0.f_4) | (r_33));
t_35 = k_std_map_entries_c5154c12(v_3.f_2);
t_36 = a0.f_3;
t_38 = 0u64;
t_39 = (t_35.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.audience.Footprint.add_object");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = t_35[__nm_ix(t_38)].clone();
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_audience_Fields::C0 => {
r_45 = 1u8;
}
__nm_Tstrata_kernel_audience_Fields::C1(__f0) => {
v_41 = __f0.clone();
t_44 = { let __c0 = t_37.f_0; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_audience_Footprint_add_obj_1459a138_u_l_42(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
r_45 = k_std_array_any_5fb98682_u(t_44, v_41);
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
if (x_46) != 0 {
t_47 = t_37.f_1.f_6;
{ let __nm_s = t_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_49 = t_36;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_48 = __f0;
r_49 = { let mut __t = t_36; let __v = v_48; __nm_push("strata.kernel.audience.Footprint.add_object", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_50 = r_49;
} else {
r_50 = t_36;
}
t_36 = r_50;
t_38 = (t_38).wrapping_add(1u64);
}
x_51 = t_36;
r_52 = Tstrata_kernel_audience_Footprint { f_0: a0.f_0, f_1: x_9, f_2: x_26, f_3: x_51, f_4: x_34 };
}
_ => {
__nm_trap();
}
}
}
return r_52;
}

fn k_strata_kernel_audience_Footprint_add_obj_1459a138_u_kc4aaf26e__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_audience_Footprint_add_obj_1459a138_u_kc4aaf26e() -> Tstrata_types_Action { __nm_konst(14081191282770137761u64, "k_strata_kernel_audience_Footprint_add_obj_1459a138_u_kc4aaf26e", k_strata_kernel_audience_Footprint_add_obj_1459a138_u_kc4aaf26e__nm_init) }

pub fn k_strata_kernel_audience_Footprint_add_obj_1459a138_u_l_28(mut cp_30: Tstd_Map_32c06dab, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_29: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_31: u8 = 0u8;
t_29 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_31 = k_std_map_has_e02d1ba1_u(t_29, cp_30, a0);
return ((t_31) ^ (1u8));
}

pub fn k_strata_kernel_audience_Footprint_add_obj_1459a138_u_l_42(mut cp_43: Tstrata_types_FieldId, mut a0: Tstrata_types_FieldId) -> u8 {
return k_strata_types_FieldId_eq_929a38f5_u(a0, cp_43);
}

pub fn k_strata_kernel_audience_Footprint_add_que_4e7c896c_u(mut a0: Tstrata_kernel_audience_Footprint, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_kernel_audience_Fields) -> Tstrata_kernel_audience_Footprint {
let mut v_0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_1: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_2: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
{ let __nm_s = a1.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_1 = a0.f_3;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_0 = __f0;
r_1 = { let mut __t = a0.f_3; let __v = v_0; __nm_push("strata.kernel.audience.Footprint.add_query", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_2 = Tstrata_kernel_audience_Footprint { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: r_1, f_4: a0.f_4 };
return k_strata_kernel_audience_Footprint_add_obj_1459a138_u(t_2, a1.f_1, a2);
}

pub fn k_strata_kernel_audience_Footprint_add_vie_5dc00858_u(mut a0: Tstrata_kernel_audience_Footprint, mut a1: Tstrata_types_ViewId) -> Tstrata_kernel_audience_Footprint {
let mut t_0: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_2: Tstd_Option_7596ef2f = Tstd_Option_7596ef2f::__nm_zero();
let mut v_3: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_ViewSection>> = Arc::new(Vec::new());
let mut t_5: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut t_6: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_12: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_13: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_14: Tstrata_kernel_audience_Fields = Tstrata_kernel_audience_Fields::__nm_zero();
let mut x_15: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut t_16: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_17: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_18: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_20: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut t_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_25: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_26: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_27: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_28: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_29: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_30: Tstrata_kernel_audience_Fields = Tstrata_kernel_audience_Fields::__nm_zero();
let mut r_31: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut r_32: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut r_33: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut r_34: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_35: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_36: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut r_37: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_1 = a0.f_0.f_9.clone();
t_2 = k_std_map_get_da988c1c_u(t_0, t_1, a1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7596ef2f::C0 => {
r_37 = Tstrata_kernel_audience_Footprint { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: 1u8 };
}
__nm_Tstd_Option_7596ef2f::C1(__f0) => {
v_3 = __f0;
t_4 = k_std_map_values_20b7eab2(v_3.f_3);
t_5 = a0.clone();
t_7 = 0u64;
t_8 = (t_4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.audience.Footprint.add_view");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_4[__nm_ix(t_7)].clone();
{ let __nm_s = t_6.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b8b0810d::C0 => {
t_10 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_11 = a0.f_0.f_8.clone();
t_12 = k_std_map_get_44a7418e_u(t_10, t_11, t_6.f_0);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_34 = Tstrata_kernel_audience_Footprint { f_0: t_5.f_0, f_1: t_5.f_1, f_2: t_5.f_2, f_3: t_5.f_3, f_4: 1u8 };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_13 = __f0;
t_14 = k_strata_kernel_audience_Footprint_add_vie_5dc00858_u_kce0147ed();
x_15 = k_strata_kernel_audience_Footprint_add_que_4e7c896c_u(t_5, v_13.clone(), t_14);
t_16 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_17 = a0.f_0.f_1.clone();
t_18 = k_std_map_get_72d7be2b_u(t_16, t_17, v_13.f_1);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_33 = x_15;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_19 = __f0;
t_20 = x_15;
t_22 = 0u64;
t_23 = (t_6.f_2.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.audience.Footprint.add_view");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = t_6.f_2[__nm_ix(t_22)].clone();
t_25 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_26 = k_std_map_get_57f6cd71_u(t_25, v_19.f_2.clone(), t_21);
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_32 = Tstrata_kernel_audience_Footprint { f_0: t_20.f_0, f_1: t_20.f_1, f_2: t_20.f_2, f_3: t_20.f_3, f_4: 1u8 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_27 = __f0;
t_28 = k_strata_kernel_types_FieldType_ref_target_01044950(v_27.f_2);
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_31 = Tstrata_kernel_audience_Footprint { f_0: t_20.f_0, f_1: t_20.f_1, f_2: t_20.f_2, f_3: t_20.f_3, f_4: 1u8 };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_29 = __f0;
t_30 = k_strata_kernel_audience_Footprint_add_vie_5dc00858_u_kce0147ed();
r_31 = k_strata_kernel_audience_Footprint_add_obj_1459a138_u(t_20, v_29.f_0, t_30);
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
t_20 = r_32;
t_22 = (t_22).wrapping_add(1u64);
}
r_33 = t_20;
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
r_36 = r_34;
}
__nm_Tstd_Option_b8b0810d::C1(__f0) => {
v_35 = __f0;
r_36 = k_strata_kernel_audience_Footprint_add_agg_a11b32f4_u(t_5, t_6.f_0, v_35);
}
_ => {
__nm_trap();
}
}
}
t_5 = r_36;
t_7 = (t_7).wrapping_add(1u64);
}
r_37 = t_5;
}
_ => {
__nm_trap();
}
}
}
return r_37;
}

fn k_strata_kernel_audience_Footprint_add_vie_5dc00858_u_kce0147ed__nm_init() -> Tstrata_kernel_audience_Fields {
return Tstrata_kernel_audience_Fields { v: Arc::new(__nm_Tstrata_kernel_audience_Fields::C0) };
}

pub fn k_strata_kernel_audience_Footprint_add_vie_5dc00858_u_kce0147ed() -> Tstrata_kernel_audience_Fields { __nm_konst(12742115603878302u64, "k_strata_kernel_audience_Footprint_add_vie_5dc00858_u_kce0147ed", k_strata_kernel_audience_Footprint_add_vie_5dc00858_u_kce0147ed__nm_init) }

pub fn k_strata_kernel_audience_Footprint_new_9f17a39d(mut a0: Tstrata_types_TenantSchema) -> Tstrata_kernel_audience_Footprint {
let mut t_0: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
t_0 = k_std_set_empty_a40026b3();
t_1 = k_strata_kernel_audience_Footprint_new_9f17a39d_k2d96a325();
t_2 = k_strata_kernel_audience_Footprint_new_9f17a39d_kcb73ca0f();
return Tstrata_kernel_audience_Footprint { f_0: a0, f_1: t_0, f_2: t_1, f_3: t_2, f_4: 0u8 };
}

fn k_strata_kernel_audience_Footprint_new_9f17a39d_k2d96a325__nm_init() -> Arc<Vec<Tstrata_types_PolicyDef>> {
return Arc::new(Vec::<Tstrata_types_PolicyDef>::new());
}

pub fn k_strata_kernel_audience_Footprint_new_9f17a39d_k2d96a325() -> Arc<Vec<Tstrata_types_PolicyDef>> { __nm_konst(15422159121260120242u64, "k_strata_kernel_audience_Footprint_new_9f17a39d_k2d96a325", k_strata_kernel_audience_Footprint_new_9f17a39d_k2d96a325__nm_init) }

fn k_strata_kernel_audience_Footprint_new_9f17a39d_kcb73ca0f__nm_init() -> Arc<Vec<Tstrata_types_Expr>> {
return Arc::new(Vec::<Tstrata_types_Expr>::new());
}

pub fn k_strata_kernel_audience_Footprint_new_9f17a39d_kcb73ca0f() -> Arc<Vec<Tstrata_types_Expr>> { __nm_konst(15734926077271350803u64, "k_strata_kernel_audience_Footprint_new_9f17a39d_kcb73ca0f", k_strata_kernel_audience_Footprint_new_9f17a39d_kcb73ca0f__nm_init) }

pub fn k_strata_kernel_audience_audience_class_afbfe261(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_kernel_audience_Reading) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_audience_Reading| -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass>> { k_strata_kernel_audience_audience_class_afbfe261_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_audience_Reading) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass>>>) };
}

fn k_strata_kernel_audience_audience_class_afbfe261_k11c42270__nm_init() -> Tstrata_types_ObjectAction {
return Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C0) };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_k11c42270() -> Tstrata_types_ObjectAction { __nm_konst(10018322422940589766u64, "k_strata_kernel_audience_audience_class_afbfe261_k11c42270", k_strata_kernel_audience_audience_class_afbfe261_k11c42270__nm_init) }

fn k_strata_kernel_audience_audience_class_afbfe261_k1b22fd09__nm_init() -> Tstrata_kernel_audience_AudienceClass {
return Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C0) };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_k1b22fd09() -> Tstrata_kernel_audience_AudienceClass { __nm_konst(16933220010036774371u64, "k_strata_kernel_audience_audience_class_afbfe261_k1b22fd09", k_strata_kernel_audience_audience_class_afbfe261_k1b22fd09__nm_init) }

fn k_strata_kernel_audience_audience_class_afbfe261_k3d4a86a2__nm_init() -> Tstrata_kernel_audience_Fields {
return Tstrata_kernel_audience_Fields { v: Arc::new(__nm_Tstrata_kernel_audience_Fields::C0) };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_k3d4a86a2() -> Tstrata_kernel_audience_Fields { __nm_konst(11608216043256699001u64, "k_strata_kernel_audience_audience_class_afbfe261_k3d4a86a2", k_strata_kernel_audience_audience_class_afbfe261_k3d4a86a2__nm_init) }

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_0(mut cp_162: Tstrata_types_TenantSchema, mut a0: Tstrata_kernel_audience_Reading) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass>> {
return { let __c0 = cp_162; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass> { k_strata_kernel_audience_audience_class_afbfe261_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass>>) };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_1(mut cp_160: Tstrata_types_TenantSchema, mut cp_161: Tstrata_kernel_audience_Reading, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass> {
return { let __c0 = a0; let __c1 = cp_160; let __c2 = cp_161; (Arc::new(move |_a0: Tstd_Set_a4e5261e| -> Tstrata_kernel_audience_AudienceClass { k_strata_kernel_audience_audience_class_afbfe261_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass>) };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_127(mut a0: Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant {
let mut t_128: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
t_128 = k_strata_kernel_audience_audience_class_afbfe261_k11c42270();
return Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(a0, t_128)) };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_136(mut cp_140: Tstd_Set_a4e5261e, mut cp_147: Tstrata_types_TenantSchema, mut cp_149: Arc<Vec<Tstrata_types_Grant>>, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_137: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_138: u8 = 0u8;
let mut t_139: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_141: u8 = 0u8;
let mut t_148: Arc<dyn Fn(Tstrata_types_Grant) -> u8> = (Arc::new(|_p0: Tstrata_types_Grant| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> u8>);
let mut t_150: u8 = 0u8;
let mut t_151: u8 = 0u8;
t_137 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_138 = k_strata_types_RoleId_eq_72a603d0_u(a0.clone(), t_137);
t_139 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_141 = k_std_set_has_4580e789_u(t_139, cp_140, a0.clone());
t_148 = { let __c0 = cp_147; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Grant| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_l_142(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> u8>) };
t_150 = k_std_array_any_a914ffda_u(t_148, cp_149);
t_151 = ((t_141) | (t_150));
return ((t_138) | (t_151));
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_142(mut cp_144: Tstrata_types_TenantSchema, mut cp_145: Tstrata_types_RoleId, mut a0: Tstrata_types_Grant) -> u8 {
let mut t_143: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_146: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_143 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_146 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(cp_144, cp_145);
return k_std_set_has_81408bc7_u(t_143, t_146, a0);
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_19(mut cp_21: Tstd_Set_ea0251ef, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_20: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
t_20 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
return k_std_set_has_8a7a6b7d_u(t_20, cp_21, a0.f_2);
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_2(mut cp_3: Tstrata_types_Principal, mut cp_4: Tstrata_types_TenantSchema, mut cp_6: Tstrata_kernel_audience_Reading, mut a0: Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass {
let mut x_5: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_7: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_9: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_10: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_11: Tstrata_kernel_audience_Fields = Tstrata_kernel_audience_Fields::__nm_zero();
let mut r_12: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_13: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_14: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_15: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_16: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut x_17: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_18: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_22: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut t_23: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut r_24: u8 = 0u8;
let mut t_25: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_26: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_27: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut x_32: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_33: u8 = 0u8;
let mut x_34: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_35: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_36: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_37: u64 = 0u64;
let mut t_38: u64 = 0u64;
let mut t_40: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut x_41: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_43: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_44: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut t_47: u8 = 0u8;
let mut r_48: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_49: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_52: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Grant { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant>);
let mut t_53: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut x_57: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_58: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_75: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_76: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_77: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_78: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_79: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_80: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_81: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut v_82: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_83: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_84: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_85: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_86: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_87: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_88: Tstrata_kernel_audience_Fields = Tstrata_kernel_audience_Fields::__nm_zero();
let mut r_89: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_90: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_91: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_92: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_93: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut x_94: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_95: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_99: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut t_100: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut r_101: u8 = 0u8;
let mut t_102: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_103: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_104: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_105: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_106: u64 = 0u64;
let mut t_107: u64 = 0u64;
let mut x_109: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_110: u8 = 0u8;
let mut x_111: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_112: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_113: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_114: u64 = 0u64;
let mut t_115: u64 = 0u64;
let mut t_117: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut x_118: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_119: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_120: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_121: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_122: u8 = 0u8;
let mut t_123: u8 = 0u8;
let mut t_124: u8 = 0u8;
let mut r_125: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_126: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_129: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Grant { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant>);
let mut t_130: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_131: u64 = 0u64;
let mut t_132: u64 = 0u64;
let mut x_134: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_135: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_152: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_153: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_154: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_155: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_156: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_157: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_158: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_159: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
{ let __nm_s = cp_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_159 = k_strata_kernel_audience_audience_class_afbfe261_k1b22fd09();
}
__nm_Tstrata_types_Principal::C1 => {
x_5 = k_strata_kernel_audience_Footprint_new_9f17a39d(cp_4.clone());
{ let __nm_s = cp_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_audience_Reading::C0(__f0) => {
v_7 = __f0;
t_8 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_44a7418e_u(t_8, cp_4.f_8.clone(), v_7);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_12 = Tstrata_kernel_audience_Footprint { f_0: x_5.f_0, f_1: x_5.f_1, f_2: x_5.f_2, f_3: x_5.f_3, f_4: 1u8 };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_audience_audience_class_afbfe261_k3d4a86a2();
r_12 = k_strata_kernel_audience_Footprint_add_que_4e7c896c_u(x_5, v_10, t_11);
}
_ => {
__nm_trap();
}
}
}
r_16 = r_12;
}
__nm_Tstrata_kernel_audience_Reading::C1(__f0) => {
v_13 = __f0;
r_16 = k_strata_kernel_audience_Footprint_add_vie_5dc00858_u(x_5, v_13);
}
__nm_Tstrata_kernel_audience_Reading::C2(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_16 = k_strata_kernel_audience_Footprint_add_agg_a11b32f4_u(x_5, v_14, v_15);
}
_ => {
__nm_trap();
}
}
}
x_17 = r_16;
if (x_17.f_4) != 0 {
r_81 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(cp_3)) };
} else {
{ let __nm_s = cp_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_24 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_24 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_18 = __f0.clone();
t_22 = { let __c0 = x_17.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_l_19(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_23 = k_strata_kernel_scoped_of_8d431571_u(cp_4.clone(), v_18);
r_24 = k_std_array_any_e06f10a6_u(t_22, t_23);
}
_ => {
__nm_trap();
}
}
}
if (r_24) != 0 {
r_80 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(cp_3)) };
} else {
t_25 = k_std_set_empty_1c7e9b02();
t_26 = Tstd_Tuple2_6768db79 { f_0: 0u8, f_1: t_25 };
t_27 = t_26;
t_29 = 0u64;
t_30 = (x_17.f_3.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = x_17.f_3[__nm_ix(t_29)].clone();
x_32 = k_strata_kernel_audience_scan_9e5a5e0f_u(t_28, t_27.f_1);
t_33 = ((t_27.f_0) | (x_32.f_0));
t_27 = Tstd_Tuple2_6768db79 { f_0: t_33, f_1: x_32.f_1 };
t_29 = (t_29).wrapping_add(1u64);
}
x_34 = t_27;
t_35 = x_34;
t_37 = 0u64;
t_38 = (x_17.f_2.len() as u64);
'l_L_39: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_37) >= (t_38)) as u8)) != 0 {
break 'l_L_39;
} else {
}
t_36 = x_17.f_2[__nm_ix(t_37)].clone();
t_40 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
x_41 = k_std_set_insert_d807bca6_u(t_40, t_35.f_1, t_36.f_1.clone());
{ let __nm_s = t_36.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_48 = Tstd_Tuple2_6768db79 { f_0: t_35.f_0, f_1: x_41 };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_42 = __f0;
x_43 = k_strata_kernel_audience_scan_9e5a5e0f_u(v_42, x_41);
t_44 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_45 = k_std_set_has_4580e789_u(t_44, a0.clone(), t_36.f_1);
t_46 = ((x_43.f_0) & (t_45));
t_47 = ((t_35.f_0) | (t_46));
r_48 = Tstd_Tuple2_6768db79 { f_0: t_47, f_1: x_43.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_35 = r_48;
t_37 = (t_37).wrapping_add(1u64);
}
if (t_35.f_0) != 0 {
r_79 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(cp_3)) };
} else {
t_49 = k_std_set_elements_f0e6db89(x_17.f_1);
t_52 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Grant { k_strata_kernel_audience_audience_class_afbfe261_l_50(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant>) };
t_53 = Arc::new(Vec::<Tstrata_types_Grant>::new());
t_54 = 0u64;
t_55 = (t_49.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
{ let __v = (&*(t_52.clone()))(t_49[__nm_ix(t_54)].clone()); __nm_push("strata.kernel.audience.audience_class", &mut t_53, __v); }
t_54 = (t_54).wrapping_add(1u64);
}
x_57 = t_53;
t_58 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_75 = { let __c0 = t_35.f_1; let __c1 = cp_4; let __c2 = x_57; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_l_59(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_76 = k_std_set_elements_7ed4fff1(a0);
t_77 = k_std_array_filter_d7c58be7_u(t_75, t_76);
t_78 = k_std_set_of_array_d69bd383_u(t_58, t_77);
r_79 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C1(t_78)) };
}
r_80 = r_79;
}
r_81 = r_80;
}
r_159 = r_81;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_82 = __f0.clone();
x_83 = k_strata_kernel_audience_Footprint_new_9f17a39d(cp_4.clone());
{ let __nm_s = cp_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_audience_Reading::C0(__f0) => {
v_84 = __f0;
t_85 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_86 = k_std_map_get_44a7418e_u(t_85, cp_4.f_8.clone(), v_84);
{ let __nm_s = t_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_89 = Tstrata_kernel_audience_Footprint { f_0: x_83.f_0, f_1: x_83.f_1, f_2: x_83.f_2, f_3: x_83.f_3, f_4: 1u8 };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_87 = __f0;
t_88 = k_strata_kernel_audience_audience_class_afbfe261_k3d4a86a2();
r_89 = k_strata_kernel_audience_Footprint_add_que_4e7c896c_u(x_83, v_87, t_88);
}
_ => {
__nm_trap();
}
}
}
r_93 = r_89;
}
__nm_Tstrata_kernel_audience_Reading::C1(__f0) => {
v_90 = __f0;
r_93 = k_strata_kernel_audience_Footprint_add_vie_5dc00858_u(x_83, v_90);
}
__nm_Tstrata_kernel_audience_Reading::C2(__f0, __f1) => {
v_91 = __f0;
v_92 = __f1;
r_93 = k_strata_kernel_audience_Footprint_add_agg_a11b32f4_u(x_83, v_91, v_92);
}
_ => {
__nm_trap();
}
}
}
x_94 = r_93;
if (x_94.f_4) != 0 {
r_158 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(cp_3)) };
} else {
{ let __nm_s = cp_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_101 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_101 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_95 = __f0.clone();
t_99 = { let __c0 = x_94.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_l_96(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_100 = k_strata_kernel_scoped_of_8d431571_u(cp_4.clone(), v_95);
r_101 = k_std_array_any_e06f10a6_u(t_99, t_100);
}
_ => {
__nm_trap();
}
}
}
if (r_101) != 0 {
r_157 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(cp_3)) };
} else {
t_102 = k_std_set_empty_1c7e9b02();
t_103 = Tstd_Tuple2_6768db79 { f_0: 0u8, f_1: t_102 };
t_104 = t_103;
t_106 = 0u64;
t_107 = (x_94.f_3.len() as u64);
'l_L_108: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_106) >= (t_107)) as u8)) != 0 {
break 'l_L_108;
} else {
}
t_105 = x_94.f_3[__nm_ix(t_106)].clone();
x_109 = k_strata_kernel_audience_scan_9e5a5e0f_u(t_105, t_104.f_1);
t_110 = ((t_104.f_0) | (x_109.f_0));
t_104 = Tstd_Tuple2_6768db79 { f_0: t_110, f_1: x_109.f_1 };
t_106 = (t_106).wrapping_add(1u64);
}
x_111 = t_104;
t_112 = x_111;
t_114 = 0u64;
t_115 = (x_94.f_2.len() as u64);
'l_L_116: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_114) >= (t_115)) as u8)) != 0 {
break 'l_L_116;
} else {
}
t_113 = x_94.f_2[__nm_ix(t_114)].clone();
t_117 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
x_118 = k_std_set_insert_d807bca6_u(t_117, t_112.f_1, t_113.f_1.clone());
{ let __nm_s = t_113.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_125 = Tstd_Tuple2_6768db79 { f_0: t_112.f_0, f_1: x_118 };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_119 = __f0;
x_120 = k_strata_kernel_audience_scan_9e5a5e0f_u(v_119, x_118);
t_121 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_122 = k_std_set_has_4580e789_u(t_121, a0.clone(), t_113.f_1);
t_123 = ((x_120.f_0) & (t_122));
t_124 = ((t_112.f_0) | (t_123));
r_125 = Tstd_Tuple2_6768db79 { f_0: t_124, f_1: x_120.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_112 = r_125;
t_114 = (t_114).wrapping_add(1u64);
}
if (t_112.f_0) != 0 {
r_156 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(cp_3)) };
} else {
t_126 = k_std_set_elements_f0e6db89(x_94.f_1);
t_129 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Grant { k_strata_kernel_audience_audience_class_afbfe261_l_127(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant>) };
t_130 = Arc::new(Vec::<Tstrata_types_Grant>::new());
t_131 = 0u64;
t_132 = (t_126.len() as u64);
'l_L_133: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_131) >= (t_132)) as u8)) != 0 {
break 'l_L_133;
} else {
}
{ let __v = (&*(t_129.clone()))(t_126[__nm_ix(t_131)].clone()); __nm_push("strata.kernel.audience.audience_class", &mut t_130, __v); }
t_131 = (t_131).wrapping_add(1u64);
}
x_134 = t_130;
t_135 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_152 = { let __c0 = t_112.f_1; let __c1 = cp_4; let __c2 = x_134; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_l_136(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_153 = k_std_set_elements_7ed4fff1(a0);
t_154 = k_std_array_filter_d7c58be7_u(t_152, t_153);
t_155 = k_std_set_of_array_d69bd383_u(t_135, t_154);
r_156 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C1(t_155)) };
}
r_157 = r_156;
}
r_158 = r_157;
}
r_159 = r_158;
}
_ => {
__nm_trap();
}
}
}
return r_159;
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_50(mut a0: Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant {
let mut t_51: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
t_51 = k_strata_kernel_audience_audience_class_afbfe261_k11c42270();
return Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(a0, t_51)) };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_59(mut cp_63: Tstd_Set_a4e5261e, mut cp_70: Tstrata_types_TenantSchema, mut cp_72: Arc<Vec<Tstrata_types_Grant>>, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_60: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_61: u8 = 0u8;
let mut t_62: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_64: u8 = 0u8;
let mut t_71: Arc<dyn Fn(Tstrata_types_Grant) -> u8> = (Arc::new(|_p0: Tstrata_types_Grant| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> u8>);
let mut t_73: u8 = 0u8;
let mut t_74: u8 = 0u8;
t_60 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_61 = k_strata_types_RoleId_eq_72a603d0_u(a0.clone(), t_60);
t_62 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_64 = k_std_set_has_4580e789_u(t_62, cp_63, a0.clone());
t_71 = { let __c0 = cp_70; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Grant| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_l_65(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> u8>) };
t_73 = k_std_array_any_a914ffda_u(t_71, cp_72);
t_74 = ((t_64) | (t_73));
return ((t_61) | (t_74));
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_65(mut cp_67: Tstrata_types_TenantSchema, mut cp_68: Tstrata_types_RoleId, mut a0: Tstrata_types_Grant) -> u8 {
let mut t_66: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_69: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_66 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_69 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(cp_67, cp_68);
return k_std_set_has_81408bc7_u(t_66, t_69, a0);
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_96(mut cp_98: Tstd_Set_ea0251ef, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_97: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
t_97 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
return k_std_set_has_8a7a6b7d_u(t_97, cp_98, a0.f_2);
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_audience_Reading, mut a2: Tstrata_types_Principal, mut a3: Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass {
let mut x_0: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_1: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_4: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_5: Tstrata_kernel_audience_Fields = Tstrata_kernel_audience_Fields::__nm_zero();
let mut r_6: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_7: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_8: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_9: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_10: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut x_11: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_16: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut t_17: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut r_18: u8 = 0u8;
let mut t_19: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_20: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_21: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_23: u64 = 0u64;
let mut t_24: u64 = 0u64;
let mut x_26: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_27: u8 = 0u8;
let mut x_28: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_29: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_30: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_31: u64 = 0u64;
let mut t_32: u64 = 0u64;
let mut t_34: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut x_35: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_37: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_38: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut t_41: u8 = 0u8;
let mut r_42: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_43: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_46: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Grant { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant>);
let mut t_47: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_48: u64 = 0u64;
let mut t_49: u64 = 0u64;
let mut x_51: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_52: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_69: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_70: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_71: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_72: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_73: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_74: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_75: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut v_76: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_77: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_78: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_79: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_80: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_81: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_82: Tstrata_kernel_audience_Fields = Tstrata_kernel_audience_Fields::__nm_zero();
let mut r_83: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_84: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_85: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_86: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_87: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut x_88: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_89: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_93: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut t_94: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut r_95: u8 = 0u8;
let mut t_96: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_97: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_98: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_100: u64 = 0u64;
let mut t_101: u64 = 0u64;
let mut x_103: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_104: u8 = 0u8;
let mut x_105: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_106: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_107: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_108: u64 = 0u64;
let mut t_109: u64 = 0u64;
let mut t_111: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut x_112: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_113: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_114: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_115: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_116: u8 = 0u8;
let mut t_117: u8 = 0u8;
let mut t_118: u8 = 0u8;
let mut r_119: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_120: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_123: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Grant { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant>);
let mut t_124: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_125: u64 = 0u64;
let mut t_126: u64 = 0u64;
let mut x_128: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_129: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_146: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_147: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_148: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_149: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_150: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_151: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_152: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_153: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_153 = k_strata_kernel_audience_audience_class_afbfe261_u_kca038858();
}
__nm_Tstrata_types_Principal::C1 => {
x_0 = k_strata_kernel_audience_Footprint_new_9f17a39d(a0.clone());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_audience_Reading::C0(__f0) => {
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_44a7418e_u(t_2, a0.f_8.clone(), v_1);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_6 = Tstrata_kernel_audience_Footprint { f_0: x_0.f_0, f_1: x_0.f_1, f_2: x_0.f_2, f_3: x_0.f_3, f_4: 1u8 };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_4 = __f0;
t_5 = k_strata_kernel_audience_audience_class_afbfe261_u_k636a96d5();
r_6 = k_strata_kernel_audience_Footprint_add_que_4e7c896c_u(x_0, v_4, t_5);
}
_ => {
__nm_trap();
}
}
}
r_10 = r_6;
}
__nm_Tstrata_kernel_audience_Reading::C1(__f0) => {
v_7 = __f0;
r_10 = k_strata_kernel_audience_Footprint_add_vie_5dc00858_u(x_0, v_7);
}
__nm_Tstrata_kernel_audience_Reading::C2(__f0, __f1) => {
v_8 = __f0;
v_9 = __f1;
r_10 = k_strata_kernel_audience_Footprint_add_agg_a11b32f4_u(x_0, v_8, v_9);
}
_ => {
__nm_trap();
}
}
}
x_11 = r_10;
if (x_11.f_4) != 0 {
r_75 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(a2)) };
} else {
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_18 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_18 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_12 = __f0.clone();
t_16 = { let __c0 = x_11.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_u_l_13(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_17 = k_strata_kernel_scoped_of_8d431571_u(a0.clone(), v_12);
r_18 = k_std_array_any_e06f10a6_u(t_16, t_17);
}
_ => {
__nm_trap();
}
}
}
if (r_18) != 0 {
r_74 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(a2)) };
} else {
t_19 = k_std_set_empty_1c7e9b02();
t_20 = Tstd_Tuple2_6768db79 { f_0: 0u8, f_1: t_19 };
t_21 = t_20;
t_23 = 0u64;
t_24 = (x_11.f_3.len() as u64);
'l_L_25: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = x_11.f_3[__nm_ix(t_23)].clone();
x_26 = k_strata_kernel_audience_scan_9e5a5e0f_u(t_22, t_21.f_1);
t_27 = ((t_21.f_0) | (x_26.f_0));
t_21 = Tstd_Tuple2_6768db79 { f_0: t_27, f_1: x_26.f_1 };
t_23 = (t_23).wrapping_add(1u64);
}
x_28 = t_21;
t_29 = x_28;
t_31 = 0u64;
t_32 = (x_11.f_2.len() as u64);
'l_L_33: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_31) >= (t_32)) as u8)) != 0 {
break 'l_L_33;
} else {
}
t_30 = x_11.f_2[__nm_ix(t_31)].clone();
t_34 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
x_35 = k_std_set_insert_d807bca6_u(t_34, t_29.f_1, t_30.f_1.clone());
{ let __nm_s = t_30.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_42 = Tstd_Tuple2_6768db79 { f_0: t_29.f_0, f_1: x_35 };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_36 = __f0;
x_37 = k_strata_kernel_audience_scan_9e5a5e0f_u(v_36, x_35);
t_38 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_39 = k_std_set_has_4580e789_u(t_38, a3.clone(), t_30.f_1);
t_40 = ((x_37.f_0) & (t_39));
t_41 = ((t_29.f_0) | (t_40));
r_42 = Tstd_Tuple2_6768db79 { f_0: t_41, f_1: x_37.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_29 = r_42;
t_31 = (t_31).wrapping_add(1u64);
}
if (t_29.f_0) != 0 {
r_73 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(a2)) };
} else {
t_43 = k_std_set_elements_f0e6db89(x_11.f_1);
t_46 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Grant { k_strata_kernel_audience_audience_class_afbfe261_u_l_44(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant>) };
t_47 = Arc::new(Vec::<Tstrata_types_Grant>::new());
t_48 = 0u64;
t_49 = (t_43.len() as u64);
'l_L_50: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_48) >= (t_49)) as u8)) != 0 {
break 'l_L_50;
} else {
}
{ let __v = (&*(t_46.clone()))(t_43[__nm_ix(t_48)].clone()); __nm_push("strata.kernel.audience.audience_class", &mut t_47, __v); }
t_48 = (t_48).wrapping_add(1u64);
}
x_51 = t_47;
t_52 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_69 = { let __c0 = t_29.f_1; let __c1 = a0; let __c2 = x_51; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_u_l_53(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_70 = k_std_set_elements_7ed4fff1(a3);
t_71 = k_std_array_filter_d7c58be7_u(t_69, t_70);
t_72 = k_std_set_of_array_d69bd383_u(t_52, t_71);
r_73 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C1(t_72)) };
}
r_74 = r_73;
}
r_75 = r_74;
}
r_153 = r_75;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_76 = __f0.clone();
x_77 = k_strata_kernel_audience_Footprint_new_9f17a39d(a0.clone());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_audience_Reading::C0(__f0) => {
v_78 = __f0;
t_79 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_80 = k_std_map_get_44a7418e_u(t_79, a0.f_8.clone(), v_78);
{ let __nm_s = t_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_83 = Tstrata_kernel_audience_Footprint { f_0: x_77.f_0, f_1: x_77.f_1, f_2: x_77.f_2, f_3: x_77.f_3, f_4: 1u8 };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_81 = __f0;
t_82 = k_strata_kernel_audience_audience_class_afbfe261_u_k636a96d5();
r_83 = k_strata_kernel_audience_Footprint_add_que_4e7c896c_u(x_77, v_81, t_82);
}
_ => {
__nm_trap();
}
}
}
r_87 = r_83;
}
__nm_Tstrata_kernel_audience_Reading::C1(__f0) => {
v_84 = __f0;
r_87 = k_strata_kernel_audience_Footprint_add_vie_5dc00858_u(x_77, v_84);
}
__nm_Tstrata_kernel_audience_Reading::C2(__f0, __f1) => {
v_85 = __f0;
v_86 = __f1;
r_87 = k_strata_kernel_audience_Footprint_add_agg_a11b32f4_u(x_77, v_85, v_86);
}
_ => {
__nm_trap();
}
}
}
x_88 = r_87;
if (x_88.f_4) != 0 {
r_152 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(a2)) };
} else {
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_95 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_95 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_89 = __f0.clone();
t_93 = { let __c0 = x_88.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_u_l_90(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_94 = k_strata_kernel_scoped_of_8d431571_u(a0.clone(), v_89);
r_95 = k_std_array_any_e06f10a6_u(t_93, t_94);
}
_ => {
__nm_trap();
}
}
}
if (r_95) != 0 {
r_151 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(a2)) };
} else {
t_96 = k_std_set_empty_1c7e9b02();
t_97 = Tstd_Tuple2_6768db79 { f_0: 0u8, f_1: t_96 };
t_98 = t_97;
t_100 = 0u64;
t_101 = (x_88.f_3.len() as u64);
'l_L_102: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_100) >= (t_101)) as u8)) != 0 {
break 'l_L_102;
} else {
}
t_99 = x_88.f_3[__nm_ix(t_100)].clone();
x_103 = k_strata_kernel_audience_scan_9e5a5e0f_u(t_99, t_98.f_1);
t_104 = ((t_98.f_0) | (x_103.f_0));
t_98 = Tstd_Tuple2_6768db79 { f_0: t_104, f_1: x_103.f_1 };
t_100 = (t_100).wrapping_add(1u64);
}
x_105 = t_98;
t_106 = x_105;
t_108 = 0u64;
t_109 = (x_88.f_2.len() as u64);
'l_L_110: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_108) >= (t_109)) as u8)) != 0 {
break 'l_L_110;
} else {
}
t_107 = x_88.f_2[__nm_ix(t_108)].clone();
t_111 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
x_112 = k_std_set_insert_d807bca6_u(t_111, t_106.f_1, t_107.f_1.clone());
{ let __nm_s = t_107.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_119 = Tstd_Tuple2_6768db79 { f_0: t_106.f_0, f_1: x_112 };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_113 = __f0;
x_114 = k_strata_kernel_audience_scan_9e5a5e0f_u(v_113, x_112);
t_115 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_116 = k_std_set_has_4580e789_u(t_115, a3.clone(), t_107.f_1);
t_117 = ((x_114.f_0) & (t_116));
t_118 = ((t_106.f_0) | (t_117));
r_119 = Tstd_Tuple2_6768db79 { f_0: t_118, f_1: x_114.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_106 = r_119;
t_108 = (t_108).wrapping_add(1u64);
}
if (t_106.f_0) != 0 {
r_150 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(a2)) };
} else {
t_120 = k_std_set_elements_f0e6db89(x_88.f_1);
t_123 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Grant { k_strata_kernel_audience_audience_class_afbfe261_u_l_121(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant>) };
t_124 = Arc::new(Vec::<Tstrata_types_Grant>::new());
t_125 = 0u64;
t_126 = (t_120.len() as u64);
'l_L_127: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_125) >= (t_126)) as u8)) != 0 {
break 'l_L_127;
} else {
}
{ let __v = (&*(t_123.clone()))(t_120[__nm_ix(t_125)].clone()); __nm_push("strata.kernel.audience.audience_class", &mut t_124, __v); }
t_125 = (t_125).wrapping_add(1u64);
}
x_128 = t_124;
t_129 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_146 = { let __c0 = t_106.f_1; let __c1 = a0; let __c2 = x_128; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_u_l_130(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_147 = k_std_set_elements_7ed4fff1(a3);
t_148 = k_std_array_filter_d7c58be7_u(t_146, t_147);
t_149 = k_std_set_of_array_d69bd383_u(t_129, t_148);
r_150 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C1(t_149)) };
}
r_151 = r_150;
}
r_152 = r_151;
}
r_153 = r_152;
}
_ => {
__nm_trap();
}
}
}
return r_153;
}

fn k_strata_kernel_audience_audience_class_afbfe261_u_k636a96d5__nm_init() -> Tstrata_kernel_audience_Fields {
return Tstrata_kernel_audience_Fields { v: Arc::new(__nm_Tstrata_kernel_audience_Fields::C0) };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u_k636a96d5() -> Tstrata_kernel_audience_Fields { __nm_konst(16483385359877918893u64, "k_strata_kernel_audience_audience_class_afbfe261_u_k636a96d5", k_strata_kernel_audience_audience_class_afbfe261_u_k636a96d5__nm_init) }

fn k_strata_kernel_audience_audience_class_afbfe261_u_k643d96e0__nm_init() -> Tstrata_types_ObjectAction {
return Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C0) };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u_k643d96e0() -> Tstrata_types_ObjectAction { __nm_konst(4202769851676356778u64, "k_strata_kernel_audience_audience_class_afbfe261_u_k643d96e0", k_strata_kernel_audience_audience_class_afbfe261_u_k643d96e0__nm_init) }

fn k_strata_kernel_audience_audience_class_afbfe261_u_kca038858__nm_init() -> Tstrata_kernel_audience_AudienceClass {
return Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C0) };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u_kca038858() -> Tstrata_kernel_audience_AudienceClass { __nm_konst(6308405921346810021u64, "k_strata_kernel_audience_audience_class_afbfe261_u_kca038858", k_strata_kernel_audience_audience_class_afbfe261_u_kca038858__nm_init) }

pub fn k_strata_kernel_audience_audience_class_afbfe261_u_l_121(mut a0: Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant {
let mut t_122: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
t_122 = k_strata_kernel_audience_audience_class_afbfe261_u_k643d96e0();
return Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(a0, t_122)) };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u_l_13(mut cp_15: Tstd_Set_ea0251ef, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_14: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
t_14 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
return k_std_set_has_8a7a6b7d_u(t_14, cp_15, a0.f_2);
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u_l_130(mut cp_134: Tstd_Set_a4e5261e, mut cp_141: Tstrata_types_TenantSchema, mut cp_143: Arc<Vec<Tstrata_types_Grant>>, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_131: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_132: u8 = 0u8;
let mut t_133: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_135: u8 = 0u8;
let mut t_142: Arc<dyn Fn(Tstrata_types_Grant) -> u8> = (Arc::new(|_p0: Tstrata_types_Grant| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> u8>);
let mut t_144: u8 = 0u8;
let mut t_145: u8 = 0u8;
t_131 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_132 = k_strata_types_RoleId_eq_72a603d0_u(a0.clone(), t_131);
t_133 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_135 = k_std_set_has_4580e789_u(t_133, cp_134, a0.clone());
t_142 = { let __c0 = cp_141; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Grant| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_u_l_136(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> u8>) };
t_144 = k_std_array_any_a914ffda_u(t_142, cp_143);
t_145 = ((t_135) | (t_144));
return ((t_132) | (t_145));
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u_l_136(mut cp_138: Tstrata_types_TenantSchema, mut cp_139: Tstrata_types_RoleId, mut a0: Tstrata_types_Grant) -> u8 {
let mut t_137: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_140: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_137 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_140 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(cp_138, cp_139);
return k_std_set_has_81408bc7_u(t_137, t_140, a0);
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u_l_44(mut a0: Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant {
let mut t_45: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
t_45 = k_strata_kernel_audience_audience_class_afbfe261_u_k643d96e0();
return Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(a0, t_45)) };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u_l_53(mut cp_57: Tstd_Set_a4e5261e, mut cp_64: Tstrata_types_TenantSchema, mut cp_66: Arc<Vec<Tstrata_types_Grant>>, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_54: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_55: u8 = 0u8;
let mut t_56: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_58: u8 = 0u8;
let mut t_65: Arc<dyn Fn(Tstrata_types_Grant) -> u8> = (Arc::new(|_p0: Tstrata_types_Grant| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> u8>);
let mut t_67: u8 = 0u8;
let mut t_68: u8 = 0u8;
t_54 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_55 = k_strata_types_RoleId_eq_72a603d0_u(a0.clone(), t_54);
t_56 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_58 = k_std_set_has_4580e789_u(t_56, cp_57, a0.clone());
t_65 = { let __c0 = cp_64; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Grant| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_u_l_59(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> u8>) };
t_67 = k_std_array_any_a914ffda_u(t_65, cp_66);
t_68 = ((t_58) | (t_67));
return ((t_55) | (t_68));
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u_l_59(mut cp_61: Tstrata_types_TenantSchema, mut cp_62: Tstrata_types_RoleId, mut a0: Tstrata_types_Grant) -> u8 {
let mut t_60: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_63: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_60 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_63 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(cp_61, cp_62);
return k_std_set_has_81408bc7_u(t_60, t_63, a0);
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u_l_90(mut cp_92: Tstd_Set_ea0251ef, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_91: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
t_91 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
return k_std_set_has_8a7a6b7d_u(t_91, cp_92, a0.f_2);
}

pub fn k_strata_kernel_audience_class_of_f13e367c(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_kernel_audience_Reading) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_kernel_audience_AudienceClass>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_audience_Reading| -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_kernel_audience_AudienceClass> { k_strata_kernel_audience_class_of_f13e367c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_audience_Reading) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_kernel_audience_AudienceClass>>) };
}

pub fn k_strata_kernel_audience_class_of_f13e367c_l_0(mut cp_5: Tstrata_types_TenantState, mut a0: Tstrata_kernel_audience_Reading) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_kernel_audience_AudienceClass> {
return { let __c0 = cp_5; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Tstrata_kernel_audience_AudienceClass { k_strata_kernel_audience_class_of_f13e367c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_kernel_audience_AudienceClass>) };
}

pub fn k_strata_kernel_audience_class_of_f13e367c_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_kernel_audience_Reading, mut a0: Tstrata_types_Principal) -> Tstrata_kernel_audience_AudienceClass {
let mut t_4: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
t_4 = k_strata_kernel_rules_roles_of_b70b3808_u(cp_2.clone(), a0.clone());
return k_strata_kernel_audience_audience_class_afbfe261_u(cp_2.f_5, cp_3, a0, t_4);
}

pub fn k_strata_kernel_audience_class_of_f13e367c_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_kernel_audience_Reading, mut a2: Tstrata_types_Principal) -> Tstrata_kernel_audience_AudienceClass {
let mut t_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
t_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a2.clone());
return k_strata_kernel_audience_audience_class_afbfe261_u(a0.f_5, a1, a2, t_0);
}

pub fn k_strata_kernel_audience_scan_9e5a5e0f_u(mut a0: Tstrata_types_Expr, mut a1: Tstd_Set_a4e5261e) -> Tstd_Tuple2_6768db79 {
let mut x_104: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>>);
let mut t_105: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut t_106: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
x_104 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> { k_strata_kernel_audience_scan_9e5a5e0f_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>>) };
t_105 = (&*(x_104))(a0);
t_106 = Tstd_Tuple2_6768db79 { f_0: 0u8, f_1: a1 };
return (&*(t_105))(t_106);
}

pub fn k_strata_kernel_audience_scan_9e5a5e0f_u_l_0(mut a0: Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> {
let mut slf: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>>);
slf = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> { k_strata_kernel_audience_scan_9e5a5e0f_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>>) };
return { let __c0 = a0; let __c1 = slf; (Arc::new(move |_a0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { k_strata_kernel_audience_scan_9e5a5e0f_u_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>) };
}

pub fn k_strata_kernel_audience_scan_9e5a5e0f_u_l_1(mut cp_2: Tstrata_types_Expr, mut cp_14: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>>, mut a0: Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79 {
let mut v_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_4: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Arc<String> = Arc::new(String::new());
let mut v_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_12: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_15: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_16: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_17: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_22: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_23: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_24: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_30: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_33: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_34: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_35: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_38: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_39: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_40: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_42: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_44: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_46: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_49: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_50: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_54: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_55: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_56: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_58: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_59: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_60: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_62: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_67: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_68: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_69: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_70: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_71: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_72: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_73: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_74: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_75: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_76: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_77: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_78: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_79: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_80: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_81: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_82: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_83: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_85: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_86: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_87: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_88: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_90: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_91: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_92: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_93: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_94: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_95: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_98: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_99: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_100: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_101: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_102: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut r_103: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
{ let __nm_s = cp_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_3 = __f0;
r_103 = a0;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_4 = __f0;
v_5 = __f1;
r_103 = a0;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_6 = __f0;
v_7 = __f1;
v_8 = __f2;
r_103 = a0;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_9 = __f0;
r_103 = a0;
}
__nm_Tstrata_types_Expr::C4 => {
r_103 = Tstd_Tuple2_6768db79 { f_0: 1u8, f_1: a0.f_1 };
}
__nm_Tstrata_types_Expr::C5 => {
r_103 = Tstd_Tuple2_6768db79 { f_0: 1u8, f_1: a0.f_1 };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_10 = __f0;
t_11 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_12 = k_std_set_insert_d807bca6_u(t_11, a0.f_1, v_10);
r_103 = Tstd_Tuple2_6768db79 { f_0: a0.f_0, f_1: t_12 };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_13 = __f0;
t_15 = (&*(cp_14))(v_13);
r_103 = (&*(t_15))(a0);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_16 = __f0;
t_17 = a0;
t_19 = 0u64;
t_20 = (v_16.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.audience.scan");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = v_16[__nm_ix(t_19)].clone();
t_22 = (&*(cp_14.clone()))(t_18);
t_17 = (&*(t_22))(t_17);
t_19 = (t_19).wrapping_add(1u64);
}
r_103 = t_17;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_23 = __f0;
t_24 = a0;
t_26 = 0u64;
t_27 = (v_23.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.audience.scan");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = v_23[__nm_ix(t_26)].clone();
t_29 = (&*(cp_14.clone()))(t_25);
t_24 = (&*(t_29))(t_24);
t_26 = (t_26).wrapping_add(1u64);
}
r_103 = t_24;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_30 = __f0;
v_31 = __f1;
v_32 = __f2;
t_33 = (&*(cp_14.clone()))(v_31);
x_34 = (&*(t_33))(a0);
t_35 = (&*(cp_14))(v_32);
r_103 = (&*(t_35))(x_34);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_36 = __f0;
v_37 = __f1;
t_38 = (&*(cp_14.clone()))(v_36);
x_39 = (&*(t_38))(a0);
t_40 = (&*(cp_14))(v_37);
r_103 = (&*(t_40))(x_39);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_41 = __f0;
t_42 = (&*(cp_14))(v_41);
r_103 = (&*(t_42))(a0);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_43 = __f0;
t_44 = (&*(cp_14))(v_43);
r_103 = (&*(t_44))(a0);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_45 = __f0;
t_46 = (&*(cp_14))(v_45);
r_103 = (&*(t_46))(a0);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_47 = __f0;
v_48 = __f1;
t_49 = (&*(cp_14.clone()))(v_47);
x_50 = (&*(t_49))(a0);
t_51 = (&*(cp_14))(v_48);
r_103 = (&*(t_51))(x_50);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_52 = __f0;
v_53 = __f1;
t_54 = (&*(cp_14.clone()))(v_52);
x_55 = (&*(t_54))(a0);
t_56 = (&*(cp_14))(v_53);
r_103 = (&*(t_56))(x_55);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_57 = __f0;
t_58 = (&*(cp_14))(v_57);
r_103 = (&*(t_58))(a0);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_59 = __f0;
t_60 = (&*(cp_14))(v_59);
r_103 = (&*(t_60))(a0);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_61 = __f0;
t_62 = (&*(cp_14))(v_61);
r_103 = (&*(t_62))(a0);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_63 = __f0;
v_64 = __f1;
v_65 = __f2;
v_66 = __f3;
t_67 = (&*(cp_14.clone()))(v_63);
x_68 = (&*(t_67))(a0);
t_69 = (&*(cp_14.clone()))(v_64);
x_70 = (&*(t_69))(x_68);
t_71 = (&*(cp_14.clone()))(v_65);
x_72 = (&*(t_71))(x_70);
t_73 = (&*(cp_14))(v_66);
r_103 = (&*(t_73))(x_72);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_74 = __f0;
v_75 = __f1;
v_76 = __f2;
t_77 = (&*(cp_14.clone()))(v_74);
x_78 = (&*(t_77))(a0);
t_79 = (&*(cp_14.clone()))(v_75);
x_80 = (&*(t_79))(x_78);
t_81 = (&*(cp_14))(v_76);
r_103 = (&*(t_81))(x_80);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_82 = __f0;
v_83 = __f1;
v_84 = __f2;
t_85 = (&*(cp_14.clone()))(v_83);
x_86 = (&*(t_85))(a0);
t_87 = (&*(cp_14))(v_84);
r_103 = (&*(t_87))(x_86);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_88 = __f0;
v_89 = __f1;
t_90 = (&*(cp_14.clone()))(v_88);
x_91 = (&*(t_90))(a0);
t_92 = (&*(cp_14))(v_89);
r_103 = (&*(t_92))(x_91);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_93 = __f0;
v_94 = __f1;
t_95 = (&*(cp_14))(v_94);
r_103 = (&*(t_95))(a0);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_96 = __f0;
v_97 = __f1;
t_98 = (&*(cp_14.clone()))(v_96);
x_99 = (&*(t_98))(a0);
t_100 = (&*(cp_14))(v_97);
r_103 = (&*(t_100))(x_99);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_101 = __f0;
t_102 = (&*(cp_14))(v_101);
r_103 = (&*(t_102))(a0);
}
_ => {
__nm_trap();
}
}
}
return r_103;
}

