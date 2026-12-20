#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_char_cyc_2::*;
use nmk_std_char_cyc_3::*;
use nmk_std_char_cyc_4::*;
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_int::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_aggregates_cyc_1::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_schema::*;
use nmk_strata_kernel_scoped::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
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
pub fn __nm_zero() -> Self { Tstrata_kernel_audience_Reading { v: Arc::new(__nm_Tstrata_kernel_audience_Reading::C0(Tstrata_types_QueryId { f_0: Arc::<str>::from("") })) } }
}

pub fn k_strata_kernel_audience_AudienceClass_is__f341b0cc(mut a0: Tstrata_kernel_audience_AudienceClass) -> u8 {
let mut v_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_1: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut r_2: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_audience_AudienceClass::C0 => {
r_2 = 1u8;
}
__nm_Tstrata_kernel_audience_AudienceClass::C1(__f0) => {
v_0 = __f0.clone();
r_2 = 1u8;
}
__nm_Tstrata_kernel_audience_AudienceClass::C2(__f0) => {
v_1 = __f0.clone();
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
let mut t_1: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_2: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut r_6: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_audience_AudienceClass::C0 => {
r_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("system"))) };
}
__nm_Tstrata_kernel_audience_AudienceClass::C1(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_2 = k_strata_kernel_json_set_31bb4736_u(t_1, v_0);
t_3 = k_strata_kernel_json_text_9f83c7e0(t_2);
t_4 = __nm_cat(&*(Arc::<str>::from("roles:")), &*(t_3));
r_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_4)) };
}
__nm_Tstrata_kernel_audience_AudienceClass::C2(__f0) => {
v_5 = __f0.clone();
r_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_audience_Footprint_add_agg_a11b32f4_u(mut a0: Tstrata_kernel_audience_Footprint, mut a1: Tstrata_types_QueryId, mut a2: Tstrata_types_AggregateId) -> Tstrata_kernel_audience_Footprint {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_3: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_4: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_5: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_8: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_9: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_10: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_11: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_12: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_17: u8 = 0u8;
let mut r_18: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_19: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_20: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut x_21: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_22: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_23: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_26: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut x_27: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_28: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_29: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_30: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_31: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_32: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_33: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_34: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_35: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_36: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_37: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_38: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_39: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_40: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_41: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_42: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_44: u8 = 0u8;
let mut t_45: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut t_46: Tstrata_kernel_audience_Fields = Tstrata_kernel_audience_Fields::__nm_zero();
let mut r_47: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut r_48: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_2 = t_0.f_8.clone();
t_3 = k_std_map_get_44a7418e_u(t_1, t_2, a1);
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
t_4 = a0.f_0.clone();
t_5 = a0.f_1.clone();
t_6 = a0.f_2.clone();
t_7 = a0.f_3.clone();
r_48 = Tstrata_kernel_audience_Footprint { f_0: t_4, f_1: t_5, f_2: t_6, f_3: t_7, f_4: 1u8 };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_8 = __f0.clone();
x_9 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_8.clone());
t_10 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
t_11 = t_10;
t_13 = 0u64;
t_14 = (x_9.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.audience.Footprint.add_aggregate");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = x_9[__nm_ix(t_13)].clone();
{ let __nm_s = t_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_16 = t_12.f_0.clone();
t_17 = k_strata_types_AggregateId_eq_ff20ac64_u(t_16, a2.clone());
if (t_17) != 0 {
r_18 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_12)) };
} else {
r_18 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}
r_20 = r_18;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_19 = __f0.clone();
r_20 = t_11;
}
_ => {
__nm_trap();
}
}
}
t_11 = r_20;
t_13 = (t_13).wrapping_add(1u64);
}
x_21 = t_11;
{ let __nm_s = x_21;
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_22 = a0.f_0.clone();
t_23 = a0.f_1.clone();
t_24 = a0.f_2.clone();
t_25 = a0.f_3.clone();
r_47 = Tstrata_kernel_audience_Footprint { f_0: t_22, f_1: t_23, f_2: t_24, f_3: t_25, f_4: 1u8 };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_26 = __f0.clone();
x_27 = k_strata_kernel_aggregates_declared_of_bb9a615b(v_8.clone());
t_28 = v_26.f_2.clone();
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_30 = x_27;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_29 = __f0.clone();
r_30 = { let mut __t = x_27; let __v = v_29; __nm_push("strata.kernel.audience.Footprint.add_aggregate", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_31 = r_30;
t_32 = v_26.f_3.clone();
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_34 = x_31;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_33 = __f0.clone();
r_34 = { let mut __t = x_31; let __v = v_33; __nm_push("strata.kernel.audience.Footprint.add_aggregate", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_35 = r_34;
t_36 = v_26.f_4.clone();
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_38 = x_35;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_37 = __f0.clone();
r_38 = { let mut __t = x_35; let __v = v_37; __nm_push("strata.kernel.audience.Footprint.add_aggregate", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_39 = r_38;
t_40 = a0.f_0.clone();
t_41 = a0.f_1.clone();
t_42 = a0.f_2.clone();
t_43 = a0.f_3.clone();
t_44 = a0.f_4.clone();
t_45 = Tstrata_kernel_audience_Footprint { f_0: t_40, f_1: t_41, f_2: t_42, f_3: t_43, f_4: t_44 };
t_46 = Tstrata_kernel_audience_Fields { v: Arc::new(__nm_Tstrata_kernel_audience_Fields::C1(x_39)) };
r_47 = k_strata_kernel_audience_Footprint_add_que_4e7c896c_u(t_45, v_8, t_46);
}
_ => {
__nm_trap();
}
}
}
r_48 = r_47;
}
_ => {
__nm_trap();
}
}
}
return r_48;
}

pub fn k_strata_kernel_audience_Footprint_add_obj_1459a138_u(mut a0: Tstrata_kernel_audience_Footprint, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_kernel_audience_Fields) -> Tstrata_kernel_audience_Footprint {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_3: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_4: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_5: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_8: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_10: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_11: u8 = 0u8;
let mut x_12: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_14: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_15: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut x_16: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_17: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_21: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_25: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_26: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_27: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_28: u8 = 0u8;
let mut t_29: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_30: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_31: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut r_34: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut r_35: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut x_36: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_37: u8 = 0u8;
let mut v_38: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_43: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut r_44: u8 = 0u8;
let mut x_45: u8 = 0u8;
let mut t_46: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_47: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_50: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_51: u64 = 0u64;
let mut t_52: u64 = 0u64;
let mut v_54: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_57: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut r_58: u8 = 0u8;
let mut x_59: u8 = 0u8;
let mut t_60: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_61: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_63: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut r_64: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut x_65: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_66: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_67: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_2 = t_0.f_1.clone();
t_3 = k_std_map_get_72d7be2b_u(t_1, t_2, a1.clone());
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_4 = a0.f_0.clone();
t_5 = a0.f_1.clone();
t_6 = a0.f_2.clone();
t_7 = a0.f_3.clone();
r_67 = Tstrata_kernel_audience_Footprint { f_0: t_4, f_1: t_5, f_2: t_6, f_3: t_7, f_4: 1u8 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_8 = __f0.clone();
t_9 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_10 = a0.f_1.clone();
t_11 = k_std_set_has_8a7a6b7d_u(t_9, t_10, a1.clone());
x_12 = ((t_11) ^ (1u8));
if (x_12) != 0 {
t_13 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_14 = a0.f_1.clone();
r_15 = k_std_set_insert_05310601_u(t_13, t_14, a1.clone());
} else {
r_15 = a0.f_1.clone();
}
x_16 = r_15;
if (x_12) != 0 {
t_17 = t_0.f_6.clone();
t_18 = k_std_map_values_8f64977d(t_17);
t_19 = a0.f_2.clone();
t_20 = t_19;
t_22 = 0u64;
t_23 = (t_18.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.audience.Footprint.add_object");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = t_18[__nm_ix(t_22)].clone();
t_25 = t_21.f_2.clone();
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_26 = __f0.clone();
r_28 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_26, a1.clone());
}
__nm_Tstrata_types_Resource::C1 => {
r_28 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_28 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_28 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_27 = __f0.clone();
r_28 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_29 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_30 = t_21.f_3.clone();
t_31 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_32 = k_std_set_has_996aac9e_u(t_29, t_30, t_31);
t_33 = ((r_28) & (t_32));
if (t_33) != 0 {
r_34 = { let mut __t = t_20; let __v = t_21; __nm_push("strata.kernel.audience.Footprint.add_object", &mut __t, __v); __t };
} else {
r_34 = t_20;
}
t_20 = r_34;
t_22 = (t_22).wrapping_add(1u64);
}
r_35 = t_20;
} else {
r_35 = a0.f_2.clone();
}
x_36 = r_35;
t_37 = a0.f_4.clone();
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_audience_Fields::C0 => {
r_44 = 0u8;
}
__nm_Tstrata_kernel_audience_Fields::C1(__f0) => {
v_38 = __f0.clone();
t_43 = { let __c0 = v_8.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_audience_Footprint_add_obj_1459a138_u_l_39(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
r_44 = k_std_array_any_5fb98682_u(t_43, v_38);
}
_ => {
__nm_trap();
}
}
}
x_45 = ((t_37) | (r_44));
t_46 = v_8.f_2.clone();
t_47 = k_std_map_entries_c5154c12(t_46);
t_48 = a0.f_3.clone();
t_49 = t_48;
t_51 = 0u64;
t_52 = (t_47.len() as u64);
'l_L_53: loop {
__nm_tick("strata.kernel.audience.Footprint.add_object");
if ((((t_51) >= (t_52)) as u8)) != 0 {
break 'l_L_53;
} else {
}
t_50 = t_47[__nm_ix(t_51)].clone();
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_audience_Fields::C0 => {
r_58 = 1u8;
}
__nm_Tstrata_kernel_audience_Fields::C1(__f0) => {
v_54 = __f0.clone();
t_57 = { let __c0 = t_50.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_audience_Footprint_add_obj_1459a138_u_l_55(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
r_58 = k_std_array_any_5fb98682_u(t_57, v_54);
}
_ => {
__nm_trap();
}
}
}
x_59 = r_58;
t_60 = t_50.f_1.clone();
if (x_59) != 0 {
t_61 = t_60.f_6.clone();
{ let __nm_s = t_61;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_63 = t_49;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_62 = __f0.clone();
r_63 = { let mut __t = t_49; let __v = v_62; __nm_push("strata.kernel.audience.Footprint.add_object", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_64 = r_63;
} else {
r_64 = t_49;
}
t_49 = r_64;
t_51 = (t_51).wrapping_add(1u64);
}
x_65 = t_49;
t_66 = a0.f_0.clone();
r_67 = Tstrata_kernel_audience_Footprint { f_0: t_66, f_1: x_16, f_2: x_36, f_3: x_65, f_4: x_45 };
}
_ => {
__nm_trap();
}
}
}
return r_67;
}

pub fn k_strata_kernel_audience_Footprint_add_obj_1459a138_u_l_39(mut cp_41: Tstd_Map_32c06dab, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_40: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_42: u8 = 0u8;
t_40 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_42 = k_std_map_has_e02d1ba1_u(t_40, cp_41, a0);
return ((t_42) ^ (1u8));
}

pub fn k_strata_kernel_audience_Footprint_add_obj_1459a138_u_l_55(mut cp_56: Tstrata_types_FieldId, mut a0: Tstrata_types_FieldId) -> u8 {
return k_strata_types_FieldId_eq_929a38f5_u(a0, cp_56);
}

pub fn k_strata_kernel_audience_Footprint_add_que_4e7c896c_u(mut a0: Tstrata_kernel_audience_Footprint, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_kernel_audience_Fields) -> Tstrata_kernel_audience_Footprint {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_3: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut r_6: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut t_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a0.f_1.clone();
t_2 = a0.f_2.clone();
t_3 = a1.f_2.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_6 = a0.f_3.clone();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_4 = __f0.clone();
t_5 = a0.f_3.clone();
r_6 = { let mut __t = t_5; let __v = v_4; __nm_push("strata.kernel.audience.Footprint.add_query", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_7 = a0.f_4.clone();
t_8 = Tstrata_kernel_audience_Footprint { f_0: t_0, f_1: t_1, f_2: t_2, f_3: r_6, f_4: t_7 };
t_9 = a1.f_1.clone();
return k_strata_kernel_audience_Footprint_add_obj_1459a138_u(t_8, t_9, a2);
}

pub fn k_strata_kernel_audience_Footprint_add_vie_5dc00858_u(mut a0: Tstrata_kernel_audience_Footprint, mut a1: Tstrata_types_ViewId) -> Tstrata_kernel_audience_Footprint {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_3: Tstd_Option_7596ef2f = Tstd_Option_7596ef2f::__nm_zero();
let mut t_4: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_5: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_8: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_9: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_ViewSection>> = Arc::new(Vec::new());
let mut t_11: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut t_12: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Tstd_Option_b8b0810d = Tstd_Option_b8b0810d::__nm_zero();
let mut t_17: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_18: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_19: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_20: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_21: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_22: Tstrata_kernel_audience_Fields = Tstrata_kernel_audience_Fields::__nm_zero();
let mut x_23: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut t_24: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_25: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_26: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_27: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_29: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_30: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut t_31: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_36: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_37: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_38: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_39: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_40: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_41: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_43: Tstrata_kernel_audience_Fields = Tstrata_kernel_audience_Fields::__nm_zero();
let mut r_44: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut r_45: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut r_46: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut r_47: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_48: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_49: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_50: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut r_51: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_2 = t_0.f_9.clone();
t_3 = k_std_map_get_da988c1c_u(t_1, t_2, a1);
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_7596ef2f::C0 => {
t_4 = a0.f_0.clone();
t_5 = a0.f_1.clone();
t_6 = a0.f_2.clone();
t_7 = a0.f_3.clone();
r_51 = Tstrata_kernel_audience_Footprint { f_0: t_4, f_1: t_5, f_2: t_6, f_3: t_7, f_4: 1u8 };
}
__nm_Tstd_Option_7596ef2f::C1(__f0) => {
v_8 = __f0.clone();
t_9 = v_8.f_3.clone();
t_10 = k_std_map_values_20b7eab2(t_9);
t_11 = a0;
t_13 = 0u64;
t_14 = (t_10.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.audience.Footprint.add_view");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_10[__nm_ix(t_13)].clone();
t_16 = t_12.f_5.clone();
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_b8b0810d::C0 => {
t_17 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_18 = t_0.f_8.clone();
t_19 = t_12.f_0.clone();
t_20 = k_std_map_get_44a7418e_u(t_17, t_18, t_19);
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_47 = Tstrata_kernel_audience_Footprint { f_4: 1u8, ..t_11 };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_21 = __f0.clone();
t_22 = Tstrata_kernel_audience_Fields { v: Arc::new(__nm_Tstrata_kernel_audience_Fields::C0) };
x_23 = k_strata_kernel_audience_Footprint_add_que_4e7c896c_u(t_11, v_21.clone(), t_22);
t_24 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_25 = t_0.f_1.clone();
t_26 = v_21.f_1.clone();
t_27 = k_std_map_get_72d7be2b_u(t_24, t_25, t_26);
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_46 = x_23;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_28 = __f0.clone();
t_29 = t_12.f_2.clone();
t_30 = x_23;
t_32 = 0u64;
t_33 = (t_29.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.audience.Footprint.add_view");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_29[__nm_ix(t_32)].clone();
t_35 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_36 = v_28.f_2.clone();
t_37 = k_std_map_get_57f6cd71_u(t_35, t_36, t_31);
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_45 = Tstrata_kernel_audience_Footprint { f_4: 1u8, ..t_30 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_38 = __f0.clone();
t_39 = v_38.f_2.clone();
t_40 = k_strata_kernel_types_FieldType_ref_target_01044950(t_39);
{ let __nm_s = t_40;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_44 = Tstrata_kernel_audience_Footprint { f_4: 1u8, ..t_30 };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_41 = __f0.clone();
t_42 = v_41.f_0.clone();
t_43 = Tstrata_kernel_audience_Fields { v: Arc::new(__nm_Tstrata_kernel_audience_Fields::C0) };
r_44 = k_strata_kernel_audience_Footprint_add_obj_1459a138_u(t_30, t_42, t_43);
}
_ => {
__nm_trap();
}
}
}
r_45 = r_44;
}
_ => {
__nm_trap();
}
}
}
t_30 = r_45;
t_32 = (t_32).wrapping_add(1u64);
}
r_46 = t_30;
}
_ => {
__nm_trap();
}
}
}
r_47 = r_46;
}
_ => {
__nm_trap();
}
}
}
r_50 = r_47;
}
__nm_Tstd_Option_b8b0810d::C1(__f0) => {
v_48 = __f0.clone();
t_49 = t_12.f_0.clone();
r_50 = k_strata_kernel_audience_Footprint_add_agg_a11b32f4_u(t_11, t_49, v_48);
}
_ => {
__nm_trap();
}
}
}
t_11 = r_50;
t_13 = (t_13).wrapping_add(1u64);
}
r_51 = t_11;
}
_ => {
__nm_trap();
}
}
}
return r_51;
}

pub fn k_strata_kernel_audience_Footprint_new_9f17a39d(mut a0: Tstrata_types_TenantSchema) -> Tstrata_kernel_audience_Footprint {
let mut t_0: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
t_0 = k_std_set_empty_a40026b3();
t_1 = Arc::new(Vec::<Tstrata_types_PolicyDef>::new());
t_2 = Arc::new(Vec::<Tstrata_types_Expr>::new());
return Tstrata_kernel_audience_Footprint { f_0: a0, f_1: t_0, f_2: t_1, f_3: t_2, f_4: 0u8 };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_kernel_audience_Reading) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_audience_Reading| -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass>> { k_strata_kernel_audience_audience_class_afbfe261_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_audience_Reading) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass>>>) };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_0(mut cp_196: Tstrata_types_TenantSchema, mut a0: Tstrata_kernel_audience_Reading) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass>> {
return { let __c0 = cp_196; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass> { k_strata_kernel_audience_audience_class_afbfe261_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass>>) };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_1(mut cp_194: Tstrata_types_TenantSchema, mut cp_195: Tstrata_kernel_audience_Reading, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass> {
return { let __c0 = a0; let __c1 = cp_194; let __c2 = cp_195; (Arc::new(move |_a0: Tstd_Set_a4e5261e| -> Tstrata_kernel_audience_AudienceClass { k_strata_kernel_audience_audience_class_afbfe261_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass>) };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_115(mut cp_117: Tstd_Set_ea0251ef, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_116: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
t_116 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_118 = a0.f_2.clone();
return k_std_set_has_8a7a6b7d_u(t_116, cp_117, t_118);
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_161(mut a0: Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant {
let mut t_162: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
t_162 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C0) };
return Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(a0, t_162)) };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_170(mut cp_174: Tstd_Set_a4e5261e, mut cp_181: Tstrata_types_TenantSchema, mut cp_183: Arc<Vec<Tstrata_types_Grant>>, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_171: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_172: u8 = 0u8;
let mut t_173: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_175: u8 = 0u8;
let mut t_182: Arc<dyn Fn(Tstrata_types_Grant) -> u8> = (Arc::new(|_p0: Tstrata_types_Grant| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> u8>);
let mut t_184: u8 = 0u8;
let mut t_185: u8 = 0u8;
t_171 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_172 = k_strata_types_RoleId_eq_72a603d0_u(a0.clone(), t_171);
t_173 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_175 = k_std_set_has_4580e789_u(t_173, cp_174, a0.clone());
t_182 = { let __c0 = cp_181; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Grant| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_l_176(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> u8>) };
t_184 = k_std_array_any_a914ffda_u(t_182, cp_183);
t_185 = ((t_175) | (t_184));
return ((t_172) | (t_185));
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_176(mut cp_178: Tstrata_types_TenantSchema, mut cp_179: Tstrata_types_RoleId, mut a0: Tstrata_types_Grant) -> u8 {
let mut t_177: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_180: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_177 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_180 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(cp_178, cp_179);
return k_std_set_has_81408bc7_u(t_177, t_180, a0);
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_2(mut cp_3: Tstrata_types_Principal, mut cp_4: Tstrata_types_TenantSchema, mut cp_6: Tstrata_kernel_audience_Reading, mut a0: Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass {
let mut x_5: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_7: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_9: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_10: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_11: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_12: Tstrata_kernel_audience_Fields = Tstrata_kernel_audience_Fields::__nm_zero();
let mut r_13: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_14: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_15: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_16: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_17: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut x_18: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut t_19: u8 = 0u8;
let mut v_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_25: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut t_26: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut r_27: u8 = 0u8;
let mut t_28: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_29: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_30: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_31: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_36: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_37: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut x_41: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_42: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_43: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_44: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_45: u64 = 0u64;
let mut t_46: u64 = 0u64;
let mut t_48: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_49: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_50: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut x_51: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_52: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_53: u8 = 0u8;
let mut v_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_55: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut t_58: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_59: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_60: u8 = 0u8;
let mut t_61: u8 = 0u8;
let mut t_62: u8 = 0u8;
let mut r_63: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_64: u8 = 0u8;
let mut t_65: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_66: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_69: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Grant { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant>);
let mut t_70: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_71: u64 = 0u64;
let mut t_72: u64 = 0u64;
let mut x_74: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_75: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_92: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_93: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_94: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_95: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_96: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_97: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_98: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut v_99: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_100: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_101: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_102: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_103: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_104: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_105: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_106: Tstrata_kernel_audience_Fields = Tstrata_kernel_audience_Fields::__nm_zero();
let mut r_107: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_108: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_109: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_110: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_111: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut x_112: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut t_113: u8 = 0u8;
let mut v_114: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_119: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut t_120: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut r_121: u8 = 0u8;
let mut t_122: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_123: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_124: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_125: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_126: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_127: u64 = 0u64;
let mut t_128: u64 = 0u64;
let mut t_130: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_131: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_132: u8 = 0u8;
let mut t_133: u8 = 0u8;
let mut t_134: u8 = 0u8;
let mut x_135: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_136: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_137: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_138: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_139: u64 = 0u64;
let mut t_140: u64 = 0u64;
let mut t_142: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_143: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_144: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut x_145: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_146: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_147: u8 = 0u8;
let mut v_148: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_149: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_150: u8 = 0u8;
let mut t_151: u8 = 0u8;
let mut t_152: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_153: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_154: u8 = 0u8;
let mut t_155: u8 = 0u8;
let mut t_156: u8 = 0u8;
let mut r_157: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_158: u8 = 0u8;
let mut t_159: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_160: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_163: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Grant { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant>);
let mut t_164: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_165: u64 = 0u64;
let mut t_166: u64 = 0u64;
let mut x_168: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_169: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_186: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_187: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_188: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_189: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_190: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_191: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_192: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_193: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
{ let __nm_s = cp_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_193 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
x_5 = k_strata_kernel_audience_Footprint_new_9f17a39d(cp_4.clone());
{ let __nm_s = cp_6;
match &*__nm_s.v {
__nm_Tstrata_kernel_audience_Reading::C0(__f0) => {
v_7 = __f0.clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_9 = cp_4.f_8.clone();
t_10 = k_std_map_get_44a7418e_u(t_8, t_9, v_7);
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_13 = Tstrata_kernel_audience_Footprint { f_4: 1u8, ..x_5 };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_11 = __f0.clone();
t_12 = Tstrata_kernel_audience_Fields { v: Arc::new(__nm_Tstrata_kernel_audience_Fields::C0) };
r_13 = k_strata_kernel_audience_Footprint_add_que_4e7c896c_u(x_5, v_11, t_12);
}
_ => {
__nm_trap();
}
}
}
r_17 = r_13;
}
__nm_Tstrata_kernel_audience_Reading::C1(__f0) => {
v_14 = __f0.clone();
r_17 = k_strata_kernel_audience_Footprint_add_vie_5dc00858_u(x_5, v_14);
}
__nm_Tstrata_kernel_audience_Reading::C2(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_17 = k_strata_kernel_audience_Footprint_add_agg_a11b32f4_u(x_5, v_15, v_16);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
t_19 = x_18.f_4.clone();
if (t_19) != 0 {
r_98 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(cp_3)) };
} else {
{ let __nm_s = cp_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_27 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_27 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_20 = __f0.clone();
t_25 = { let __c0 = x_18.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_l_21(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_26 = k_strata_kernel_scoped_of_8d431571_u(cp_4.clone(), v_20);
r_27 = k_std_array_any_e06f10a6_u(t_25, t_26);
}
_ => {
__nm_trap();
}
}
}
if (r_27) != 0 {
r_97 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(cp_3)) };
} else {
t_28 = x_18.f_3.clone();
t_29 = k_std_set_empty_1c7e9b02();
t_30 = Tstd_Tuple2_6768db79 { f_0: 0u8, f_1: t_29 };
t_31 = t_30;
t_33 = 0u64;
t_34 = (t_28.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = t_28[__nm_ix(t_33)].clone();
t_36 = t_31.f_1.clone();
x_37 = k_strata_kernel_audience_scan_9e5a5e0f_u(t_32, t_36);
t_38 = t_31.f_0.clone();
t_39 = x_37.f_0.clone();
t_40 = ((t_38) | (t_39));
t_31 = Tstd_Tuple2_6768db79 { f_0: t_40, ..x_37 };
t_33 = (t_33).wrapping_add(1u64);
}
x_41 = t_31;
t_42 = x_18.f_2.clone();
t_43 = x_41;
t_45 = 0u64;
t_46 = (t_42.len() as u64);
'l_L_47: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_45) >= (t_46)) as u8)) != 0 {
break 'l_L_47;
} else {
}
t_44 = t_42[__nm_ix(t_45)].clone();
t_48 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_49 = t_43.f_1.clone();
t_50 = t_44.f_1.clone();
x_51 = k_std_set_insert_d807bca6_u(t_48, t_49, t_50);
t_52 = t_44.f_4.clone();
{ let __nm_s = t_52;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_53 = t_43.f_0.clone();
r_63 = Tstd_Tuple2_6768db79 { f_0: t_53, f_1: x_51 };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_54 = __f0.clone();
x_55 = k_strata_kernel_audience_scan_9e5a5e0f_u(v_54, x_51);
t_56 = t_43.f_0.clone();
t_57 = x_55.f_0.clone();
t_58 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_59 = t_44.f_1.clone();
t_60 = k_std_set_has_4580e789_u(t_58, a0.clone(), t_59);
t_61 = ((t_57) & (t_60));
t_62 = ((t_56) | (t_61));
r_63 = Tstd_Tuple2_6768db79 { f_0: t_62, ..x_55 };
}
_ => {
__nm_trap();
}
}
}
t_43 = r_63;
t_45 = (t_45).wrapping_add(1u64);
}
t_64 = t_43.f_0.clone();
if (t_64) != 0 {
r_96 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(cp_3)) };
} else {
t_65 = x_18.f_1.clone();
t_66 = k_std_set_elements_f0e6db89(t_65);
t_69 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Grant { k_strata_kernel_audience_audience_class_afbfe261_l_67(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant>) };
t_70 = Arc::new(Vec::<Tstrata_types_Grant>::new());
t_71 = 0u64;
t_72 = (t_66.len() as u64);
'l_L_73: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_71) >= (t_72)) as u8)) != 0 {
break 'l_L_73;
} else {
}
{ let __v = (&*(t_69.clone()))(t_66[__nm_ix(t_71)].clone()); __nm_push("strata.kernel.audience.audience_class", &mut t_70, __v); }
t_71 = (t_71).wrapping_add(1u64);
}
x_74 = t_70;
t_75 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_92 = { let __c0 = t_43.f_1.clone(); let __c1 = cp_4; let __c2 = x_74; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_l_76(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_93 = k_std_set_elements_7ed4fff1(a0);
t_94 = k_std_array_filter_d7c58be7_u(t_92, t_93);
t_95 = k_std_set_of_array_d69bd383_u(t_75, t_94);
r_96 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C1(t_95)) };
}
r_97 = r_96;
}
r_98 = r_97;
}
r_193 = r_98;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_99 = __f0.clone();
x_100 = k_strata_kernel_audience_Footprint_new_9f17a39d(cp_4.clone());
{ let __nm_s = cp_6;
match &*__nm_s.v {
__nm_Tstrata_kernel_audience_Reading::C0(__f0) => {
v_101 = __f0.clone();
t_102 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_103 = cp_4.f_8.clone();
t_104 = k_std_map_get_44a7418e_u(t_102, t_103, v_101);
{ let __nm_s = t_104;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_107 = Tstrata_kernel_audience_Footprint { f_4: 1u8, ..x_100 };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_105 = __f0.clone();
t_106 = Tstrata_kernel_audience_Fields { v: Arc::new(__nm_Tstrata_kernel_audience_Fields::C0) };
r_107 = k_strata_kernel_audience_Footprint_add_que_4e7c896c_u(x_100, v_105, t_106);
}
_ => {
__nm_trap();
}
}
}
r_111 = r_107;
}
__nm_Tstrata_kernel_audience_Reading::C1(__f0) => {
v_108 = __f0.clone();
r_111 = k_strata_kernel_audience_Footprint_add_vie_5dc00858_u(x_100, v_108);
}
__nm_Tstrata_kernel_audience_Reading::C2(__f0, __f1) => {
v_109 = __f0.clone();
v_110 = __f1.clone();
r_111 = k_strata_kernel_audience_Footprint_add_agg_a11b32f4_u(x_100, v_109, v_110);
}
_ => {
__nm_trap();
}
}
}
x_112 = r_111;
t_113 = x_112.f_4.clone();
if (t_113) != 0 {
r_192 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(cp_3)) };
} else {
{ let __nm_s = cp_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_121 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_121 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_114 = __f0.clone();
t_119 = { let __c0 = x_112.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_l_115(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_120 = k_strata_kernel_scoped_of_8d431571_u(cp_4.clone(), v_114);
r_121 = k_std_array_any_e06f10a6_u(t_119, t_120);
}
_ => {
__nm_trap();
}
}
}
if (r_121) != 0 {
r_191 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(cp_3)) };
} else {
t_122 = x_112.f_3.clone();
t_123 = k_std_set_empty_1c7e9b02();
t_124 = Tstd_Tuple2_6768db79 { f_0: 0u8, f_1: t_123 };
t_125 = t_124;
t_127 = 0u64;
t_128 = (t_122.len() as u64);
'l_L_129: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_127) >= (t_128)) as u8)) != 0 {
break 'l_L_129;
} else {
}
t_126 = t_122[__nm_ix(t_127)].clone();
t_130 = t_125.f_1.clone();
x_131 = k_strata_kernel_audience_scan_9e5a5e0f_u(t_126, t_130);
t_132 = t_125.f_0.clone();
t_133 = x_131.f_0.clone();
t_134 = ((t_132) | (t_133));
t_125 = Tstd_Tuple2_6768db79 { f_0: t_134, ..x_131 };
t_127 = (t_127).wrapping_add(1u64);
}
x_135 = t_125;
t_136 = x_112.f_2.clone();
t_137 = x_135;
t_139 = 0u64;
t_140 = (t_136.len() as u64);
'l_L_141: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_139) >= (t_140)) as u8)) != 0 {
break 'l_L_141;
} else {
}
t_138 = t_136[__nm_ix(t_139)].clone();
t_142 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_143 = t_137.f_1.clone();
t_144 = t_138.f_1.clone();
x_145 = k_std_set_insert_d807bca6_u(t_142, t_143, t_144);
t_146 = t_138.f_4.clone();
{ let __nm_s = t_146;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_147 = t_137.f_0.clone();
r_157 = Tstd_Tuple2_6768db79 { f_0: t_147, f_1: x_145 };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_148 = __f0.clone();
x_149 = k_strata_kernel_audience_scan_9e5a5e0f_u(v_148, x_145);
t_150 = t_137.f_0.clone();
t_151 = x_149.f_0.clone();
t_152 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_153 = t_138.f_1.clone();
t_154 = k_std_set_has_4580e789_u(t_152, a0.clone(), t_153);
t_155 = ((t_151) & (t_154));
t_156 = ((t_150) | (t_155));
r_157 = Tstd_Tuple2_6768db79 { f_0: t_156, ..x_149 };
}
_ => {
__nm_trap();
}
}
}
t_137 = r_157;
t_139 = (t_139).wrapping_add(1u64);
}
t_158 = t_137.f_0.clone();
if (t_158) != 0 {
r_190 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(cp_3)) };
} else {
t_159 = x_112.f_1.clone();
t_160 = k_std_set_elements_f0e6db89(t_159);
t_163 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Grant { k_strata_kernel_audience_audience_class_afbfe261_l_161(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant>) };
t_164 = Arc::new(Vec::<Tstrata_types_Grant>::new());
t_165 = 0u64;
t_166 = (t_160.len() as u64);
'l_L_167: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_165) >= (t_166)) as u8)) != 0 {
break 'l_L_167;
} else {
}
{ let __v = (&*(t_163.clone()))(t_160[__nm_ix(t_165)].clone()); __nm_push("strata.kernel.audience.audience_class", &mut t_164, __v); }
t_165 = (t_165).wrapping_add(1u64);
}
x_168 = t_164;
t_169 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_186 = { let __c0 = t_137.f_1.clone(); let __c1 = cp_4; let __c2 = x_168; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_l_170(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_187 = k_std_set_elements_7ed4fff1(a0);
t_188 = k_std_array_filter_d7c58be7_u(t_186, t_187);
t_189 = k_std_set_of_array_d69bd383_u(t_169, t_188);
r_190 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C1(t_189)) };
}
r_191 = r_190;
}
r_192 = r_191;
}
r_193 = r_192;
}
_ => {
__nm_trap();
}
}
}
return r_193;
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_21(mut cp_23: Tstd_Set_ea0251ef, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_22: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
t_22 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_24 = a0.f_2.clone();
return k_std_set_has_8a7a6b7d_u(t_22, cp_23, t_24);
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_67(mut a0: Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant {
let mut t_68: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
t_68 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C0) };
return Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(a0, t_68)) };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_76(mut cp_80: Tstd_Set_a4e5261e, mut cp_87: Tstrata_types_TenantSchema, mut cp_89: Arc<Vec<Tstrata_types_Grant>>, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_77: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_78: u8 = 0u8;
let mut t_79: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_81: u8 = 0u8;
let mut t_88: Arc<dyn Fn(Tstrata_types_Grant) -> u8> = (Arc::new(|_p0: Tstrata_types_Grant| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> u8>);
let mut t_90: u8 = 0u8;
let mut t_91: u8 = 0u8;
t_77 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_78 = k_strata_types_RoleId_eq_72a603d0_u(a0.clone(), t_77);
t_79 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_81 = k_std_set_has_4580e789_u(t_79, cp_80, a0.clone());
t_88 = { let __c0 = cp_87; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Grant| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_l_82(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> u8>) };
t_90 = k_std_array_any_a914ffda_u(t_88, cp_89);
t_91 = ((t_81) | (t_90));
return ((t_78) | (t_91));
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_l_82(mut cp_84: Tstrata_types_TenantSchema, mut cp_85: Tstrata_types_RoleId, mut a0: Tstrata_types_Grant) -> u8 {
let mut t_83: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_86: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_83 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_86 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(cp_84, cp_85);
return k_std_set_has_81408bc7_u(t_83, t_86, a0);
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_audience_Reading, mut a2: Tstrata_types_Principal, mut a3: Tstd_Set_a4e5261e) -> Tstrata_kernel_audience_AudienceClass {
let mut x_0: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_1: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_4: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_5: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_6: Tstrata_kernel_audience_Fields = Tstrata_kernel_audience_Fields::__nm_zero();
let mut r_7: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_8: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_9: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_10: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_11: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut x_12: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut t_13: u8 = 0u8;
let mut v_14: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_19: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut t_20: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut r_21: u8 = 0u8;
let mut t_22: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_23: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_24: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_25: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_30: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_31: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut x_35: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_37: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_38: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut t_42: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_43: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_44: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut x_45: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_46: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_47: u8 = 0u8;
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_49: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_50: u8 = 0u8;
let mut t_51: u8 = 0u8;
let mut t_52: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_53: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_54: u8 = 0u8;
let mut t_55: u8 = 0u8;
let mut t_56: u8 = 0u8;
let mut r_57: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_58: u8 = 0u8;
let mut t_59: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_60: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_63: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Grant { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant>);
let mut t_64: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_65: u64 = 0u64;
let mut t_66: u64 = 0u64;
let mut x_68: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_69: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_86: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_87: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_88: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_89: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_90: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_91: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_92: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut v_93: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_94: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_95: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_96: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_97: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_98: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_99: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_100: Tstrata_kernel_audience_Fields = Tstrata_kernel_audience_Fields::__nm_zero();
let mut r_101: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut v_102: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_103: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_104: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_105: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut x_106: Tstrata_kernel_audience_Footprint = Tstrata_kernel_audience_Footprint::__nm_zero();
let mut t_107: u8 = 0u8;
let mut v_108: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_113: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut t_114: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut r_115: u8 = 0u8;
let mut t_116: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_117: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_118: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_119: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_120: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_121: u64 = 0u64;
let mut t_122: u64 = 0u64;
let mut t_124: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_125: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_126: u8 = 0u8;
let mut t_127: u8 = 0u8;
let mut t_128: u8 = 0u8;
let mut x_129: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_130: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_131: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_132: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_133: u64 = 0u64;
let mut t_134: u64 = 0u64;
let mut t_136: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_137: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_138: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut x_139: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_140: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_141: u8 = 0u8;
let mut v_142: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_143: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_144: u8 = 0u8;
let mut t_145: u8 = 0u8;
let mut t_146: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_147: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_148: u8 = 0u8;
let mut t_149: u8 = 0u8;
let mut t_150: u8 = 0u8;
let mut r_151: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_152: u8 = 0u8;
let mut t_153: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_154: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_157: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Grant { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant>);
let mut t_158: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_159: u64 = 0u64;
let mut t_160: u64 = 0u64;
let mut x_162: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_163: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_180: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_181: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_182: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_183: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_184: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_185: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_186: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
let mut r_187: Tstrata_kernel_audience_AudienceClass = Tstrata_kernel_audience_AudienceClass::__nm_zero();
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_187 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
x_0 = k_strata_kernel_audience_Footprint_new_9f17a39d(a0.clone());
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_audience_Reading::C0(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_3 = a0.f_8.clone();
t_4 = k_std_map_get_44a7418e_u(t_2, t_3, v_1);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_7 = Tstrata_kernel_audience_Footprint { f_4: 1u8, ..x_0 };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_5 = __f0.clone();
t_6 = Tstrata_kernel_audience_Fields { v: Arc::new(__nm_Tstrata_kernel_audience_Fields::C0) };
r_7 = k_strata_kernel_audience_Footprint_add_que_4e7c896c_u(x_0, v_5, t_6);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_7;
}
__nm_Tstrata_kernel_audience_Reading::C1(__f0) => {
v_8 = __f0.clone();
r_11 = k_strata_kernel_audience_Footprint_add_vie_5dc00858_u(x_0, v_8);
}
__nm_Tstrata_kernel_audience_Reading::C2(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
r_11 = k_strata_kernel_audience_Footprint_add_agg_a11b32f4_u(x_0, v_9, v_10);
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
t_13 = x_12.f_4.clone();
if (t_13) != 0 {
r_92 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(a2)) };
} else {
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_21 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_21 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_14 = __f0.clone();
t_19 = { let __c0 = x_12.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_u_l_15(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_20 = k_strata_kernel_scoped_of_8d431571_u(a0.clone(), v_14);
r_21 = k_std_array_any_e06f10a6_u(t_19, t_20);
}
_ => {
__nm_trap();
}
}
}
if (r_21) != 0 {
r_91 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(a2)) };
} else {
t_22 = x_12.f_3.clone();
t_23 = k_std_set_empty_1c7e9b02();
t_24 = Tstd_Tuple2_6768db79 { f_0: 0u8, f_1: t_23 };
t_25 = t_24;
t_27 = 0u64;
t_28 = (t_22.len() as u64);
'l_L_29: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
t_26 = t_22[__nm_ix(t_27)].clone();
t_30 = t_25.f_1.clone();
x_31 = k_strata_kernel_audience_scan_9e5a5e0f_u(t_26, t_30);
t_32 = t_25.f_0.clone();
t_33 = x_31.f_0.clone();
t_34 = ((t_32) | (t_33));
t_25 = Tstd_Tuple2_6768db79 { f_0: t_34, ..x_31 };
t_27 = (t_27).wrapping_add(1u64);
}
x_35 = t_25;
t_36 = x_12.f_2.clone();
t_37 = x_35;
t_39 = 0u64;
t_40 = (t_36.len() as u64);
'l_L_41: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = t_36[__nm_ix(t_39)].clone();
t_42 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_43 = t_37.f_1.clone();
t_44 = t_38.f_1.clone();
x_45 = k_std_set_insert_d807bca6_u(t_42, t_43, t_44);
t_46 = t_38.f_4.clone();
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_47 = t_37.f_0.clone();
r_57 = Tstd_Tuple2_6768db79 { f_0: t_47, f_1: x_45 };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_48 = __f0.clone();
x_49 = k_strata_kernel_audience_scan_9e5a5e0f_u(v_48, x_45);
t_50 = t_37.f_0.clone();
t_51 = x_49.f_0.clone();
t_52 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_53 = t_38.f_1.clone();
t_54 = k_std_set_has_4580e789_u(t_52, a3.clone(), t_53);
t_55 = ((t_51) & (t_54));
t_56 = ((t_50) | (t_55));
r_57 = Tstd_Tuple2_6768db79 { f_0: t_56, ..x_49 };
}
_ => {
__nm_trap();
}
}
}
t_37 = r_57;
t_39 = (t_39).wrapping_add(1u64);
}
t_58 = t_37.f_0.clone();
if (t_58) != 0 {
r_90 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(a2)) };
} else {
t_59 = x_12.f_1.clone();
t_60 = k_std_set_elements_f0e6db89(t_59);
t_63 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Grant { k_strata_kernel_audience_audience_class_afbfe261_u_l_61(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant>) };
t_64 = Arc::new(Vec::<Tstrata_types_Grant>::new());
t_65 = 0u64;
t_66 = (t_60.len() as u64);
'l_L_67: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_65) >= (t_66)) as u8)) != 0 {
break 'l_L_67;
} else {
}
{ let __v = (&*(t_63.clone()))(t_60[__nm_ix(t_65)].clone()); __nm_push("strata.kernel.audience.audience_class", &mut t_64, __v); }
t_65 = (t_65).wrapping_add(1u64);
}
x_68 = t_64;
t_69 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_86 = { let __c0 = t_37.f_1.clone(); let __c1 = a0; let __c2 = x_68; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_u_l_70(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_87 = k_std_set_elements_7ed4fff1(a3);
t_88 = k_std_array_filter_d7c58be7_u(t_86, t_87);
t_89 = k_std_set_of_array_d69bd383_u(t_69, t_88);
r_90 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C1(t_89)) };
}
r_91 = r_90;
}
r_92 = r_91;
}
r_187 = r_92;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_93 = __f0.clone();
x_94 = k_strata_kernel_audience_Footprint_new_9f17a39d(a0.clone());
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_audience_Reading::C0(__f0) => {
v_95 = __f0.clone();
t_96 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_97 = a0.f_8.clone();
t_98 = k_std_map_get_44a7418e_u(t_96, t_97, v_95);
{ let __nm_s = t_98;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_101 = Tstrata_kernel_audience_Footprint { f_4: 1u8, ..x_94 };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_99 = __f0.clone();
t_100 = Tstrata_kernel_audience_Fields { v: Arc::new(__nm_Tstrata_kernel_audience_Fields::C0) };
r_101 = k_strata_kernel_audience_Footprint_add_que_4e7c896c_u(x_94, v_99, t_100);
}
_ => {
__nm_trap();
}
}
}
r_105 = r_101;
}
__nm_Tstrata_kernel_audience_Reading::C1(__f0) => {
v_102 = __f0.clone();
r_105 = k_strata_kernel_audience_Footprint_add_vie_5dc00858_u(x_94, v_102);
}
__nm_Tstrata_kernel_audience_Reading::C2(__f0, __f1) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
r_105 = k_strata_kernel_audience_Footprint_add_agg_a11b32f4_u(x_94, v_103, v_104);
}
_ => {
__nm_trap();
}
}
}
x_106 = r_105;
t_107 = x_106.f_4.clone();
if (t_107) != 0 {
r_186 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(a2)) };
} else {
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_115 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_115 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_108 = __f0.clone();
t_113 = { let __c0 = x_106.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_u_l_109(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_114 = k_strata_kernel_scoped_of_8d431571_u(a0.clone(), v_108);
r_115 = k_std_array_any_e06f10a6_u(t_113, t_114);
}
_ => {
__nm_trap();
}
}
}
if (r_115) != 0 {
r_185 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(a2)) };
} else {
t_116 = x_106.f_3.clone();
t_117 = k_std_set_empty_1c7e9b02();
t_118 = Tstd_Tuple2_6768db79 { f_0: 0u8, f_1: t_117 };
t_119 = t_118;
t_121 = 0u64;
t_122 = (t_116.len() as u64);
'l_L_123: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_121) >= (t_122)) as u8)) != 0 {
break 'l_L_123;
} else {
}
t_120 = t_116[__nm_ix(t_121)].clone();
t_124 = t_119.f_1.clone();
x_125 = k_strata_kernel_audience_scan_9e5a5e0f_u(t_120, t_124);
t_126 = t_119.f_0.clone();
t_127 = x_125.f_0.clone();
t_128 = ((t_126) | (t_127));
t_119 = Tstd_Tuple2_6768db79 { f_0: t_128, ..x_125 };
t_121 = (t_121).wrapping_add(1u64);
}
x_129 = t_119;
t_130 = x_106.f_2.clone();
t_131 = x_129;
t_133 = 0u64;
t_134 = (t_130.len() as u64);
'l_L_135: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_133) >= (t_134)) as u8)) != 0 {
break 'l_L_135;
} else {
}
t_132 = t_130[__nm_ix(t_133)].clone();
t_136 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_137 = t_131.f_1.clone();
t_138 = t_132.f_1.clone();
x_139 = k_std_set_insert_d807bca6_u(t_136, t_137, t_138);
t_140 = t_132.f_4.clone();
{ let __nm_s = t_140;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_141 = t_131.f_0.clone();
r_151 = Tstd_Tuple2_6768db79 { f_0: t_141, f_1: x_139 };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_142 = __f0.clone();
x_143 = k_strata_kernel_audience_scan_9e5a5e0f_u(v_142, x_139);
t_144 = t_131.f_0.clone();
t_145 = x_143.f_0.clone();
t_146 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_147 = t_132.f_1.clone();
t_148 = k_std_set_has_4580e789_u(t_146, a3.clone(), t_147);
t_149 = ((t_145) & (t_148));
t_150 = ((t_144) | (t_149));
r_151 = Tstd_Tuple2_6768db79 { f_0: t_150, ..x_143 };
}
_ => {
__nm_trap();
}
}
}
t_131 = r_151;
t_133 = (t_133).wrapping_add(1u64);
}
t_152 = t_131.f_0.clone();
if (t_152) != 0 {
r_184 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C2(a2)) };
} else {
t_153 = x_106.f_1.clone();
t_154 = k_std_set_elements_f0e6db89(t_153);
t_157 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Grant { k_strata_kernel_audience_audience_class_afbfe261_u_l_155(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant>) };
t_158 = Arc::new(Vec::<Tstrata_types_Grant>::new());
t_159 = 0u64;
t_160 = (t_154.len() as u64);
'l_L_161: loop {
__nm_tick("strata.kernel.audience.audience_class");
if ((((t_159) >= (t_160)) as u8)) != 0 {
break 'l_L_161;
} else {
}
{ let __v = (&*(t_157.clone()))(t_154[__nm_ix(t_159)].clone()); __nm_push("strata.kernel.audience.audience_class", &mut t_158, __v); }
t_159 = (t_159).wrapping_add(1u64);
}
x_162 = t_158;
t_163 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_180 = { let __c0 = t_131.f_1.clone(); let __c1 = a0; let __c2 = x_162; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_u_l_164(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_181 = k_std_set_elements_7ed4fff1(a3);
t_182 = k_std_array_filter_d7c58be7_u(t_180, t_181);
t_183 = k_std_set_of_array_d69bd383_u(t_163, t_182);
r_184 = Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C1(t_183)) };
}
r_185 = r_184;
}
r_186 = r_185;
}
r_187 = r_186;
}
_ => {
__nm_trap();
}
}
}
return r_187;
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u_l_109(mut cp_111: Tstd_Set_ea0251ef, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_110: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_112: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
t_110 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_112 = a0.f_2.clone();
return k_std_set_has_8a7a6b7d_u(t_110, cp_111, t_112);
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u_l_15(mut cp_17: Tstd_Set_ea0251ef, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_16: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
t_16 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_18 = a0.f_2.clone();
return k_std_set_has_8a7a6b7d_u(t_16, cp_17, t_18);
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u_l_155(mut a0: Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant {
let mut t_156: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
t_156 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C0) };
return Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(a0, t_156)) };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u_l_164(mut cp_168: Tstd_Set_a4e5261e, mut cp_175: Tstrata_types_TenantSchema, mut cp_177: Arc<Vec<Tstrata_types_Grant>>, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_165: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_166: u8 = 0u8;
let mut t_167: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_169: u8 = 0u8;
let mut t_176: Arc<dyn Fn(Tstrata_types_Grant) -> u8> = (Arc::new(|_p0: Tstrata_types_Grant| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> u8>);
let mut t_178: u8 = 0u8;
let mut t_179: u8 = 0u8;
t_165 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_166 = k_strata_types_RoleId_eq_72a603d0_u(a0.clone(), t_165);
t_167 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_169 = k_std_set_has_4580e789_u(t_167, cp_168, a0.clone());
t_176 = { let __c0 = cp_175; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Grant| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_u_l_170(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> u8>) };
t_178 = k_std_array_any_a914ffda_u(t_176, cp_177);
t_179 = ((t_169) | (t_178));
return ((t_166) | (t_179));
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u_l_170(mut cp_172: Tstrata_types_TenantSchema, mut cp_173: Tstrata_types_RoleId, mut a0: Tstrata_types_Grant) -> u8 {
let mut t_171: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_174: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_171 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_174 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(cp_172, cp_173);
return k_std_set_has_81408bc7_u(t_171, t_174, a0);
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u_l_61(mut a0: Tstrata_types_ObjectTypeId) -> Tstrata_types_Grant {
let mut t_62: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
t_62 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C0) };
return Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(a0, t_62)) };
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u_l_70(mut cp_74: Tstd_Set_a4e5261e, mut cp_81: Tstrata_types_TenantSchema, mut cp_83: Arc<Vec<Tstrata_types_Grant>>, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_71: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_72: u8 = 0u8;
let mut t_73: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_75: u8 = 0u8;
let mut t_82: Arc<dyn Fn(Tstrata_types_Grant) -> u8> = (Arc::new(|_p0: Tstrata_types_Grant| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> u8>);
let mut t_84: u8 = 0u8;
let mut t_85: u8 = 0u8;
t_71 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_72 = k_strata_types_RoleId_eq_72a603d0_u(a0.clone(), t_71);
t_73 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_75 = k_std_set_has_4580e789_u(t_73, cp_74, a0.clone());
t_82 = { let __c0 = cp_81; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Grant| -> u8 { k_strata_kernel_audience_audience_class_afbfe261_u_l_76(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> u8>) };
t_84 = k_std_array_any_a914ffda_u(t_82, cp_83);
t_85 = ((t_75) | (t_84));
return ((t_72) | (t_85));
}

pub fn k_strata_kernel_audience_audience_class_afbfe261_u_l_76(mut cp_78: Tstrata_types_TenantSchema, mut cp_79: Tstrata_types_RoleId, mut a0: Tstrata_types_Grant) -> u8 {
let mut t_77: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_80: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_77 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_80 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(cp_78, cp_79);
return k_std_set_has_81408bc7_u(t_77, t_80, a0);
}

pub fn k_strata_kernel_audience_class_of_f13e367c(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_kernel_audience_Reading) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_kernel_audience_AudienceClass>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_audience_Reading| -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_kernel_audience_AudienceClass> { k_strata_kernel_audience_class_of_f13e367c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_audience_Reading) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_kernel_audience_AudienceClass>>) };
}

pub fn k_strata_kernel_audience_class_of_f13e367c_l_0(mut cp_6: Tstrata_types_TenantState, mut a0: Tstrata_kernel_audience_Reading) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_kernel_audience_AudienceClass> {
return { let __c0 = cp_6; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Tstrata_kernel_audience_AudienceClass { k_strata_kernel_audience_class_of_f13e367c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_kernel_audience_AudienceClass>) };
}

pub fn k_strata_kernel_audience_class_of_f13e367c_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_4: Tstrata_kernel_audience_Reading, mut a0: Tstrata_types_Principal) -> Tstrata_kernel_audience_AudienceClass {
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_5: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
t_3 = cp_2.f_5.clone();
t_5 = k_strata_kernel_rules_roles_of_b70b3808_u(cp_2, a0.clone());
return k_strata_kernel_audience_audience_class_afbfe261_u(t_3, cp_4, a0, t_5);
}

pub fn k_strata_kernel_audience_class_of_f13e367c_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_kernel_audience_Reading, mut a2: Tstrata_types_Principal) -> Tstrata_kernel_audience_AudienceClass {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
t_0 = a0.f_5.clone();
t_1 = k_strata_kernel_rules_roles_of_b70b3808_u(a0, a2.clone());
return k_strata_kernel_audience_audience_class_afbfe261_u(t_0, a1, a2, t_1);
}

pub fn k_strata_kernel_audience_scan_9e5a5e0f_u(mut a0: Tstrata_types_Expr, mut a1: Tstd_Set_a4e5261e) -> Tstd_Tuple2_6768db79 {
let mut x_105: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>>);
let mut t_106: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut t_107: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
x_105 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> { k_strata_kernel_audience_scan_9e5a5e0f_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>>) };
t_106 = (&*(x_105))(a0);
t_107 = Tstd_Tuple2_6768db79 { f_0: 0u8, f_1: a1 };
return (&*(t_106))(t_107);
}

pub fn k_strata_kernel_audience_scan_9e5a5e0f_u_l_0(mut a0: Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> {
let mut slf: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>>);
slf = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> { k_strata_kernel_audience_scan_9e5a5e0f_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>>) };
return { let __c0 = a0; let __c1 = slf; (Arc::new(move |_a0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { k_strata_kernel_audience_scan_9e5a5e0f_u_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>) };
}

pub fn k_strata_kernel_audience_scan_9e5a5e0f_u_l_1(mut cp_2: Tstrata_types_Expr, mut cp_15: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>>, mut a0: Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79 {
let mut v_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_4: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_12: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_13: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_16: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_17: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_18: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut t_23: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_24: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_25: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_30: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_31: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_34: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_35: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_36: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_39: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_40: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_41: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_43: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_45: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_47: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_50: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_51: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_52: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_55: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_56: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_57: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_59: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_61: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_63: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_68: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_69: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_70: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_71: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_72: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_73: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_74: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_75: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_76: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_77: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_78: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_79: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_80: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_81: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_82: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_83: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_86: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_87: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_88: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_91: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_92: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_93: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_94: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_96: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_98: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_99: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut x_100: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
let mut t_101: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_103: Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79> = (Arc::new(|_p0: Tstd_Tuple2_6768db79| -> Tstd_Tuple2_6768db79 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6768db79) -> Tstd_Tuple2_6768db79>);
let mut r_104: Tstd_Tuple2_6768db79 = Tstd_Tuple2_6768db79::__nm_zero();
{ let __nm_s = cp_2;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_3 = __f0.clone();
r_104 = a0;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_104 = a0;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
r_104 = a0;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_9 = __f0.clone();
r_104 = a0;
}
__nm_Tstrata_types_Expr::C4 => {
r_104 = Tstd_Tuple2_6768db79 { f_0: 1u8, ..a0 };
}
__nm_Tstrata_types_Expr::C5 => {
r_104 = Tstd_Tuple2_6768db79 { f_0: 1u8, ..a0 };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_12 = a0.f_1.clone();
t_13 = k_std_set_insert_d807bca6_u(t_11, t_12, v_10);
r_104 = Tstd_Tuple2_6768db79 { f_1: t_13, ..a0 };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_14 = __f0.clone();
t_16 = (&*(cp_15))(v_14);
r_104 = (&*(t_16))(a0);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_17 = __f0.clone();
t_18 = a0;
t_20 = 0u64;
t_21 = (v_17.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.audience.scan");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = v_17[__nm_ix(t_20)].clone();
t_23 = (&*(cp_15.clone()))(t_19);
t_18 = (&*(t_23))(t_18);
t_20 = (t_20).wrapping_add(1u64);
}
r_104 = t_18;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_24 = __f0.clone();
t_25 = a0;
t_27 = 0u64;
t_28 = (v_24.len() as u64);
'l_L_29: loop {
__nm_tick("strata.kernel.audience.scan");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
t_26 = v_24[__nm_ix(t_27)].clone();
t_30 = (&*(cp_15.clone()))(t_26);
t_25 = (&*(t_30))(t_25);
t_27 = (t_27).wrapping_add(1u64);
}
r_104 = t_25;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
v_33 = __f2.clone();
t_34 = (&*(cp_15.clone()))(v_32);
x_35 = (&*(t_34))(a0);
t_36 = (&*(cp_15))(v_33);
r_104 = (&*(t_36))(x_35);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
t_39 = (&*(cp_15.clone()))(v_37);
x_40 = (&*(t_39))(a0);
t_41 = (&*(cp_15))(v_38);
r_104 = (&*(t_41))(x_40);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_42 = __f0.clone();
t_43 = (&*(cp_15))(v_42);
r_104 = (&*(t_43))(a0);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_44 = __f0.clone();
t_45 = (&*(cp_15))(v_44);
r_104 = (&*(t_45))(a0);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_46 = __f0.clone();
t_47 = (&*(cp_15))(v_46);
r_104 = (&*(t_47))(a0);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
t_50 = (&*(cp_15.clone()))(v_48);
x_51 = (&*(t_50))(a0);
t_52 = (&*(cp_15))(v_49);
r_104 = (&*(t_52))(x_51);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
t_55 = (&*(cp_15.clone()))(v_53);
x_56 = (&*(t_55))(a0);
t_57 = (&*(cp_15))(v_54);
r_104 = (&*(t_57))(x_56);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_58 = __f0.clone();
t_59 = (&*(cp_15))(v_58);
r_104 = (&*(t_59))(a0);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_60 = __f0.clone();
t_61 = (&*(cp_15))(v_60);
r_104 = (&*(t_61))(a0);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_62 = __f0.clone();
t_63 = (&*(cp_15))(v_62);
r_104 = (&*(t_63))(a0);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_64 = __f0.clone();
v_65 = __f1.clone();
v_66 = __f2.clone();
v_67 = __f3.clone();
t_68 = (&*(cp_15.clone()))(v_64);
x_69 = (&*(t_68))(a0);
t_70 = (&*(cp_15.clone()))(v_65);
x_71 = (&*(t_70))(x_69);
t_72 = (&*(cp_15.clone()))(v_66);
x_73 = (&*(t_72))(x_71);
t_74 = (&*(cp_15))(v_67);
r_104 = (&*(t_74))(x_73);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
v_77 = __f2.clone();
t_78 = (&*(cp_15.clone()))(v_75);
x_79 = (&*(t_78))(a0);
t_80 = (&*(cp_15.clone()))(v_76);
x_81 = (&*(t_80))(x_79);
t_82 = (&*(cp_15))(v_77);
r_104 = (&*(t_82))(x_81);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
v_85 = __f2.clone();
t_86 = (&*(cp_15.clone()))(v_84);
x_87 = (&*(t_86))(a0);
t_88 = (&*(cp_15))(v_85);
r_104 = (&*(t_88))(x_87);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_89 = __f0.clone();
v_90 = __f1.clone();
t_91 = (&*(cp_15.clone()))(v_89);
x_92 = (&*(t_91))(a0);
t_93 = (&*(cp_15))(v_90);
r_104 = (&*(t_93))(x_92);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_94 = __f0.clone();
v_95 = __f1.clone();
t_96 = (&*(cp_15))(v_95);
r_104 = (&*(t_96))(a0);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
t_99 = (&*(cp_15.clone()))(v_97);
x_100 = (&*(t_99))(a0);
t_101 = (&*(cp_15))(v_98);
r_104 = (&*(t_101))(x_100);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_102 = __f0.clone();
t_103 = (&*(cp_15))(v_102);
r_104 = (&*(t_103))(a0);
}
_ => {
__nm_trap();
}
}
}
return r_104;
}

