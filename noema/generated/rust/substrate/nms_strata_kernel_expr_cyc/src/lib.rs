#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_array::*;
use nms_std_char_cyc_1::*;
use nms_std_char_cyc_2::*;
use nms_std_char_cyc_3::*;
use nms_std_char_cyc_4::*;
use nms_std_char_cyc_5::*;
use nms_std_cmp::*;
use nms_std_eq::*;
use nms_std_set::*;
use nms_std_utf8::*;
use nms_strata_kernel_automation::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_intent::*;
use nms_strata_kernel_limits::*;
use nms_strata_kernel_model::*;
use nms_strata_kernel_schema::*;
use nms_strata_kernel_scoped::*;
use nms_strata_kernel_state::*;
use nms_strata_kernel_types::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_af2ab5ca {
C0,
C1(Tstrata_kernel_rules_Lookup),
}
#[derive(Clone)]
pub struct Tstd_Option_af2ab5ca { pub v: Arc<__nm_Tstd_Option_af2ab5ca> }

impl Tstd_Option_af2ab5ca {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_be7687be {
C0,
C1(Tstrata_kernel_expr_Row),
}
#[derive(Clone)]
pub struct Tstd_Option_be7687be { pub v: Arc<__nm_Tstd_Option_be7687be> }

impl Tstd_Option_be7687be {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_expr_Env {
pub f_0: Tstd_Option_f8e46209,
pub f_1: Tstd_Option_f8e46209,
pub f_2: Tstd_Option_f8e46209,
pub f_3: Tstd_Map_7ba94ddd,
pub f_4: Tstrata_types_Timestamp,
pub f_5: Tstrata_types_Principal,
pub f_6: Tstd_Set_a4e5261e,
pub f_7: Tstd_Option_af2ab5ca,
}

impl Tstrata_kernel_expr_Env {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_expr_Env { f_0: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_1: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_2: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_6: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_expr_Row {
pub f_0: Tstrata_types_Record,
}

impl Tstrata_kernel_expr_Row {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_expr_Row { f_0: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_expr_Scopes {
pub f_0: Tstrata_kernel_expr_Env,
pub f_1: Tstd_Option_be7687be,
pub f_2: Tstd_Option_be7687be,
pub f_3: Tstd_Option_be7687be,
}

impl Tstrata_kernel_expr_Scopes {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_expr_Scopes { f_0: Tstrata_kernel_expr_Env { f_0: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_1: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_2: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_6: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) } }, f_1: Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) }, f_2: Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) }, f_3: Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_expr_TypeEnv {
pub f_0: Tstd_Map_32c06dab,
pub f_1: Tstd_Set_284063f7,
pub f_2: Tstd_Set_a4e5261e,
pub f_3: Tstd_Map_8000f1a8,
}

impl Tstrata_kernel_expr_TypeEnv {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_expr_TypeEnv { f_0: Tstd_Map_32c06dab { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_rules_Lookup {
pub f_0: Tstrata_types_TenantState,
pub f_1: Tstrata_types_Coverage,
}

impl Tstrata_kernel_rules_Lookup {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_rules_Subject {
pub f_0: Tstd_Option_f8e46209,
pub f_1: Tstd_Option_f8e46209,
}

impl Tstrata_kernel_rules_Subject {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rules_Subject { f_0: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_1: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) } } }
}

pub fn k_strata_kernel_expr_Row_as_record_9b9f3838(mut a0: Tstrata_kernel_expr_Row) -> Tstrata_kernel_model_core_tenant_rule_language_Record {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Value { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value>);
let mut t_1: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Result_fb6d630f { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f>);
t_0 = k_strata_kernel_expr_Row_system_attribute_fa5c2375(a0.clone());
t_1 = k_strata_kernel_expr_Row_field_0a6d7961(a0);
return Tstrata_kernel_model_core_tenant_rule_language_Record { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_expr_Row_field_0a6d7961(mut a0: Tstrata_kernel_expr_Row) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Result_fb6d630f { k_strata_kernel_expr_Row_field_0a6d7961_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f>) };
}

pub fn k_strata_kernel_expr_Row_field_0a6d7961_l_0(mut cp_1: Tstrata_kernel_expr_Row, mut a0: Arc<str>) -> Tstrata_types_Result_fb6d630f {
let mut t_2: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_4: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_6: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut r_8: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
t_2 = k_strata_kernel_model_FieldId_new_e8fb91f0(a0);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_3 = __f0.clone();
t_4 = cp_1.f_0.clone();
t_5 = k_strata_kernel_state_Record_get_4ef205d7_u(t_4, v_3);
r_8 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_5)) };
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_6 = __f0.clone();
t_7 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_6);
r_8 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_7)) };
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_expr_Row_system_attribute_fa5c2375(mut a0: Tstrata_kernel_expr_Row) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Value { k_strata_kernel_expr_Row_system_attribute_fa5c2375_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value>) };
}

pub fn k_strata_kernel_expr_Row_system_attribute_fa5c2375_l_0(mut cp_1: Tstrata_kernel_expr_Row, mut a0: Arc<str>) -> Tstrata_types_Value {
let mut t_2: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_3: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = k_strata_kernel_expr_system_attribute_0b598687_u(t_2, a0);
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_5 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_4 = __f0.clone();
r_5 = v_4;
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_0(mut cp_25: Tstrata_kernel_expr_Scopes, mut a0: Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> {
return { let __c0 = cp_25; let __c1 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>> { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_1(mut cp_23: Tstrata_kernel_expr_Scopes, mut cp_24: Arc<str>, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>> {
return { let __c0 = cp_23; let __c1 = a0; let __c2 = cp_24; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d> { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_2(mut cp_20: Tstrata_kernel_expr_Scopes, mut cp_21: Arc<str>, mut cp_22: Arc<str>, mut a0: Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d> {
return { let __c0 = cp_20; let __c1 = cp_21; let __c2 = cp_22; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Tstrata_types_Result_f9bc265d { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_3(mut cp_4: Tstrata_kernel_expr_Scopes, mut cp_7: Arc<str>, mut cp_11: Arc<str>, mut cp_12: Tstrata_types_RecordId, mut a0: Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d {
let mut t_5: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_6: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_10: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_13: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_14: u8 = 0u8;
let mut v_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_18: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut r_19: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
t_5 = cp_4.f_0.clone();
t_6 = t_5.f_7.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_af2ab5ca::C0 => {
t_8 = __nm_cat(&*(cp_7), &*(Arc::<str>::from(" cannot be walked here")));
t_9 = Tstrata_types_EvalError { f_0: t_8 };
r_19 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(t_9)) };
}
__nm_Tstd_Option_af2ab5ca::C1(__f0) => {
v_10 = __f0.clone();
t_13 = k_strata_kernel_expr_ancestor_walk_40ecc9ea_u(v_10, cp_11, cp_7, cp_12, a0);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_14 = __f0.clone();
r_18 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(v_14)) };
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_15 = __f0.clone();
t_16 = v_15.f_1.clone();
t_17 = Tstrata_types_EvalError { f_0: t_16 };
r_18 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(t_17)) };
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
return r_19;
}

pub fn k_strata_kernel_expr_Scopes_as_env_0b7f4305(mut a0: Tstrata_kernel_expr_Scopes) -> Tstrata_kernel_model_core_tenant_rule_language_Env {
let mut t_0: Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493> = (Arc::new(|_p0: Tstrata_types_Scope| -> Tstd_Option_59b01493 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>);
let mut t_1: Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>> = (Arc::new(|_p0: Tstrata_types_Scope| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>>);
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>>);
let mut t_3: Arc<dyn Fn(Arc<str>) -> Tstd_Option_c822ccc5> = (Arc::new(|_p0: Arc<str>| -> Tstd_Option_c822ccc5 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstd_Option_c822ccc5>);
let mut t_6: Arc<dyn Fn(u8) -> i64> = (Arc::new(|_p0: u8| -> i64 { __nm_trap() }) as Arc<dyn Fn(u8) -> i64>);
let mut t_9: Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a> = (Arc::new(|_p0: u8| -> Tstd_Option_ac72a09a { __nm_trap() }) as Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a>);
let mut t_10: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
t_0 = k_strata_kernel_expr_Scopes_record_df66cd70(a0.clone());
t_1 = k_strata_kernel_expr_Scopes_follow_1bc7a87a(a0.clone());
t_2 = k_strata_kernel_expr_Scopes_ancestor_of_72f7317d(a0.clone());
t_3 = k_strata_kernel_expr_Scopes_param_16061c00(a0.clone());
t_6 = { let __c0 = a0.clone(); (Arc::new(move |_a0: u8| -> i64 { k_strata_kernel_expr_Scopes_as_env_0b7f4305_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(u8) -> i64>) };
t_9 = { let __c0 = a0.clone(); (Arc::new(move |_a0: u8| -> Tstd_Option_ac72a09a { k_strata_kernel_expr_Scopes_as_env_0b7f4305_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a>) };
t_10 = k_strata_kernel_expr_Scopes_has_role_138fd85a(a0);
return Tstrata_kernel_model_core_tenant_rule_language_Env { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_6, f_5: t_9, f_6: t_10 };
}

pub fn k_strata_kernel_expr_Scopes_as_env_0b7f4305_l_4(mut cp_5: Tstrata_kernel_expr_Scopes, mut a0: u8) -> i64 {
return k_strata_kernel_expr_Scopes_now_642f2c56(cp_5);
}

pub fn k_strata_kernel_expr_Scopes_as_env_0b7f4305_l_7(mut cp_8: Tstrata_kernel_expr_Scopes, mut a0: u8) -> Tstd_Option_ac72a09a {
return k_strata_kernel_expr_Scopes_principal_cc21cfb7(cp_8);
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Scope| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> { k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>>) };
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_0(mut cp_65: Tstrata_kernel_expr_Scopes, mut a0: Tstrata_types_Scope) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> {
return { let __c0 = cp_65; let __c1 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5> { k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>) };
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_1(mut cp_63: Tstrata_kernel_expr_Scopes, mut cp_64: Tstrata_types_Scope, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5> {
return { let __c0 = cp_63; let __c1 = a0; let __c2 = cp_64; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Tstrata_types_Result_7ece02a5 { k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>) };
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_2(mut cp_3: Tstrata_kernel_expr_Scopes, mut cp_6: Arc<str>, mut cp_10: Tstrata_types_Scope, mut a0: Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5 {
let mut t_4: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_5: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_9: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_11: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
let mut t_12: Tstd_Option_59b01493 = Tstd_Option_59b01493::__nm_zero();
let mut v_13: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut t_14: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_16: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_17: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_18: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_19: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_20: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_22: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_28: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_31: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_32: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_33: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_36: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_37: u8 = 0u8;
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_41: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_42: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_43: Tstd_Option_59b01493 = Tstd_Option_59b01493::__nm_zero();
let mut v_44: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_45: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut t_46: Tstrata_kernel_model_core_tenant_rule_language_Record = Tstrata_kernel_model_core_tenant_rule_language_Record::__nm_zero();
let mut t_47: Tstd_Option_59b01493 = Tstd_Option_59b01493::__nm_zero();
let mut r_48: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut v_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_52: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_53: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_54: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_55: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_56: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut v_57: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_60: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_61: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_62: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
t_4 = cp_3.f_0.clone();
t_5 = t_4.f_7.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_af2ab5ca::C0 => {
t_7 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(" cannot be followed here")));
t_8 = Tstrata_types_EvalError { f_0: t_7 };
r_62 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_8)) };
}
__nm_Tstd_Option_af2ab5ca::C1(__f0) => {
v_9 = __f0.clone();
t_11 = k_strata_kernel_expr_Scopes_row_7bb2817f_u(cp_3, cp_10);
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_be7687be::C0 => {
t_12 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C0) };
r_61 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C0(t_12)) };
}
__nm_Tstd_Option_be7687be::C1(__f0) => {
v_13 = __f0.clone();
t_14 = k_strata_kernel_model_FieldId_new_e8fb91f0(cp_6.clone());
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_15 = __f0.clone();
t_16 = v_13.f_0.clone();
t_17 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_18 = v_9.f_0.clone();
t_19 = t_18.f_5.clone();
t_20 = t_19.f_1.clone();
t_21 = t_16.f_1.clone();
t_22 = k_std_map_get_72d7be2b_u(t_17, t_20, t_21);
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_23 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(" is not a reference")));
t_24 = Tstrata_types_EvalError { f_0: t_23 };
r_56 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_24)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_27 = v_25.f_2.clone();
t_28 = k_std_map_get_57f6cd71_u(t_26, t_27, v_15);
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_29 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(" is not a reference")));
t_30 = Tstrata_types_EvalError { f_0: t_29 };
r_55 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_30)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_31 = __f0.clone();
t_32 = v_31.f_2.clone();
t_33 = k_strata_kernel_types_FieldType_ref_target_01044950(t_32);
{ let __nm_s = t_33;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
t_34 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(" is not a reference")));
t_35 = Tstrata_types_EvalError { f_0: t_34 };
r_54 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_35)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_36 = __f0.clone();
t_37 = v_36.f_2.clone();
if (t_37) != 0 {
t_38 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(" is not a reference")));
t_39 = Tstrata_types_EvalError { f_0: t_38 };
r_53 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_39)) };
} else {
t_40 = v_36.f_0.clone();
t_41 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(v_9, t_40, a0);
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_42 = __f0.clone();
{ let __nm_s = v_42;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_43 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C0) };
r_48 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C0(t_43)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_44 = __f0.clone();
t_45 = Tstrata_kernel_expr_Row { f_0: v_44 };
t_46 = k_strata_kernel_expr_Row_as_record_9b9f3838(t_45);
t_47 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C1(t_46)) };
r_48 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C0(t_47)) };
}
_ => {
__nm_trap();
}
}
}
r_52 = r_48;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_49 = __f0.clone();
t_50 = v_49.f_1.clone();
t_51 = Tstrata_types_EvalError { f_0: t_50 };
r_52 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_51)) };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
}
r_54 = r_53;
}
_ => {
__nm_trap();
}
}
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
_ => {
__nm_trap();
}
}
}
r_60 = r_56;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_57 = __f0.clone();
t_58 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_57);
t_59 = Tstrata_types_EvalError { f_0: t_58 };
r_60 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_59)) };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_60;
}
_ => {
__nm_trap();
}
}
}
r_62 = r_61;
}
_ => {
__nm_trap();
}
}
}
return r_62;
}

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Arc<str>) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_expr_Scopes_has_role_138fd85a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
}

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a_l_0(mut cp_1: Tstrata_kernel_expr_Scopes, mut a0: Arc<str>) -> u8 {
let mut t_2: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_7: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
t_2 = cp_1.f_0.clone();
t_6 = { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_expr_Scopes_has_role_138fd85a_l_3(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_7 = t_2.f_6.clone();
t_8 = k_std_set_elements_7ed4fff1(t_7);
return k_std_array_any_223d1bcd_u(t_6, t_8);
}

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a_l_3(mut cp_5: Arc<str>, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_4: Arc<str> = Arc::<str>::from("");
t_4 = a0.f_0.clone();
return __nm_seq(&*(t_4), &*(cp_5));
}

pub fn k_strata_kernel_expr_Scopes_new_c5fc776a(mut a0: Tstrata_kernel_expr_Env) -> Tstrata_kernel_expr_Scopes {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_1: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_2: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut r_3: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
let mut t_4: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_5: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_6: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut r_7: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
let mut t_8: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_9: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_10: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut r_11: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
t_0 = a0.f_0.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_3 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_1 = __f0.clone();
t_2 = Tstrata_kernel_expr_Row { f_0: v_1 };
r_3 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C1(t_2)) };
}
_ => {
__nm_trap();
}
}
}
t_4 = a0.f_1.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_7 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_5 = __f0.clone();
t_6 = Tstrata_kernel_expr_Row { f_0: v_5 };
r_7 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C1(t_6)) };
}
_ => {
__nm_trap();
}
}
}
t_8 = a0.f_2.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_11 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_9 = __f0.clone();
t_10 = Tstrata_kernel_expr_Row { f_0: v_9 };
r_11 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C1(t_10)) };
}
_ => {
__nm_trap();
}
}
}
return Tstrata_kernel_expr_Scopes { f_0: a0, f_1: r_3, f_2: r_7, f_3: r_11 };
}

pub fn k_strata_kernel_expr_Scopes_now_642f2c56(mut a0: Tstrata_kernel_expr_Scopes) -> i64 {
let mut t_0: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_1: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = t_0.f_4.clone();
return t_1.f_0.clone();
}

pub fn k_strata_kernel_expr_Scopes_param_16061c00(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Arc<str>) -> Tstd_Option_c822ccc5> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstd_Option_c822ccc5 { k_strata_kernel_expr_Scopes_param_16061c00_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstd_Option_c822ccc5>) };
}

pub fn k_strata_kernel_expr_Scopes_param_16061c00_l_0(mut cp_1: Tstrata_kernel_expr_Scopes, mut a0: Arc<str>) -> Tstd_Option_c822ccc5 {
let mut t_2: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = t_2.f_3.clone();
return k_std_map_get_ede6dc89_u(t_3, t_4, a0);
}

pub fn k_strata_kernel_expr_Scopes_principal_cc21cfb7(mut a0: Tstrata_kernel_expr_Scopes) -> Tstd_Option_ac72a09a {
let mut t_0: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_1: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut r_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = t_0.f_5.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_4 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_4 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_2 = __f0.clone();
t_3 = v_2.f_0.clone();
r_4 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_3)) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_expr_Scopes_record_df66cd70(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Scope| -> Tstd_Option_59b01493 { k_strata_kernel_expr_Scopes_record_df66cd70_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>) };
}

pub fn k_strata_kernel_expr_Scopes_record_df66cd70_l_0(mut cp_1: Tstrata_kernel_expr_Scopes, mut a0: Tstrata_types_Scope) -> Tstd_Option_59b01493 {
let mut t_2: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
let mut v_3: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut t_4: Tstrata_kernel_model_core_tenant_rule_language_Record = Tstrata_kernel_model_core_tenant_rule_language_Record::__nm_zero();
let mut r_5: Tstd_Option_59b01493 = Tstd_Option_59b01493::__nm_zero();
t_2 = k_strata_kernel_expr_Scopes_row_7bb2817f_u(cp_1, a0);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_be7687be::C0 => {
r_5 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C0) };
}
__nm_Tstd_Option_be7687be::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_expr_Row_as_record_9b9f3838(v_3);
r_5 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C1(t_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_expr_Scopes_row_7bb2817f_u(mut a0: Tstrata_kernel_expr_Scopes, mut a1: Tstrata_types_Scope) -> Tstd_Option_be7687be {
let mut r_0: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
r_0 = a0.f_1.clone();
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = a0.f_2.clone();
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = a0.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067> { k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>>) };
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_0(mut cp_43: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067> {
return { let __c0 = cp_43; let __c1 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Result_6525f067 { k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>) };
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_1(mut cp_2: Tstrata_kernel_expr_TypeEnv, mut cp_3: Arc<str>, mut a0: Arc<str>) -> Tstrata_types_Result_6525f067 {
let mut t_4: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_8: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_11: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_14: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_15: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_20: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_21: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut v_24: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_25: u8 = 0u8;
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_29: u8 = 0u8;
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut r_32: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_33: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_34: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_35: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_36: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut r_38: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_39: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_40: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut r_42: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_4 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(cp_3.clone());
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_7 = cp_2.f_3.clone();
t_8 = k_std_map_get_72d7be2b_u(t_6, t_7, v_5.clone());
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_9 = __nm_cat(&*(Arc::<str>::from("unknown object type ")), &*(cp_3));
r_39 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_9)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_10 = __f0.clone();
t_11 = k_strata_kernel_model_FieldId_new_e8fb91f0(a0.clone());
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_14 = v_10.f_2.clone();
t_15 = k_std_map_get_57f6cd71_u(t_13, t_14, v_12);
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_16 = __nm_cat(&*(Arc::<str>::from("unknown field ")), &*(a0));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(" of ")));
t_18 = __nm_cat(&*(t_17), &*(cp_3));
r_35 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_18)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_19 = __f0.clone();
t_20 = v_19.f_2.clone();
t_21 = k_strata_kernel_types_FieldType_ref_target_01044950(t_20);
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
t_22 = __nm_cat(&*(a0), &*(Arc::<str>::from(" is not a single reference to ")));
t_23 = __nm_cat(&*(t_22), &*(cp_3));
r_34 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_23)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_24 = __f0.clone();
t_25 = v_24.f_2.clone();
if (t_25) != 0 {
t_26 = __nm_cat(&*(a0), &*(Arc::<str>::from(" is not a single reference to ")));
t_27 = __nm_cat(&*(t_26), &*(cp_3));
r_33 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_27)) };
} else {
t_28 = v_24.f_0.clone();
t_29 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_28, v_5);
if (t_29) != 0 {
r_32 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
} else {
t_30 = __nm_cat(&*(a0), &*(Arc::<str>::from(" is not a single reference to ")));
t_31 = __nm_cat(&*(t_30), &*(cp_3));
r_32 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_31)) };
}
r_33 = r_32;
}
r_34 = r_33;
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
r_38 = r_35;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_36 = __f0.clone();
t_37 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_36);
r_38 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_37)) };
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
r_42 = r_39;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_40 = __f0.clone();
t_41 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_40);
r_42 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_41)) };
}
_ => {
__nm_trap();
}
}
}
return r_42;
}

pub fn k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(mut a0: Tstrata_kernel_expr_TypeEnv) -> Tstrata_kernel_model_core_tenant_rule_language_TypeEnv {
let mut t_0: Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e>> = (Arc::new(|_p0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e> { __nm_trap() }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e>>);
let mut t_1: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Result_6525f067 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>);
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>>);
let mut t_3: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_4: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
t_0 = k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207(a0.clone());
t_1 = k_strata_kernel_expr_TypeEnv_follow_98027282(a0.clone());
t_2 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d(a0.clone());
t_3 = k_strata_kernel_expr_TypeEnv_has_param_49feff54(a0.clone());
t_4 = k_strata_kernel_expr_TypeEnv_has_role_2dc6deae(a0);
return Tstrata_kernel_model_core_tenant_rule_language_TypeEnv { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4 };
}

pub fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e> { k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e>>) };
}

pub fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_0(mut cp_36: Tstrata_kernel_expr_TypeEnv, mut a0: Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e> {
return { let __c0 = cp_36; let __c1 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Result_5281cd8e { k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e>) };
}

pub fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_1(mut cp_2: Tstrata_kernel_expr_TypeEnv, mut cp_3: Tstd_Option_ac72a09a, mut a0: Arc<str>) -> Tstrata_types_Result_5281cd8e {
let mut t_4: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_8: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_11: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_12: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_13: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_14: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_20: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_22: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_23: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_24: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut v_26: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_27: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_28: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_29: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_30: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut r_32: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut r_34: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_35: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
{ let __nm_s = cp_3;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_4 = k_strata_kernel_model_FieldId_new_e8fb91f0(a0.clone());
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_7 = cp_2.f_0.clone();
t_8 = k_std_map_get_57f6cd71_u(t_6, t_7, v_5);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_9 = __nm_cat(&*(Arc::<str>::from("unknown field ")), &*(a0));
r_13 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_9)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_10 = __f0.clone();
t_11 = v_10.f_2.clone();
t_12 = k_strata_kernel_expr_shape_of_type_4894fda3(t_11);
r_13 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_12)) };
}
_ => {
__nm_trap();
}
}
}
r_16 = r_13;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_14 = __f0.clone();
t_15 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_14);
r_16 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_15)) };
}
_ => {
__nm_trap();
}
}
}
r_35 = r_16;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_17 = __f0.clone();
t_18 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u(cp_2, v_17);
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_19 = __f0.clone();
t_20 = k_strata_kernel_model_FieldId_new_e8fb91f0(a0.clone());
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_21 = __f0.clone();
t_22 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_23 = v_19.f_2.clone();
t_24 = k_std_map_get_57f6cd71_u(t_22, t_23, v_21);
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_25 = __nm_cat(&*(Arc::<str>::from("unknown field ")), &*(a0));
r_29 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_25)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_26 = __f0.clone();
t_27 = v_26.f_2.clone();
t_28 = k_strata_kernel_expr_shape_of_type_4894fda3(t_27);
r_29 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_28)) };
}
_ => {
__nm_trap();
}
}
}
r_32 = r_29;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_30 = __f0.clone();
t_31 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_30);
r_32 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_31)) };
}
_ => {
__nm_trap();
}
}
}
r_34 = r_32;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_33 = __f0.clone();
r_34 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_33)) };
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

pub fn k_strata_kernel_expr_TypeEnv_follow_98027282(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Result_6525f067 { k_strata_kernel_expr_TypeEnv_follow_98027282_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>) };
}

pub fn k_strata_kernel_expr_TypeEnv_follow_98027282_l_0(mut cp_1: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<str>) -> Tstrata_types_Result_6525f067 {
let mut t_2: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut r_5: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_2 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u(cp_1, a0);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_3 = __f0.clone();
r_5 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_4 = __f0.clone();
r_5 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_expr_TypeEnv_has_param_49feff54(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<str>) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_expr_TypeEnv_has_param_49feff54_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
}

pub fn k_strata_kernel_expr_TypeEnv_has_param_49feff54_l_0(mut cp_1: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<str>) -> u8 {
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_3: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_3 = cp_1.f_1.clone();
return k_std_set_has_d3ea80de_u(t_2, t_3, a0);
}

pub fn k_strata_kernel_expr_TypeEnv_has_role_2dc6deae(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<str>) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
}

pub fn k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_0(mut cp_1: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<str>) -> u8 {
let mut t_5: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_6: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
t_5 = { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_6 = cp_1.f_2.clone();
t_7 = k_std_set_elements_7ed4fff1(t_6);
return k_std_array_any_223d1bcd_u(t_5, t_7);
}

pub fn k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_2(mut cp_4: Arc<str>, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_3: Arc<str> = Arc::<str>::from("");
t_3 = a0.f_0.clone();
return __nm_seq(&*(t_3), &*(cp_4));
}

pub fn k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u(mut a0: Tstrata_kernel_expr_TypeEnv, mut a1: Arc<str>) -> Tstrata_types_Result_e536e12a {
let mut t_0: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_4: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_7: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut x_8: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_14: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_16: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_21: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut r_22: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut r_23: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut r_24: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_25: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut r_27: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
t_0 = k_strata_kernel_model_FieldId_new_e8fb91f0(a1.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = a0.f_0.clone();
t_4 = k_std_map_get_57f6cd71_u(t_2, t_3, v_1);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_5 = __nm_cat(&*(Arc::<str>::from("unknown field ")), &*(a1));
r_24 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_5)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_6 = __f0.clone();
x_7 = v_6.f_2.clone();
x_8 = k_strata_kernel_types_FieldType_ref_target_01044950(x_7);
{ let __nm_s = x_8;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
t_9 = __nm_cat(&*(a1), &*(Arc::<str>::from(" is not a single reference")));
r_23 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_9)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_10 = __f0.clone();
t_11 = v_10.f_2.clone();
if (t_11) != 0 {
t_12 = __nm_cat(&*(a1), &*(Arc::<str>::from(" is not a single reference")));
r_22 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_12)) };
} else {
t_13 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = v_10.f_0.clone();
t_16 = k_std_map_get_72d7be2b_u(t_13, t_14, t_15);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_17 = v_10.f_0.clone();
t_18 = t_17.f_0.clone();
t_19 = __nm_cat(&*(Arc::<str>::from("unknown object type ")), &*(t_18));
r_21 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_19)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_20 = __f0.clone();
r_21 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C0(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_22 = r_21;
}
r_23 = r_22;
}
_ => {
__nm_trap();
}
}
}
r_24 = r_23;
}
_ => {
__nm_trap();
}
}
}
r_27 = r_24;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_25 = __f0.clone();
t_26 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_25);
r_27 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_26)) };
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

pub fn k_strata_kernel_expr_ancestor_missing_da576869_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_Expr, mut a2: Tstrata_types_Expr, mut a3: Tstrata_types_Expr, mut a4: Tstrata_kernel_expr_Env, mut a5: Tstrata_kernel_rules_Lookup) -> Tstd_Option_d7d56b19 {
let mut t_0: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_2: u8 = 0u8;
let mut v_3: i64 = 0i64;
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: i64 = 0i64;
let mut v_6: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_7: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_8: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_10: u8 = 0u8;
let mut v_11: i64 = 0i64;
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: i64 = 0i64;
let mut v_14: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_15: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_16: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_17: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_18: u8 = 0u8;
let mut v_19: i64 = 0i64;
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_22: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_23: u8 = 0u8;
let mut v_24: i64 = 0i64;
let mut v_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_27: u8 = 0u8;
let mut v_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_29: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_30: i64 = 0i64;
let mut v_31: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_32: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_33: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_34: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_35: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_36: i64 = 0i64;
let mut v_37: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_38: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_39: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_40: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_41: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_42: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_43: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_44: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_45: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_46: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_47: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_48: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_49: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_0 = k_strata_kernel_expr_eval_1a19cd7b_u(a0, a4.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_1 = __f0.clone();
{ let __nm_s = v_1;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_47 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_2 = __f0.clone();
r_47 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_3 = __f0.clone();
r_47 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_4 = __f0.clone();
r_47 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_5 = __f0.clone();
r_47 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_6 = __f0.clone();
x_7 = v_6;
t_8 = k_strata_kernel_expr_eval_1a19cd7b_u(a1, a4.clone());
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_9 = __f0.clone();
{ let __nm_s = v_9;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_10 = __f0.clone();
r_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_11 = __f0.clone();
r_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_12 = __f0.clone();
r_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_13 = __f0.clone();
r_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_14 = __f0.clone();
x_15 = v_14;
t_16 = k_strata_kernel_expr_eval_1a19cd7b_u(a2, a4.clone());
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_17 = __f0.clone();
{ let __nm_s = v_17;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_39 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_18 = __f0.clone();
r_39 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_19 = __f0.clone();
r_39 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_20 = __f0.clone();
t_21 = k_strata_kernel_expr_eval_1a19cd7b_u(a3, a4);
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_22 = __f0.clone();
{ let __nm_s = v_22;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_33 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_23 = __f0.clone();
r_33 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_24 = __f0.clone();
r_33 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_25 = __f0.clone();
t_26 = k_strata_kernel_expr_ancestor_walk_40ecc9ea_u(a5, v_20, v_25, x_7, x_15);
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_27 = __f0.clone();
r_29 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_28 = __f0.clone();
r_29 = v_28.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
r_33 = r_29;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_30 = __f0.clone();
r_33 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_31 = __f0.clone();
r_33 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_32 = __f0.clone();
r_33 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_35 = r_33;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_34 = __f0.clone();
r_35 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_35;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_36 = __f0.clone();
r_39 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_37 = __f0.clone();
r_39 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_38 = __f0.clone();
r_39 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_41 = r_39;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_40 = __f0.clone();
r_41 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_41;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_42 = __f0.clone();
r_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_45 = r_43;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_44 = __f0.clone();
r_45 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_46 = __f0.clone();
r_47 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_48 = __f0.clone();
r_49 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_49;
}

pub fn k_strata_kernel_expr_ancestor_walk_40ecc9ea_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Arc<str>, mut a2: Arc<str>, mut a3: Tstrata_types_RecordId, mut a4: Tstrata_types_RecordId) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_4: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut v_5: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_9: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_10: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_14: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
t_0 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(a1);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_model_FieldId_new_e8fb91f0(a2);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_3 = __f0.clone();
t_4 = k_std_set_empty_dda9c184();
r_9 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u(v_3, v_1, a3, a0, t_4, a4, 0u32);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_5 = __f0.clone();
t_6 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_7 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_5);
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_6, t_7);
r_9 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_8)) };
}
_ => {
__nm_trap();
}
}
}
r_14 = r_9;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_10 = __f0.clone();
t_11 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_12 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_10);
t_13 = k_strata_kernel_intent_DomainError_new_996df661_u(t_11, t_12);
r_14 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

pub fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u(mut a0: Tstrata_types_FieldId, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_RecordId, mut a3: Tstrata_kernel_rules_Lookup, mut a4: Tstd_Set_bfa29576, mut a5: Tstrata_types_RecordId, mut a6: u32) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: u8 = 0u8;
let mut t_1: u32 = 0u32;
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: u32 = 0u32;
let mut t_5: Big = Big::default();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_17: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut x_18: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut t_19: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_20: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_21: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_22: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_23: u8 = 0u8;
let mut t_24: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_32: i64 = 0i64;
let mut t_33: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_50: i64 = 0i64;
let mut t_51: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_59: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_60: u32 = 0u32;
let mut v_61: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_62: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_70: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_71: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_72: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_73: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_74: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_75: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_76: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut tcp_a0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut tcp_a1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut tcp_a2: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut tcp_a3: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut tcp_a4: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut tcp_a5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut tcp_a6: u32 = 0u32;
'l_tail: loop {
__nm_tick("strata.kernel.expr.ancestor_walk/loop0");
t_0 = k_strata_types_RecordId_eq_5262f089_u(a5.clone(), a2.clone());
if (t_0) != 0 {
r_76 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
} else {
t_1 = k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(0u8);
t_2 = (((a6) == (t_1)) as u8);
if (t_2) != 0 {
t_3 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_4 = k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(0u8);
t_5 = __nm_bofu(((t_4) as u128));
t_6 = __nm_bdec(t_5);
t_7 = __nm_cat(&*(Arc::<str>::from("ancestor_of: the walk is longer than ")), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" hops")));
t_9 = k_strata_kernel_intent_DomainError_new_996df661_u(t_3, t_8);
r_75 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_9)) };
} else {
t_10 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_11 = k_std_set_has_4921f2be_u(t_10, a4.clone(), a5.clone());
if (t_11) != 0 {
t_12 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_13 = a0.f_0.clone();
t_14 = __nm_cat(&*(Arc::<str>::from("ancestor_of: the references through ")), &*(t_13));
t_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from(" form a cycle")));
t_16 = k_strata_kernel_intent_DomainError_new_996df661_u(t_12, t_15);
r_74 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_16)) };
} else {
t_17 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
x_18 = k_std_set_insert_52a42234_u(t_17, a4, a5.clone());
t_19 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a3.clone(), a1.clone(), a5);
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_20 = __f0.clone();
{ let __nm_s = v_20;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_71 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_21 = __f0.clone();
x_22 = k_strata_kernel_state_Record_get_4ef205d7_u(v_21, a0.clone());
{ let __nm_s = x_22.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_70 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_23 = __f0.clone();
t_24 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_25 = a0.f_0.clone();
t_26 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_25));
t_27 = __nm_cat(&*(t_26), &*(Arc::<str>::from(" holds ")));
t_28 = k_strata_kernel_debug_types_Value_e585e563(x_22);
t_29 = __nm_cat(&*(t_27), &*(t_28));
t_30 = __nm_cat(&*(t_29), &*(Arc::<str>::from(", not a reference")));
t_31 = k_strata_kernel_intent_DomainError_new_996df661_u(t_24, t_30);
r_70 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_31)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_32 = __f0.clone();
t_33 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_34 = a0.f_0.clone();
t_35 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_34));
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(" holds ")));
t_37 = k_strata_kernel_debug_types_Value_e585e563(x_22);
t_38 = __nm_cat(&*(t_36), &*(t_37));
t_39 = __nm_cat(&*(t_38), &*(Arc::<str>::from(", not a reference")));
t_40 = k_strata_kernel_intent_DomainError_new_996df661_u(t_33, t_39);
r_70 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_40)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_41 = __f0.clone();
t_42 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_43 = a0.f_0.clone();
t_44 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_43));
t_45 = __nm_cat(&*(t_44), &*(Arc::<str>::from(" holds ")));
t_46 = k_strata_kernel_debug_types_Value_e585e563(x_22);
t_47 = __nm_cat(&*(t_45), &*(t_46));
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(", not a reference")));
t_49 = k_strata_kernel_intent_DomainError_new_996df661_u(t_42, t_48);
r_70 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_49)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_50 = __f0.clone();
t_51 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_52 = a0.f_0.clone();
t_53 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_52));
t_54 = __nm_cat(&*(t_53), &*(Arc::<str>::from(" holds ")));
t_55 = k_strata_kernel_debug_types_Value_e585e563(x_22);
t_56 = __nm_cat(&*(t_54), &*(t_55));
t_57 = __nm_cat(&*(t_56), &*(Arc::<str>::from(", not a reference")));
t_58 = k_strata_kernel_intent_DomainError_new_996df661_u(t_51, t_57);
r_70 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_58)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_59 = __f0.clone();
t_60 = (a6).wrapping_add(1u32);
if ((((t_60) < (a6)) as u8)) != 0 {
__nm_fail("strata.kernel.expr.ancestor_walk/loop0", &*(Arc::<str>::from("u32 overflow")));
} else {
}
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = x_18;
tcp_a5 = v_59;
tcp_a6 = t_60;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
continue 'l_tail;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_61 = __f0.clone();
t_62 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_63 = a0.f_0.clone();
t_64 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_63));
t_65 = __nm_cat(&*(t_64), &*(Arc::<str>::from(" holds ")));
t_66 = k_strata_kernel_debug_types_Value_e585e563(x_22);
t_67 = __nm_cat(&*(t_65), &*(t_66));
t_68 = __nm_cat(&*(t_67), &*(Arc::<str>::from(", not a reference")));
t_69 = k_strata_kernel_intent_DomainError_new_996df661_u(t_62, t_68);
r_70 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_69)) };
}
_ => {
__nm_trap();
}
}
}
r_71 = r_70;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_71;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_72 = __f0.clone();
r_73 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_72)) };
}
_ => {
__nm_trap();
}
}
}
r_74 = r_73;
}
r_75 = r_74;
}
r_76 = r_75;
}
return r_76;
}
}

pub fn k_strata_kernel_expr_attribute_c35d369f_u(mut a0: Tstd_Option_f8e46209, mut a1: Arc<str>) -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_2: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: u32 = 0u32;
let mut t_11: u8 = 0u8;
let mut t_19: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
let mut x_23: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_24: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_27: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_28: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_29: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_30: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_30 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_expr_system_attribute_0b598687_u(v_1.clone(), a1.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
t_3 = k_std_str_char_len_96e96389(a1.clone());
t_4 = Big::S(1i64);
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
r_22 = 0u8;
} else {
t_6 = Big::S(64i64);
t_7 = k_std_str_char_len_96e96389(a1.clone());
t_8 = __nm_blt(t_6, t_7);
if (t_8) != 0 {
r_21 = 0u8;
} else {
t_9 = Big::S(0i64);
t_10 = k_std_str_char_at_1cb2f1fd_u(a1.clone(), t_9);
t_11 = k_std_char_is_ascii_lower_bf9a6c9e(t_10);
if (t_11) != 0 {
t_19 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_expr_attribute_c35d369f_u_l_12(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_20 = k_std_str_all_chars_2cab6ee1_u(a1.clone(), t_19);
} else {
r_20 = 0u8;
}
r_21 = r_20;
}
r_22 = r_21;
}
if (r_22) != 0 {
x_23 = Tstrata_types_FieldId { f_0: a1 };
t_24 = k_strata_kernel_state_Record_get_4ef205d7_u(v_1, x_23);
r_27 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_24)) };
} else {
t_25 = __nm_cat(&*(Arc::<str>::from("unknown attribute ")), &*(a1));
t_26 = Tstrata_types_EvalError { f_0: t_25 };
r_27 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_26)) };
}
r_29 = r_27;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_28 = __f0.clone();
r_29 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(v_28)) };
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

pub fn k_strata_kernel_expr_attribute_c35d369f_u_l_12(mut a0: u32) -> u8 {
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
t_13 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_13) != 0 {
r_18 = 1u8;
} else {
t_14 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_14) != 0 {
r_17 = 1u8;
} else {
t_15 = k_std_char_code_b1b749bb(a0);
t_16 = Big::S(95i64);
r_17 = __nm_beq(t_15, t_16);
}
r_18 = r_17;
}
return r_18;
}

pub fn k_strata_kernel_expr_eval_1a19cd7b_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_kernel_expr_Scopes = Tstrata_kernel_expr_Scopes::__nm_zero();
let mut t_1: Tstrata_kernel_model_core_tenant_rule_language_Env = Tstrata_kernel_model_core_tenant_rule_language_Env::__nm_zero();
t_0 = k_strata_kernel_expr_Scopes_new_c5fc776a(a1);
t_1 = k_strata_kernel_expr_Scopes_as_env_0b7f4305(t_0);
return k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(a0, t_1);
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env, mut a2: Tstrata_kernel_rules_Lookup) -> Tstd_Option_d7d56b19 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut r_6: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_7: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: u32 = 0u32;
let mut t_17: u8 = 0u8;
let mut t_25: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_26: u8 = 0u8;
let mut r_27: u8 = 0u8;
let mut r_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut x_30: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_31: u8 = 0u8;
let mut v_32: i64 = 0i64;
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut v_34: i64 = 0i64;
let mut v_35: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_36: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_37: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_39: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_40: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_42: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_43: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_44: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_45: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut r_46: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_47: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_48: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_49: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_50: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_51: u8 = 0u8;
let mut t_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_53: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_54: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_55: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_56: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_57: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_58: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_59: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_60: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_61: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_62: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_63: Arc<str> = Arc::<str>::from("");
let mut v_64: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_66: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_67: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_68: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut v_73: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_74: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_75: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_76: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_77: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_79: u64 = 0u64;
let mut t_80: u64 = 0u64;
let mut v_82: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_83: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_84: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_87: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_88: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_89: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_92: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_93: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_94: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_98: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_100: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_101: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_102: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_105: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_106: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_107: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_108: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_112: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_113: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_114: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_115: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_116: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_117: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_118: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_119: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_120: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_121: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_123: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_124: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_125: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_126: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_127: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_128: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_129: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_130: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_131: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_132: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_133: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_134: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_135: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_136: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_137: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_138: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_139: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_140: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_141: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_142: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_143: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_144: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_145: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_146: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_147: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_148: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_149: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut tcp_a1: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut tcp_a2: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.expr.first_missing");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_149 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_149 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
{ let __nm_s = v_3;
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
r_6 = a1.f_0.clone();
}
__nm_Tstrata_types_Scope::C1 => {
r_6 = a1.f_1.clone();
}
__nm_Tstrata_types_Scope::C2 => {
r_6 = a1.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_6;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_62 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_7 = __f0.clone();
x_8 = Tstrata_types_FieldId { f_0: v_4.clone() };
t_9 = k_std_str_char_len_96e96389(v_4.clone());
t_10 = Big::S(1i64);
t_11 = __nm_blt(t_9, t_10);
if (t_11) != 0 {
r_28 = 0u8;
} else {
t_12 = Big::S(64i64);
t_13 = k_std_str_char_len_96e96389(v_4.clone());
t_14 = __nm_blt(t_12, t_13);
if (t_14) != 0 {
r_27 = 0u8;
} else {
t_15 = Big::S(0i64);
t_16 = k_std_str_char_at_1cb2f1fd_u(v_4.clone(), t_15);
t_17 = k_std_char_is_ascii_lower_bf9a6c9e(t_16);
if (t_17) != 0 {
t_25 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_expr_first_missing_b7eaeee1_u_l_18(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_26 = k_std_str_all_chars_2cab6ee1_u(v_4, t_25);
} else {
r_26 = 0u8;
}
r_27 = r_26;
}
r_28 = r_27;
}
t_29 = ((r_28) ^ (1u8));
if (t_29) != 0 {
r_61 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
} else {
x_30 = k_strata_kernel_state_Record_get_4ef205d7_u(v_7.clone(), x_8.clone());
{ let __nm_s = x_30;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_60 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_31 = __f0.clone();
r_60 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_32 = __f0.clone();
r_60 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_33 = __f0.clone();
r_60 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_34 = __f0.clone();
r_60 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_35 = __f0.clone();
x_36 = v_35;
t_37 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_38 = a2.f_0.clone();
t_39 = t_38.f_5.clone();
t_40 = t_39.f_1.clone();
t_41 = v_7.f_1.clone();
t_42 = k_std_map_get_72d7be2b_u(t_37, t_40, t_41);
{ let __nm_s = t_42;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_46 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_43 = __f0.clone();
t_44 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_45 = v_43.f_2.clone();
r_46 = k_std_map_get_57f6cd71_u(t_44, t_45, x_8);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_46;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_49 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_47 = __f0.clone();
t_48 = v_47.f_2.clone();
r_49 = k_strata_kernel_types_FieldType_ref_target_01044950(t_48);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_49;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_58 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_50 = __f0.clone();
t_51 = v_50.f_2.clone();
if (t_51) != 0 {
r_57 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
} else {
t_52 = v_50.f_0.clone();
t_53 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a2, t_52, x_36);
{ let __nm_s = t_53;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_54 = __f0.clone();
r_56 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_55 = __f0.clone();
r_56 = v_55.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
r_57 = r_56;
}
r_58 = r_57;
}
_ => {
__nm_trap();
}
}
}
r_60 = r_58;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_59 = __f0.clone();
r_60 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_60;
}
r_62 = r_61;
}
_ => {
__nm_trap();
}
}
}
r_149 = r_62;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_63 = __f0.clone();
r_149 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Expr::C4 => {
r_149 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Expr::C5 => {
r_149 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_64 = __f0.clone();
r_149 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_65 = __f0.clone();
tcp_a0 = v_65;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_66 = __f0.clone();
t_67 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_68 = t_67;
t_70 = 0u64;
t_71 = (v_66.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.expr.first_missing");
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = v_66[__nm_ix(t_70)].clone();
{ let __nm_s = t_68.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_74 = k_strata_kernel_expr_first_missing_b7eaeee1_u(t_69, a1.clone(), a2.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_73 = __f0.clone();
r_74 = t_68;
}
_ => {
__nm_trap();
}
}
}
t_68 = r_74;
t_70 = (t_70).wrapping_add(1u64);
}
r_149 = t_68;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_75 = __f0.clone();
t_76 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_77 = t_76;
t_79 = 0u64;
t_80 = (v_75.len() as u64);
'l_L_81: loop {
__nm_tick("strata.kernel.expr.first_missing");
if ((((t_79) >= (t_80)) as u8)) != 0 {
break 'l_L_81;
} else {
}
t_78 = v_75[__nm_ix(t_79)].clone();
{ let __nm_s = t_77.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_83 = k_strata_kernel_expr_first_missing_b7eaeee1_u(t_78, a1.clone(), a2.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_82 = __f0.clone();
r_83 = t_77;
}
_ => {
__nm_trap();
}
}
}
t_77 = r_83;
t_79 = (t_79).wrapping_add(1u64);
}
r_149 = t_77;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
v_86 = __f2.clone();
t_87 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_85, a1.clone(), a2.clone());
{ let __nm_s = t_87;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_86;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_88 = __f0.clone();
r_89 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_88)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_89;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
t_92 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_90, a1.clone(), a2.clone());
{ let __nm_s = t_92;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_91;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_93 = __f0.clone();
r_94 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_93)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_94;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_95 = __f0.clone();
tcp_a0 = v_95;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_96 = __f0.clone();
tcp_a0 = v_96;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_97 = __f0.clone();
tcp_a0 = v_97;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_98 = __f0.clone();
v_99 = __f1.clone();
t_100 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_98, a1.clone(), a2.clone());
{ let __nm_s = t_100;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_99;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_101 = __f0.clone();
r_102 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_101)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_102;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
t_105 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_103, a1.clone(), a2.clone());
{ let __nm_s = t_105;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_104;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_106 = __f0.clone();
r_107 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_106)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_107;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_108 = __f0.clone();
tcp_a0 = v_108;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_109 = __f0.clone();
tcp_a0 = v_109;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_110 = __f0.clone();
tcp_a0 = v_110;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_111 = __f0.clone();
v_112 = __f1.clone();
v_113 = __f2.clone();
v_114 = __f3.clone();
t_115 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_111.clone(), a1.clone(), a2.clone());
{ let __nm_s = t_115;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_116 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_112.clone(), a1.clone(), a2.clone());
{ let __nm_s = t_116;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_118 = k_strata_kernel_expr_ancestor_missing_da576869_u(v_111, v_112, v_113, v_114, a1, a2);
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_117 = __f0.clone();
r_118 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_117)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_118;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_119 = __f0.clone();
r_120 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_120;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_121 = __f0.clone();
v_122 = __f1.clone();
v_123 = __f2.clone();
t_124 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_121, a1.clone(), a2.clone());
{ let __nm_s = t_124;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_125 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_122, a1.clone(), a2.clone());
{ let __nm_s = t_125;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_123;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_126 = __f0.clone();
r_127 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_126)) };
}
_ => {
__nm_trap();
}
}
}
r_129 = r_127;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_128 = __f0.clone();
r_129 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_128)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_129;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_130 = __f0.clone();
v_131 = __f1.clone();
v_132 = __f2.clone();
t_133 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_131, a1.clone(), a2.clone());
{ let __nm_s = t_133;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_132;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_134 = __f0.clone();
r_135 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_134)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_135;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_136 = __f0.clone();
v_137 = __f1.clone();
t_138 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_136, a1.clone(), a2.clone());
{ let __nm_s = t_138;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_137;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_139 = __f0.clone();
r_140 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_139)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_140;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
tcp_a0 = v_142;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_143 = __f0.clone();
v_144 = __f1.clone();
t_145 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_143, a1.clone(), a2.clone());
{ let __nm_s = t_145;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_144;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_146 = __f0.clone();
r_147 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_146)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_147;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_148 = __f0.clone();
tcp_a0 = v_148;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
return r_149;
}
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u_l_18(mut a0: u32) -> u8 {
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut r_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
t_19 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_19) != 0 {
r_24 = 1u8;
} else {
t_20 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_20) != 0 {
r_23 = 1u8;
} else {
t_21 = k_std_char_code_b1b749bb(a0);
t_22 = Big::S(95i64);
r_23 = __nm_beq(t_21, t_22);
}
r_24 = r_23;
}
return r_24;
}

pub fn k_strata_kernel_expr_holds_7b3c8b1f_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_f9bc265d {
let mut t_0: Tstrata_kernel_expr_Scopes = Tstrata_kernel_expr_Scopes::__nm_zero();
let mut t_1: Tstrata_kernel_model_core_tenant_rule_language_Env = Tstrata_kernel_model_core_tenant_rule_language_Env::__nm_zero();
t_0 = k_strata_kernel_expr_Scopes_new_c5fc776a(a1);
t_1 = k_strata_kernel_expr_Scopes_as_env_0b7f4305(t_0);
return k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u(a0, t_1);
}

pub fn k_strata_kernel_expr_missing_d44c9965_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstd_Option_d7d56b19 {
let mut t_0: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut v_1: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut r_2: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_0 = a1.f_7.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_af2ab5ca::C0 => {
r_2 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstd_Option_af2ab5ca::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_strata_kernel_expr_first_missing_b7eaeee1_u(a0, a1, v_1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_expr_shape_of_type_4894fda3(mut a0: Tstrata_types_FieldType) -> Tstrata_types_Shape {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
}
__nm_Tstrata_types_FieldType::C1 => {
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) };
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0.clone();
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C5) };
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
}
__nm_Tstrata_types_FieldType::C7 => {
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_expr_system_attribute_0b598687_u(mut a0: Tstrata_types_Record, mut a1: Arc<str>) -> Tstd_Option_c822ccc5 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: u64 = 0u64;
let mut t_5: i64 = 0i64;
let mut t_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_9: i64 = 0i64;
let mut t_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_13: i64 = 0i64;
let mut t_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_17: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut r_19: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_20: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_21: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_22: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_23: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_24: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
t_0 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$id")));
if (t_0) != 0 {
t_1 = a0.f_0.clone();
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(t_1)) };
r_24 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_2)) };
} else {
t_3 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$version")));
if (t_3) != 0 {
t_4 = a0.f_2.clone();
t_5 = ((t_4) as i64);
t_6 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_5)) };
r_23 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_6)) };
} else {
t_7 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$created_at")));
if (t_7) != 0 {
t_8 = a0.f_4.clone();
t_9 = t_8.f_0.clone();
t_10 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_9)) };
r_22 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_10)) };
} else {
t_11 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$updated_at")));
if (t_11) != 0 {
t_12 = a0.f_5.clone();
t_13 = t_12.f_0.clone();
t_14 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_13)) };
r_21 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_14)) };
} else {
t_15 = __nm_seq(&*(a1), &*(Arc::<str>::from("$created_by")));
if (t_15) != 0 {
t_16 = a0.f_3.clone();
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_19 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_17 = __f0.clone();
t_18 = v_17.f_0.clone();
r_19 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_18)) };
}
_ => {
__nm_trap();
}
}
}
r_20 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(r_19)) };
} else {
r_20 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
r_21 = r_20;
}
r_22 = r_21;
}
r_23 = r_22;
}
r_24 = r_23;
}
return r_24;
}

pub fn k_strata_kernel_rules_Lookup_by_field_d16e860c_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId, mut a3: Tstrata_types_Value) -> Tstrata_types_Result_ead41353 {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_1: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_2: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_18: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut t_19: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_20: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_21: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_22: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_23: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_26: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(a1.clone(), a2.clone(), a3.clone())) };
t_2 = a0.f_1.clone();
t_3 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_2, x_1.clone());
if (t_3) != 0 {
t_18 = { let __c0 = a2; let __c1 = a3; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_4(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
t_19 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_20 = t_0.f_7.clone();
x_21 = k_std_map_get_c0f25c9a_u(t_19, t_20, a1);
{ let __nm_s = x_21;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_23 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_22 = __f0.clone();
r_23 = k_std_map_values_f3310c06(v_22);
}
_ => {
__nm_trap();
}
}
}
t_24 = k_std_array_filter_7cea53a3_u(t_18, r_23);
r_26 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_24)) };
} else {
t_25 = k_strata_kernel_rules_insufficient_f1fa08ec(x_1);
r_26 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_25)) };
}
return r_26;
}

pub fn k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_14(mut cp_15: Tstrata_types_Value, mut a0: Tstrata_types_Value) -> u8 {
return k_strata_types_Value_eq_f48447d0_u(a0, cp_15);
}

pub fn k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_4(mut cp_5: Tstrata_types_FieldId, mut cp_7: Tstrata_types_Value, mut a0: Tstrata_types_Record) -> u8 {
let mut x_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_8: u8 = 0u8;
let mut v_9: i64 = 0i64;
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: i64 = 0i64;
let mut v_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_13: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_16: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut r_17: u8 = 0u8;
x_6 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, cp_5);
{ let __nm_s = x_6.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_17 = k_strata_types_Value_eq_f48447d0_u(x_6, cp_7);
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_8 = __f0.clone();
r_17 = k_strata_types_Value_eq_f48447d0_u(x_6, cp_7);
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_9 = __f0.clone();
r_17 = k_strata_types_Value_eq_f48447d0_u(x_6, cp_7);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_10 = __f0.clone();
r_17 = k_strata_types_Value_eq_f48447d0_u(x_6, cp_7);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_11 = __f0.clone();
r_17 = k_strata_types_Value_eq_f48447d0_u(x_6, cp_7);
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_12 = __f0.clone();
r_17 = k_strata_types_Value_eq_f48447d0_u(x_6, cp_7);
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_13 = __f0.clone();
t_16 = { let __c0 = cp_7; (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_14(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
r_17 = k_std_array_any_8ead2542_u(t_16, v_13);
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

pub fn k_strata_kernel_rules_Lookup_record_8d5eac75_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_RecordId) -> Tstrata_types_Result_0fb4ac60 {
let mut x_0: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_1: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_5: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_6: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
x_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(a1.clone(), a2.clone())) };
t_1 = a0.f_1.clone();
t_2 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = a0.f_0.clone();
t_4 = k_strata_kernel_state_TenantState_record_0f3416b9_u(t_3, a1, a2);
r_6 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(t_4)) };
} else {
t_5 = k_strata_kernel_rules_insufficient_f1fa08ec(x_0);
r_6 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(t_5)) };
}
return r_6;
}

pub fn k_strata_kernel_rules_Subject_record_2546f624(mut a0: Tstrata_kernel_rules_Subject) -> Tstd_Option_f8e46209 {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_1: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
t_0 = a0.f_0.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_2 = a0.f_1.clone();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_1 = __f0.clone();
r_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_1)) };
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_rules_Subject_stored_2b30de6e(mut a0: Tstrata_types_Record) -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a0.clone())) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a0)) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_rules_assigned_roles_a8e09eeb_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_PrincipalId) -> Tstd_Set_a4e5261e {
let mut t_0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut x_1: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_2: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_3: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_4: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_6: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_7: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_12: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_13: u8 = 0u8;
let mut t_14: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_15: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_16: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_30473c54_u(t_0, a0, a2.clone());
{ let __nm_s = x_1;
match &*__nm_s.v {
__nm_Tstd_Option_c3522f9c::C0 => {
r_3 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_2 = __f0.clone();
r_3 = v_2;
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
t_5 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a1);
t_6 = x_4;
t_8 = 0u64;
t_9 = (t_5.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.rules.assigned_roles");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_5[__nm_ix(t_8)].clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_12 = t_7.f_2.clone();
t_13 = k_std_set_has_f7dc0dff_u(t_11, t_12, a2.clone());
if (t_13) != 0 {
t_14 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_15 = t_7.f_3.clone();
r_16 = k_std_set_union_8cc807ba_u(t_14, t_6, t_15);
} else {
r_16 = t_6;
}
t_6 = r_16;
t_8 = (t_8).wrapping_add(1u64);
}
return t_6;
}

pub fn k_strata_kernel_rules_authorize_6067ffab_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_Principal, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut a6: Tstrata_kernel_rules_Subject, mut a7: Tstd_Option_af2ab5ca) -> Tstd_Tuple2_2c640bef {
let mut t_0: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_rules_authorize_needing_68404312_u(a0, a1, a2, a3, a4, a5, a6, a7);
t_1 = t_0.f_0.clone();
t_2 = t_0.f_1.clone();
return Tstd_Tuple2_2c640bef { f_0: t_1, f_1: t_2 };
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_Principal, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut a6: Tstrata_kernel_rules_Subject, mut a7: Tstd_Option_af2ab5ca) -> Tstd_Tuple3_77dd2460 {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut x_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_6: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_7: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_8: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut x_9: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_11: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_20: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_22: Tstd_Option_bdfa7315 = Tstd_Option_bdfa7315::__nm_zero();
let mut v_23: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_24: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_25: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_26: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut r_27: u8 = 0u8;
let mut v_28: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_29: u8 = 0u8;
let mut t_30: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_37: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_38: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_39: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_41: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_42: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_43: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_44: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_45: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_46: u64 = 0u64;
let mut t_47: u64 = 0u64;
let mut v_49: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_50: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_52: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_53: u8 = 0u8;
let mut t_54: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_55: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_56: u8 = 0u8;
let mut t_57: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_58: u8 = 0u8;
let mut t_59: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_63: u8 = 0u8;
let mut v_64: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_65: u8 = 0u8;
let mut t_66: u8 = 0u8;
let mut t_67: u8 = 0u8;
let mut t_68: u8 = 0u8;
let mut t_69: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_70: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_71: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_79: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_80: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_81: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_82: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_83: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_84: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_85: u8 = 0u8;
let mut v_86: i64 = 0i64;
let mut v_87: Arc<str> = Arc::<str>::from("");
let mut v_88: i64 = 0i64;
let mut v_89: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_90: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_91: u8 = 0u8;
let mut t_92: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_93: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_104: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_105: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_106: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut t_107: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_108: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: u8 = 0u8;
let mut r_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_117: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_118: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_119: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_120: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_121: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_122: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_123: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_131: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_132: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_133: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_134: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_135: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_136: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_137: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_138: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_139: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_140: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_141: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_142: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut x_143: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_144: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_145: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_149: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut t_150: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut v_151: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_152: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut r_153: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_154: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_155: Tstrata_types_ScopedRole = Tstrata_types_ScopedRole::__nm_zero();
let mut t_156: u64 = 0u64;
let mut t_157: u64 = 0u64;
let mut v_159: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_160: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_161: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_162: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_163: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_164: u8 = 0u8;
let mut v_165: i64 = 0i64;
let mut v_166: Arc<str> = Arc::<str>::from("");
let mut v_167: i64 = 0i64;
let mut v_168: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_169: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_170: u8 = 0u8;
let mut t_171: Tstd_Option_bdfa7315 = Tstd_Option_bdfa7315::__nm_zero();
let mut t_172: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_173: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_174: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_175: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_176: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_177: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_178: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_179: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_180: u64 = 0u64;
let mut t_181: u64 = 0u64;
let mut v_183: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_184: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_185: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_186: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_187: u8 = 0u8;
let mut t_188: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_189: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_190: u8 = 0u8;
let mut t_191: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_192: u8 = 0u8;
let mut t_193: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_194: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_195: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_196: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_197: u8 = 0u8;
let mut v_198: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_199: u8 = 0u8;
let mut t_200: u8 = 0u8;
let mut t_201: u8 = 0u8;
let mut t_202: u8 = 0u8;
let mut t_203: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_204: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_205: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_206: Arc<str> = Arc::<str>::from("");
let mut t_207: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut t_211: Arc<str> = Arc::<str>::from("");
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Arc<str> = Arc::<str>::from("");
let mut t_214: Arc<str> = Arc::<str>::from("");
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut t_216: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_217: Arc<str> = Arc::<str>::from("");
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_221: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_222: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_223: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_224: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_225: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_226: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_227: u8 = 0u8;
let mut v_228: i64 = 0i64;
let mut v_229: Arc<str> = Arc::<str>::from("");
let mut v_230: i64 = 0i64;
let mut v_231: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_232: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_233: u8 = 0u8;
let mut t_234: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_235: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_236: Arc<str> = Arc::<str>::from("");
let mut t_237: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_238: Arc<str> = Arc::<str>::from("");
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Arc<str> = Arc::<str>::from("");
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut t_245: Arc<str> = Arc::<str>::from("");
let mut t_246: Arc<str> = Arc::<str>::from("");
let mut t_247: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_248: Arc<str> = Arc::<str>::from("");
let mut t_249: Arc<str> = Arc::<str>::from("");
let mut t_250: Arc<str> = Arc::<str>::from("");
let mut t_251: Arc<str> = Arc::<str>::from("");
let mut t_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_254: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_255: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_256: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut t_257: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_258: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_259: Arc<str> = Arc::<str>::from("");
let mut t_260: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_261: Arc<str> = Arc::<str>::from("");
let mut t_262: Arc<str> = Arc::<str>::from("");
let mut t_263: Arc<str> = Arc::<str>::from("");
let mut t_264: Arc<str> = Arc::<str>::from("");
let mut t_265: Arc<str> = Arc::<str>::from("");
let mut t_266: u8 = 0u8;
let mut r_267: Arc<str> = Arc::<str>::from("");
let mut t_268: Arc<str> = Arc::<str>::from("");
let mut t_269: Arc<str> = Arc::<str>::from("");
let mut t_270: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_271: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_272: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_273: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_274: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_275: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_276: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_277: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_278: Arc<str> = Arc::<str>::from("");
let mut t_279: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Arc<str> = Arc::<str>::from("");
let mut t_282: Arc<str> = Arc::<str>::from("");
let mut t_283: Arc<str> = Arc::<str>::from("");
let mut t_284: Arc<str> = Arc::<str>::from("");
let mut t_285: Arc<str> = Arc::<str>::from("");
let mut t_286: Arc<str> = Arc::<str>::from("");
let mut t_287: Arc<str> = Arc::<str>::from("");
let mut t_288: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_289: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_290: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_291: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_292: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_293: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_294: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_295: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_296: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_297: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_298: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_299: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_300: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_301: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_302: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_303: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_304: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_305: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_306: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_307: u8 = 0u8;
let mut t_308: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_309: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut t_311: Arc<str> = Arc::<str>::from("");
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut t_314: Arc<str> = Arc::<str>::from("");
let mut t_315: Arc<str> = Arc::<str>::from("");
let mut t_316: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_317: Arc<str> = Arc::<str>::from("");
let mut t_318: Arc<str> = Arc::<str>::from("");
let mut t_319: Arc<str> = Arc::<str>::from("");
let mut t_320: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_321: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_322: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_323: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut t_324: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_325: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_326: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_327: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_328: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_329: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_330: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_331: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_332: u64 = 0u64;
let mut t_333: u64 = 0u64;
let mut v_335: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_336: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_337: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_338: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_339: u8 = 0u8;
let mut t_340: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_341: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_342: u8 = 0u8;
let mut t_343: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_344: u8 = 0u8;
let mut t_345: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_346: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_347: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_348: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_349: u8 = 0u8;
let mut v_350: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_351: u8 = 0u8;
let mut t_352: u8 = 0u8;
let mut t_353: u8 = 0u8;
let mut t_354: u8 = 0u8;
let mut t_355: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_356: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_357: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_358: Arc<str> = Arc::<str>::from("");
let mut t_359: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_360: Arc<str> = Arc::<str>::from("");
let mut t_361: Arc<str> = Arc::<str>::from("");
let mut t_362: Arc<str> = Arc::<str>::from("");
let mut t_363: Arc<str> = Arc::<str>::from("");
let mut t_364: Arc<str> = Arc::<str>::from("");
let mut t_365: Arc<str> = Arc::<str>::from("");
let mut t_366: Arc<str> = Arc::<str>::from("");
let mut t_367: Arc<str> = Arc::<str>::from("");
let mut t_368: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_369: Arc<str> = Arc::<str>::from("");
let mut t_370: Arc<str> = Arc::<str>::from("");
let mut t_371: Arc<str> = Arc::<str>::from("");
let mut t_372: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_373: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_374: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_375: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_376: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_377: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_378: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_379: u8 = 0u8;
let mut v_380: i64 = 0i64;
let mut v_381: Arc<str> = Arc::<str>::from("");
let mut v_382: i64 = 0i64;
let mut v_383: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_384: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_385: u8 = 0u8;
let mut t_386: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_387: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_388: Arc<str> = Arc::<str>::from("");
let mut t_389: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_390: Arc<str> = Arc::<str>::from("");
let mut t_391: Arc<str> = Arc::<str>::from("");
let mut t_392: Arc<str> = Arc::<str>::from("");
let mut t_393: Arc<str> = Arc::<str>::from("");
let mut t_394: Arc<str> = Arc::<str>::from("");
let mut t_395: Arc<str> = Arc::<str>::from("");
let mut t_396: Arc<str> = Arc::<str>::from("");
let mut t_397: Arc<str> = Arc::<str>::from("");
let mut t_398: Arc<str> = Arc::<str>::from("");
let mut t_399: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_400: Arc<str> = Arc::<str>::from("");
let mut t_401: Arc<str> = Arc::<str>::from("");
let mut t_402: Arc<str> = Arc::<str>::from("");
let mut t_403: Arc<str> = Arc::<str>::from("");
let mut t_404: Arc<str> = Arc::<str>::from("");
let mut t_405: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_406: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_407: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_408: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut t_409: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_410: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_411: Arc<str> = Arc::<str>::from("");
let mut t_412: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_413: Arc<str> = Arc::<str>::from("");
let mut t_414: Arc<str> = Arc::<str>::from("");
let mut t_415: Arc<str> = Arc::<str>::from("");
let mut t_416: Arc<str> = Arc::<str>::from("");
let mut t_417: Arc<str> = Arc::<str>::from("");
let mut t_418: u8 = 0u8;
let mut r_419: Arc<str> = Arc::<str>::from("");
let mut t_420: Arc<str> = Arc::<str>::from("");
let mut t_421: Arc<str> = Arc::<str>::from("");
let mut t_422: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_423: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_424: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_425: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_426: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_427: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_428: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_429: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_430: Arc<str> = Arc::<str>::from("");
let mut t_431: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_432: Arc<str> = Arc::<str>::from("");
let mut t_433: Arc<str> = Arc::<str>::from("");
let mut t_434: Arc<str> = Arc::<str>::from("");
let mut t_435: Arc<str> = Arc::<str>::from("");
let mut t_436: Arc<str> = Arc::<str>::from("");
let mut t_437: Arc<str> = Arc::<str>::from("");
let mut t_438: Arc<str> = Arc::<str>::from("");
let mut t_439: Arc<str> = Arc::<str>::from("");
let mut t_440: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_441: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_442: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_443: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_444: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_445: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_446: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_447: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_448: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_449: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_450: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_451: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_452: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_453: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_454: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_455: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_456: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_457: Arc<str> = Arc::<str>::from("");
let mut t_458: Arc<str> = Arc::<str>::from("");
let mut t_459: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_460: Arc<str> = Arc::<str>::from("");
let mut t_461: u8 = 0u8;
let mut r_462: Arc<str> = Arc::<str>::from("");
let mut t_463: Arc<str> = Arc::<str>::from("");
let mut t_464: Arc<str> = Arc::<str>::from("");
let mut t_465: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_466: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_467: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_468: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_469: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_470: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_471: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_472: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_473: Arc<str> = Arc::<str>::from("");
let mut t_474: Arc<str> = Arc::<str>::from("");
let mut t_475: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_476: Arc<str> = Arc::<str>::from("");
let mut t_477: Arc<str> = Arc::<str>::from("");
let mut t_478: Arc<str> = Arc::<str>::from("");
let mut t_479: Arc<str> = Arc::<str>::from("");
let mut t_480: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_481: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_482: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_483: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_484: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_485: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_486: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_487: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_488: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut x_489: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_490: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_491: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_492: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_493: Big = Big::default();
let mut t_494: Big = Big::default();
let mut t_495: u8 = 0u8;
let mut t_496: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_497: Arc<str> = Arc::<str>::from("");
let mut t_498: Arc<str> = Arc::<str>::from("");
let mut t_499: Arc<str> = Arc::<str>::from("");
let mut t_500: Arc<str> = Arc::<str>::from("");
let mut t_501: Arc<str> = Arc::<str>::from("");
let mut t_502: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_503: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_504: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_505: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_506: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_507: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut r_508: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut r_509: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut r_510: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a2.clone());
t_1 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_2 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_3 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_2));
x_4 = __nm_cat(&*(t_1), &*(t_3));
t_5 = k_strata_kernel_rules_Subject_record_2546f624(a6.clone());
t_6 = a6.f_0.clone();
t_7 = a6.f_1.clone();
t_8 = k_std_map_empty_a5915e25();
x_9 = Tstrata_kernel_expr_Env { f_0: t_5, f_1: t_6, f_2: t_7, f_3: t_8, f_4: a3, f_5: a2.clone(), f_6: x_0.clone(), f_7: a7 };
t_10 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_12 = k_std_set_has_4580e789_u(t_10, x_0.clone(), t_11);
if (t_12) != 0 {
t_13 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_14 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_15 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_16 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_15));
t_17 = __nm_cat(&*(t_14), &*(t_16));
t_18 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("policy:builtin_owner"), t_17);
t_19 = { let mut __t = t_13; let __v = t_18; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_20 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
r_510 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_19, f_2: t_20 };
} else {
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_21 = __f0.clone();
t_22 = k_strata_kernel_schema_ObjectAction_of_55de556e(a4.clone());
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_bdfa7315::C0 => {
r_27 = 0u8;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
v_23 = __f0.clone();
t_24 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_25 = k_strata_kernel_rules_effective_permission_f4c239b6_u(a0, a2.clone());
t_26 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(v_21, v_23)) };
r_27 = k_std_set_has_81408bc7_u(t_24, t_25, t_26);
}
_ => {
__nm_trap();
}
}
}
r_29 = r_27;
}
__nm_Tstrata_types_Resource::C1 => {
r_29 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_29 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_29 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_28 = __f0.clone();
r_29 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_29) != 0 {
t_30 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_31 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_32 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_33 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_32));
t_34 = __nm_cat(&*(t_31), &*(t_33));
t_35 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("permission:role"), t_34);
t_36 = { let mut __t = t_30; let __v = t_35; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_37 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
r_509 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_36, f_2: t_37 };
} else {
t_38 = a1.f_6.clone();
t_39 = k_std_map_values_8f64977d(t_38);
t_40 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_41 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_42 = Tstd_Tuple2_921eda06 { f_0: t_40, f_1: t_41 };
t_43 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_42)) };
t_44 = t_43;
t_46 = 0u64;
t_47 = (t_39.len() as u64);
'l_L_48: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
if ((((t_46) >= (t_47)) as u8)) != 0 {
break 'l_L_48;
} else {
}
t_45 = t_39[__nm_ix(t_46)].clone();
{ let __nm_s = t_44;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
v_49 = __f0.clone();
r_142 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_49)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
v_50 = __f0.clone();
t_51 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_52 = t_45.f_1.clone();
t_53 = k_std_set_has_4580e789_u(t_51, x_0.clone(), t_52);
t_54 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_55 = t_45.f_3.clone();
t_56 = k_std_set_has_996aac9e_u(t_54, t_55, a4.clone());
t_57 = t_45.f_2.clone();
t_58 = k_strata_types_Resource_eq_ea274497_u(t_57, a5.clone());
t_59 = t_45.f_2.clone();
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_60 = __f0.clone();
r_65 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_61 = __f0.clone();
r_63 = 1u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_63 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_63 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_63 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_62 = __f0.clone();
r_63 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_65 = r_63;
}
__nm_Tstrata_types_Resource::C2 => {
r_65 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_65 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_64 = __f0.clone();
r_65 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_66 = ((t_58) | (r_65));
t_67 = ((t_56) & (t_66));
t_68 = ((t_53) & (t_67));
if (t_68) != 0 {
t_69 = t_45.f_4.clone();
{ let __nm_s = t_69;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_70 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_71 = t_45.f_0.clone();
t_72 = t_71.f_0.clone();
t_73 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_72));
t_74 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_75 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_76 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_75));
t_77 = __nm_cat(&*(t_74), &*(t_76));
t_78 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_73, t_77);
t_79 = { let mut __t = t_70; let __v = t_78; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_80 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_81 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_79, f_2: t_80 };
r_137 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_81)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_82 = __f0.clone();
t_83 = k_strata_kernel_expr_eval_1a19cd7b_u(v_82.clone(), x_9.clone());
{ let __nm_s = t_83;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_84 = __f0.clone();
{ let __nm_s = v_84.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_91 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_85 = __f0.clone();
r_91 = v_85;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_86 = __f0.clone();
r_91 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_87 = __f0.clone();
r_91 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_88 = __f0.clone();
r_91 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_89 = __f0.clone();
r_91 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_90 = __f0.clone();
r_91 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_91) != 0 {
t_92 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_93 = t_45.f_0.clone();
t_94 = t_93.f_0.clone();
t_95 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_94));
t_96 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_97 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_98 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_97));
t_99 = __nm_cat(&*(t_96), &*(t_98));
t_100 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_82);
t_101 = __nm_cat(&*(Arc::<str>::from(" where ")), &*(t_100));
t_102 = __nm_cat(&*(t_99), &*(t_101));
t_103 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_95, t_102);
t_104 = { let mut __t = t_92; let __v = t_103; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_105 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_106 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_104, f_2: t_105 };
r_120 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_106)) };
} else {
t_107 = v_50.f_0.clone();
t_108 = t_45.f_0.clone();
t_109 = t_108.f_0.clone();
t_110 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_109));
t_111 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_82);
t_112 = k_strata_kernel_types_Value_is_null_1f043704(v_84);
if (t_112) != 0 {
r_113 = Arc::<str>::from("null");
} else {
r_113 = Arc::<str>::from("false");
}
t_114 = __nm_cat(&*(Arc::<str>::from(" is ")), &*(r_113));
t_115 = __nm_cat(&*(t_111), &*(t_114));
t_116 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_110, t_115);
t_117 = { let mut __t = t_107; let __v = t_116; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_118 = v_50.f_1.clone();
t_119 = Tstd_Tuple2_921eda06 { f_0: t_117, f_1: t_118 };
r_120 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_119)) };
}
r_136 = r_120;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_121 = __f0.clone();
t_122 = v_50.f_0.clone();
t_123 = t_45.f_0.clone();
t_124 = t_123.f_0.clone();
t_125 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_124));
t_126 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_82.clone());
t_127 = v_121.f_0.clone();
t_128 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_127));
t_129 = __nm_cat(&*(t_126), &*(t_128));
t_130 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_125, t_129);
t_131 = { let mut __t = t_122; let __v = t_130; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_132 = v_50.f_1.clone();
{ let __nm_s = t_132;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_134 = k_strata_kernel_expr_missing_d44c9965_u(v_82, x_9.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_133 = __f0.clone();
r_134 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_133)) };
}
_ => {
__nm_trap();
}
}
}
t_135 = Tstd_Tuple2_921eda06 { f_0: t_131, f_1: r_134 };
r_136 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_135)) };
}
_ => {
__nm_trap();
}
}
}
r_137 = r_136;
}
_ => {
__nm_trap();
}
}
}
r_141 = r_137;
} else {
t_138 = v_50.f_0.clone();
t_139 = v_50.f_1.clone();
t_140 = Tstd_Tuple2_921eda06 { f_0: t_138, f_1: t_139 };
r_141 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_140)) };
}
r_142 = r_141;
}
_ => {
__nm_trap();
}
}
}
t_44 = r_142;
t_46 = (t_46).wrapping_add(1u64);
}
x_143 = t_44;
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_153 = Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}
__nm_Tstrata_types_Principal::C1 => {
r_153 = Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_144 = __f0.clone();
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_145 = __f0.clone();
t_149 = { let __c0 = v_145; (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_rules_authorize_needing_68404312_u_l_146(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_150 = k_strata_kernel_scoped_of_8d431571_u(a1.clone(), v_144);
r_152 = k_std_array_filter_718768e5_u(t_149, t_150);
}
__nm_Tstrata_types_Resource::C1 => {
r_152 = Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}
__nm_Tstrata_types_Resource::C2 => {
r_152 = Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}
__nm_Tstrata_types_Resource::C3 => {
r_152 = Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_151 = __f0.clone();
r_152 = Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}
_ => {
__nm_trap();
}
}
}
r_153 = r_152;
}
_ => {
__nm_trap();
}
}
}
t_154 = x_143;
t_156 = 0u64;
t_157 = (r_153.len() as u64);
'l_L_158: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
if ((((t_156) >= (t_157)) as u8)) != 0 {
break 'l_L_158;
} else {
}
t_155 = r_153[__nm_ix(t_156)].clone();
{ let __nm_s = t_154;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
v_159 = __f0.clone();
r_488 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_159)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
v_160 = __f0.clone();
t_161 = t_155.f_3.clone();
t_162 = k_strata_kernel_expr_eval_1a19cd7b_u(t_161, x_9.clone());
{ let __nm_s = t_162;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_163 = __f0.clone();
{ let __nm_s = v_163.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_170 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_164 = __f0.clone();
r_170 = v_164;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_165 = __f0.clone();
r_170 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_166 = __f0.clone();
r_170 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_167 = __f0.clone();
r_170 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_168 = __f0.clone();
r_170 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_169 = __f0.clone();
r_170 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_170) != 0 {
t_171 = k_strata_kernel_schema_ObjectAction_of_55de556e(a4.clone());
{ let __nm_s = t_171;
match &*__nm_s.v {
__nm_Tstd_Option_bdfa7315::C0 => {
t_172 = a1.f_6.clone();
t_173 = k_std_map_values_8f64977d(t_172);
t_174 = v_160.f_0.clone();
t_175 = v_160.f_1.clone();
t_176 = Tstd_Tuple2_921eda06 { f_0: t_174, f_1: t_175 };
t_177 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_176)) };
t_178 = t_177;
t_180 = 0u64;
t_181 = (t_173.len() as u64);
'l_L_182: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
if ((((t_180) >= (t_181)) as u8)) != 0 {
break 'l_L_182;
} else {
}
t_179 = t_173[__nm_ix(t_180)].clone();
{ let __nm_s = t_178;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
v_183 = __f0.clone();
r_300 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_183)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
v_184 = __f0.clone();
t_185 = t_179.f_1.clone();
t_186 = t_155.f_1.clone();
t_187 = k_strata_types_RoleId_eq_72a603d0_u(t_185, t_186);
t_188 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_189 = t_179.f_3.clone();
t_190 = k_std_set_has_996aac9e_u(t_188, t_189, a4.clone());
t_191 = t_179.f_2.clone();
t_192 = k_strata_types_Resource_eq_ea274497_u(t_191, a5.clone());
t_193 = t_179.f_2.clone();
{ let __nm_s = t_193;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_194 = __f0.clone();
r_199 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_195 = __f0.clone();
r_197 = 1u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_197 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_197 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_197 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_196 = __f0.clone();
r_197 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_199 = r_197;
}
__nm_Tstrata_types_Resource::C2 => {
r_199 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_199 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_198 = __f0.clone();
r_199 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_200 = ((t_192) | (r_199));
t_201 = ((t_190) & (t_200));
t_202 = ((t_187) & (t_201));
if (t_202) != 0 {
t_203 = t_179.f_4.clone();
{ let __nm_s = t_203;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_204 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_205 = t_179.f_0.clone();
t_206 = t_205.f_0.clone();
t_207 = t_155.f_1.clone();
t_208 = t_207.f_0.clone();
t_209 = __nm_cat(&*(Arc::<str>::from(":scoped:")), &*(t_208));
t_210 = __nm_cat(&*(t_206), &*(t_209));
t_211 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_210));
t_212 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_213 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_214 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_213));
t_215 = __nm_cat(&*(t_212), &*(t_214));
t_216 = t_155.f_3.clone();
t_217 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_216);
t_218 = __nm_cat(&*(Arc::<str>::from(" where ")), &*(t_217));
t_219 = __nm_cat(&*(t_215), &*(t_218));
t_220 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_211, t_219);
t_221 = { let mut __t = t_204; let __v = t_220; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_222 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_223 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_221, f_2: t_222 };
r_295 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_223)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_224 = __f0.clone();
t_225 = k_strata_kernel_expr_eval_1a19cd7b_u(v_224.clone(), x_9.clone());
{ let __nm_s = t_225;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_226 = __f0.clone();
{ let __nm_s = v_226.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_233 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_227 = __f0.clone();
r_233 = v_227;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_228 = __f0.clone();
r_233 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_229 = __f0.clone();
r_233 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_230 = __f0.clone();
r_233 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_231 = __f0.clone();
r_233 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_232 = __f0.clone();
r_233 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_233) != 0 {
t_234 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_235 = t_179.f_0.clone();
t_236 = t_235.f_0.clone();
t_237 = t_155.f_1.clone();
t_238 = t_237.f_0.clone();
t_239 = __nm_cat(&*(Arc::<str>::from(":scoped:")), &*(t_238));
t_240 = __nm_cat(&*(t_236), &*(t_239));
t_241 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_240));
t_242 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_243 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_244 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_243));
t_245 = __nm_cat(&*(t_242), &*(t_244));
t_246 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_224);
t_247 = t_155.f_3.clone();
t_248 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_247);
t_249 = __nm_cat(&*(Arc::<str>::from(" and ")), &*(t_248));
t_250 = __nm_cat(&*(t_246), &*(t_249));
t_251 = __nm_cat(&*(Arc::<str>::from(" where ")), &*(t_250));
t_252 = __nm_cat(&*(t_245), &*(t_251));
t_253 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_241, t_252);
t_254 = { let mut __t = t_234; let __v = t_253; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_255 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_256 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_254, f_2: t_255 };
r_274 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_256)) };
} else {
t_257 = v_184.f_0.clone();
t_258 = t_179.f_0.clone();
t_259 = t_258.f_0.clone();
t_260 = t_155.f_1.clone();
t_261 = t_260.f_0.clone();
t_262 = __nm_cat(&*(Arc::<str>::from(":scoped:")), &*(t_261));
t_263 = __nm_cat(&*(t_259), &*(t_262));
t_264 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_263));
t_265 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_224);
t_266 = k_strata_kernel_types_Value_is_null_1f043704(v_226);
if (t_266) != 0 {
r_267 = Arc::<str>::from("null");
} else {
r_267 = Arc::<str>::from("false");
}
t_268 = __nm_cat(&*(Arc::<str>::from(" is ")), &*(r_267));
t_269 = __nm_cat(&*(t_265), &*(t_268));
t_270 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_264, t_269);
t_271 = { let mut __t = t_257; let __v = t_270; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_272 = v_184.f_1.clone();
t_273 = Tstd_Tuple2_921eda06 { f_0: t_271, f_1: t_272 };
r_274 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_273)) };
}
r_294 = r_274;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_275 = __f0.clone();
t_276 = v_184.f_0.clone();
t_277 = t_179.f_0.clone();
t_278 = t_277.f_0.clone();
t_279 = t_155.f_1.clone();
t_280 = t_279.f_0.clone();
t_281 = __nm_cat(&*(Arc::<str>::from(":scoped:")), &*(t_280));
t_282 = __nm_cat(&*(t_278), &*(t_281));
t_283 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_282));
t_284 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_224.clone());
t_285 = v_275.f_0.clone();
t_286 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_285));
t_287 = __nm_cat(&*(t_284), &*(t_286));
t_288 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_283, t_287);
t_289 = { let mut __t = t_276; let __v = t_288; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_290 = v_184.f_1.clone();
{ let __nm_s = t_290;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_292 = k_strata_kernel_expr_missing_d44c9965_u(v_224, x_9.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_291 = __f0.clone();
r_292 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_291)) };
}
_ => {
__nm_trap();
}
}
}
t_293 = Tstd_Tuple2_921eda06 { f_0: t_289, f_1: r_292 };
r_294 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_293)) };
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
r_299 = r_295;
} else {
t_296 = v_184.f_0.clone();
t_297 = v_184.f_1.clone();
t_298 = Tstd_Tuple2_921eda06 { f_0: t_296, f_1: t_297 };
r_299 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_298)) };
}
r_300 = r_299;
}
_ => {
__nm_trap();
}
}
}
t_178 = r_300;
t_180 = (t_180).wrapping_add(1u64);
}
r_454 = t_178;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
v_301 = __f0.clone();
t_302 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_303 = t_155.f_1.clone();
t_304 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(a1.clone(), t_303);
t_305 = t_155.f_2.clone();
t_306 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(t_305, v_301)) };
t_307 = k_std_set_has_81408bc7_u(t_302, t_304, t_306);
if (t_307) != 0 {
t_308 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_309 = t_155.f_1.clone();
t_310 = t_309.f_0.clone();
t_311 = __nm_cat(&*(Arc::<str>::from("permission:scoped:")), &*(t_310));
t_312 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_313 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_314 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_313));
t_315 = __nm_cat(&*(t_312), &*(t_314));
t_316 = t_155.f_3.clone();
t_317 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_316);
t_318 = __nm_cat(&*(Arc::<str>::from(" where ")), &*(t_317));
t_319 = __nm_cat(&*(t_315), &*(t_318));
t_320 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_311, t_319);
t_321 = { let mut __t = t_308; let __v = t_320; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_322 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_323 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_321, f_2: t_322 };
r_453 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_323)) };
} else {
t_324 = a1.f_6.clone();
t_325 = k_std_map_values_8f64977d(t_324);
t_326 = v_160.f_0.clone();
t_327 = v_160.f_1.clone();
t_328 = Tstd_Tuple2_921eda06 { f_0: t_326, f_1: t_327 };
t_329 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_328)) };
t_330 = t_329;
t_332 = 0u64;
t_333 = (t_325.len() as u64);
'l_L_334: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
if ((((t_332) >= (t_333)) as u8)) != 0 {
break 'l_L_334;
} else {
}
t_331 = t_325[__nm_ix(t_332)].clone();
{ let __nm_s = t_330;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
v_335 = __f0.clone();
r_452 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_335)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
v_336 = __f0.clone();
t_337 = t_331.f_1.clone();
t_338 = t_155.f_1.clone();
t_339 = k_strata_types_RoleId_eq_72a603d0_u(t_337, t_338);
t_340 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_341 = t_331.f_3.clone();
t_342 = k_std_set_has_996aac9e_u(t_340, t_341, a4.clone());
t_343 = t_331.f_2.clone();
t_344 = k_strata_types_Resource_eq_ea274497_u(t_343, a5.clone());
t_345 = t_331.f_2.clone();
{ let __nm_s = t_345;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_346 = __f0.clone();
r_351 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_347 = __f0.clone();
r_349 = 1u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_349 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_349 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_349 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_348 = __f0.clone();
r_349 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_351 = r_349;
}
__nm_Tstrata_types_Resource::C2 => {
r_351 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_351 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_350 = __f0.clone();
r_351 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_352 = ((t_344) | (r_351));
t_353 = ((t_342) & (t_352));
t_354 = ((t_339) & (t_353));
if (t_354) != 0 {
t_355 = t_331.f_4.clone();
{ let __nm_s = t_355;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_356 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_357 = t_331.f_0.clone();
t_358 = t_357.f_0.clone();
t_359 = t_155.f_1.clone();
t_360 = t_359.f_0.clone();
t_361 = __nm_cat(&*(Arc::<str>::from(":scoped:")), &*(t_360));
t_362 = __nm_cat(&*(t_358), &*(t_361));
t_363 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_362));
t_364 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_365 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_366 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_365));
t_367 = __nm_cat(&*(t_364), &*(t_366));
t_368 = t_155.f_3.clone();
t_369 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_368);
t_370 = __nm_cat(&*(Arc::<str>::from(" where ")), &*(t_369));
t_371 = __nm_cat(&*(t_367), &*(t_370));
t_372 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_363, t_371);
t_373 = { let mut __t = t_356; let __v = t_372; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_374 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_375 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_373, f_2: t_374 };
r_447 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_375)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_376 = __f0.clone();
t_377 = k_strata_kernel_expr_eval_1a19cd7b_u(v_376.clone(), x_9.clone());
{ let __nm_s = t_377;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_378 = __f0.clone();
{ let __nm_s = v_378.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_385 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_379 = __f0.clone();
r_385 = v_379;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_380 = __f0.clone();
r_385 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_381 = __f0.clone();
r_385 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_382 = __f0.clone();
r_385 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_383 = __f0.clone();
r_385 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_384 = __f0.clone();
r_385 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_385) != 0 {
t_386 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_387 = t_331.f_0.clone();
t_388 = t_387.f_0.clone();
t_389 = t_155.f_1.clone();
t_390 = t_389.f_0.clone();
t_391 = __nm_cat(&*(Arc::<str>::from(":scoped:")), &*(t_390));
t_392 = __nm_cat(&*(t_388), &*(t_391));
t_393 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_392));
t_394 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_395 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_396 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_395));
t_397 = __nm_cat(&*(t_394), &*(t_396));
t_398 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_376);
t_399 = t_155.f_3.clone();
t_400 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_399);
t_401 = __nm_cat(&*(Arc::<str>::from(" and ")), &*(t_400));
t_402 = __nm_cat(&*(t_398), &*(t_401));
t_403 = __nm_cat(&*(Arc::<str>::from(" where ")), &*(t_402));
t_404 = __nm_cat(&*(t_397), &*(t_403));
t_405 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_393, t_404);
t_406 = { let mut __t = t_386; let __v = t_405; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_407 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_408 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_406, f_2: t_407 };
r_426 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_408)) };
} else {
t_409 = v_336.f_0.clone();
t_410 = t_331.f_0.clone();
t_411 = t_410.f_0.clone();
t_412 = t_155.f_1.clone();
t_413 = t_412.f_0.clone();
t_414 = __nm_cat(&*(Arc::<str>::from(":scoped:")), &*(t_413));
t_415 = __nm_cat(&*(t_411), &*(t_414));
t_416 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_415));
t_417 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_376);
t_418 = k_strata_kernel_types_Value_is_null_1f043704(v_378);
if (t_418) != 0 {
r_419 = Arc::<str>::from("null");
} else {
r_419 = Arc::<str>::from("false");
}
t_420 = __nm_cat(&*(Arc::<str>::from(" is ")), &*(r_419));
t_421 = __nm_cat(&*(t_417), &*(t_420));
t_422 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_416, t_421);
t_423 = { let mut __t = t_409; let __v = t_422; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_424 = v_336.f_1.clone();
t_425 = Tstd_Tuple2_921eda06 { f_0: t_423, f_1: t_424 };
r_426 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_425)) };
}
r_446 = r_426;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_427 = __f0.clone();
t_428 = v_336.f_0.clone();
t_429 = t_331.f_0.clone();
t_430 = t_429.f_0.clone();
t_431 = t_155.f_1.clone();
t_432 = t_431.f_0.clone();
t_433 = __nm_cat(&*(Arc::<str>::from(":scoped:")), &*(t_432));
t_434 = __nm_cat(&*(t_430), &*(t_433));
t_435 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_434));
t_436 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_376.clone());
t_437 = v_427.f_0.clone();
t_438 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_437));
t_439 = __nm_cat(&*(t_436), &*(t_438));
t_440 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_435, t_439);
t_441 = { let mut __t = t_428; let __v = t_440; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_442 = v_336.f_1.clone();
{ let __nm_s = t_442;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_444 = k_strata_kernel_expr_missing_d44c9965_u(v_376, x_9.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_443 = __f0.clone();
r_444 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_443)) };
}
_ => {
__nm_trap();
}
}
}
t_445 = Tstd_Tuple2_921eda06 { f_0: t_441, f_1: r_444 };
r_446 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_445)) };
}
_ => {
__nm_trap();
}
}
}
r_447 = r_446;
}
_ => {
__nm_trap();
}
}
}
r_451 = r_447;
} else {
t_448 = v_336.f_0.clone();
t_449 = v_336.f_1.clone();
t_450 = Tstd_Tuple2_921eda06 { f_0: t_448, f_1: t_449 };
r_451 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_450)) };
}
r_452 = r_451;
}
_ => {
__nm_trap();
}
}
}
t_330 = r_452;
t_332 = (t_332).wrapping_add(1u64);
}
r_453 = t_330;
}
r_454 = r_453;
}
_ => {
__nm_trap();
}
}
}
r_469 = r_454;
} else {
t_455 = v_160.f_0.clone();
t_456 = t_155.f_1.clone();
t_457 = t_456.f_0.clone();
t_458 = __nm_cat(&*(Arc::<str>::from("scope:")), &*(t_457));
t_459 = t_155.f_3.clone();
t_460 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_459);
t_461 = k_strata_kernel_types_Value_is_null_1f043704(v_163);
if (t_461) != 0 {
r_462 = Arc::<str>::from("null");
} else {
r_462 = Arc::<str>::from("false");
}
t_463 = __nm_cat(&*(Arc::<str>::from(" is ")), &*(r_462));
t_464 = __nm_cat(&*(t_460), &*(t_463));
t_465 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_458, t_464);
t_466 = { let mut __t = t_455; let __v = t_465; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_467 = v_160.f_1.clone();
t_468 = Tstd_Tuple2_921eda06 { f_0: t_466, f_1: t_467 };
r_469 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_468)) };
}
r_487 = r_469;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_470 = __f0.clone();
t_471 = v_160.f_0.clone();
t_472 = t_155.f_1.clone();
t_473 = t_472.f_0.clone();
t_474 = __nm_cat(&*(Arc::<str>::from("scope:")), &*(t_473));
t_475 = t_155.f_3.clone();
t_476 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_475);
t_477 = v_470.f_0.clone();
t_478 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_477));
t_479 = __nm_cat(&*(t_476), &*(t_478));
t_480 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_474, t_479);
t_481 = { let mut __t = t_471; let __v = t_480; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_482 = v_160.f_1.clone();
{ let __nm_s = t_482;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_483 = t_155.f_3.clone();
r_485 = k_strata_kernel_expr_missing_d44c9965_u(t_483, x_9.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_484 = __f0.clone();
r_485 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_484)) };
}
_ => {
__nm_trap();
}
}
}
t_486 = Tstd_Tuple2_921eda06 { f_0: t_481, f_1: r_485 };
r_487 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_486)) };
}
_ => {
__nm_trap();
}
}
}
r_488 = r_487;
}
_ => {
__nm_trap();
}
}
}
t_154 = r_488;
t_156 = (t_156).wrapping_add(1u64);
}
x_489 = t_154;
{ let __nm_s = x_489;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
v_490 = __f0.clone();
r_508 = v_490;
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
v_491 = __f0.clone();
t_492 = v_491.f_0.clone();
t_493 = __nm_bofu((((t_492.len() as u64)) as u128));
t_494 = Big::S(0i64);
t_495 = __nm_beq(t_493, t_494);
if (t_495) != 0 {
t_496 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_497 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_498 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_499 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_498));
t_500 = __nm_cat(&*(t_497), &*(t_499));
t_501 = __nm_cat(&*(Arc::<str>::from("no policy grants ")), &*(t_500));
t_502 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("policy:none"), t_501);
t_503 = { let mut __t = t_496; let __v = t_502; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_504 = v_491.f_1.clone();
r_507 = Tstd_Tuple3_77dd2460 { f_0: 0u8, f_1: t_503, f_2: t_504 };
} else {
t_505 = v_491.f_0.clone();
t_506 = v_491.f_1.clone();
r_507 = Tstd_Tuple3_77dd2460 { f_0: 0u8, f_1: t_505, f_2: t_506 };
}
r_508 = r_507;
}
_ => {
__nm_trap();
}
}
}
r_509 = r_508;
}
r_510 = r_509;
}
return r_510;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_l_146(mut cp_148: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
t_147 = a0.f_2.clone();
return k_strata_types_ObjectTypeId_eq_ee014195_u(t_147, cp_148);
}

pub fn k_strata_kernel_rules_effective_permission_f4c239b6_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> Tstd_Set_1aa56dfa {
let mut t_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_2: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_3: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_4: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_9: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_10: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1);
t_1 = k_std_set_elements_7ed4fff1(t_0);
t_2 = k_std_set_empty_8023d987();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.rules.effective_permissions");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_9 = a0.f_5.clone();
t_10 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(t_9, t_4);
t_3 = k_std_set_union_b5836fc7_u(t_8, t_3, t_10);
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_rules_holds_any_eacfda35_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_1aa56dfa) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_2: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_6: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_7: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
t_0 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1.clone());
t_2 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_3 = k_std_set_has_4580e789_u(t_0, t_1, t_2);
t_4 = Big::S(0i64);
t_5 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_rules_effective_permission_f4c239b6_u(a0, a1);
t_7 = k_std_set_inter_36593ffd_u(t_5, t_6, a2);
t_8 = k_std_set_size_39a57594(t_7);
t_9 = __nm_blt(t_4, t_8);
return ((t_3) | (t_9));
}

pub fn k_strata_kernel_rules_holds_policy_power_6059967a_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Action, mut a3: Tstrata_types_Resource, mut a4: Tstd_Option_28e54c83) -> u8 {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_3: u8 = 0u8;
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_5: Tstd_Option_bdfa7315 = Tstd_Option_bdfa7315::__nm_zero();
let mut v_6: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_8: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_9: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut r_10: u8 = 0u8;
let mut v_11: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_12: u8 = 0u8;
let mut t_13: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_34: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8> = (Arc::new(|_p0: Tstrata_types_PolicyDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>);
let mut t_35: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut r_37: u8 = 0u8;
let mut r_38: u8 = 0u8;
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1.clone());
t_1 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_3 = k_std_set_has_4580e789_u(t_1, x_0.clone(), t_2);
if (t_3) != 0 {
r_38 = 1u8;
} else {
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_4 = __f0.clone();
t_5 = k_strata_kernel_schema_ObjectAction_of_55de556e(a2.clone());
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_bdfa7315::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_rules_effective_permission_f4c239b6_u(a0.clone(), a1);
t_9 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(v_4, v_6)) };
r_10 = k_std_set_has_81408bc7_u(t_7, t_8, t_9);
}
_ => {
__nm_trap();
}
}
}
r_12 = r_10;
}
__nm_Tstrata_types_Resource::C1 => {
r_12 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_12 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_12 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_11 = __f0.clone();
r_12 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_12) != 0 {
r_37 = 1u8;
} else {
t_13 = a0.f_5.clone();
t_34 = { let __c0 = x_0; let __c1 = a2; let __c2 = a3; let __c3 = a4; (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_rules_holds_policy_power_6059967a_u_l_14(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
t_35 = t_13.f_6.clone();
t_36 = k_std_map_values_8f64977d(t_35);
r_37 = k_std_array_any_44989b9c_u(t_34, t_36);
}
r_38 = r_37;
}
return r_38;
}

pub fn k_strata_kernel_rules_holds_policy_power_6059967a_u_l_14(mut cp_16: Tstd_Set_a4e5261e, mut cp_21: Tstrata_types_Action, mut cp_24: Tstrata_types_Resource, mut cp_30: Tstd_Option_28e54c83, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut t_15: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_17: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_20: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_22: u8 = 0u8;
let mut t_23: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_25: u8 = 0u8;
let mut t_26: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_28: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_29: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut r_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
t_15 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_17 = a0.f_1.clone();
t_18 = k_std_set_has_4580e789_u(t_15, cp_16, t_17);
t_19 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_20 = a0.f_3.clone();
t_22 = k_std_set_has_996aac9e_u(t_19, t_20, cp_21);
t_23 = a0.f_2.clone();
t_25 = k_strata_kernel_rules_resource_covers_f6c63b48_u(t_23, cp_24);
t_26 = a0.f_4.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_31 = 1u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_27 = __f0.clone();
t_28 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_29 = a0.f_4.clone();
r_31 = k_std_Option_eq_bcc6a724_u(t_28, t_29, cp_30);
}
_ => {
__nm_trap();
}
}
}
t_32 = ((t_25) & (r_31));
t_33 = ((t_22) & (t_32));
return ((t_18) & (t_33));
}

pub fn k_strata_kernel_rules_holds_power_ba340abd_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Action, mut a3: Tstrata_types_Resource) -> u8 {
let mut t_0: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
t_0 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
return k_strata_kernel_rules_holds_policy_power_6059967a_u(a0, a1, a2, a3, t_0);
}

pub fn k_strata_kernel_rules_insufficient_f1fa08ec(mut a0: Tstrata_types_StateNeed) -> Tstrata_types_DomainError {
let mut x_0: Arc<str> = Arc::<str>::from("");
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut x_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_6: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
x_0 = k_strata_kernel_debug_types_StateNeed_daab0f04(a0.clone());
x_1 = __nm_cat(&*(Arc::<str>::from("the snapshot does not cover ")), &*(x_0.clone()));
x_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("coverage"), x_0);
t_3 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
t_4 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_5 = { let mut __t = t_4; let __v = x_2; __nm_push("strata.kernel.rules.insufficient", &mut __t, __v); __t };
t_6 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(a0)) };
return Tstrata_types_DomainError { f_0: t_3, f_1: x_1, f_2: t_5, f_3: t_6 };
}

pub fn k_strata_kernel_rules_may_attempt_b0c6b353_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Action, mut a3: Tstrata_types_Resource) -> u8 {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Tstd_Option_bdfa7315 = Tstd_Option_bdfa7315::__nm_zero();
let mut v_3: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_5: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_6: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut r_7: u8 = 0u8;
let mut v_8: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_9: u8 = 0u8;
let mut x_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_13: u8 = 0u8;
let mut t_14: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_36: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8> = (Arc::new(|_p0: Tstrata_types_PolicyDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>);
let mut t_37: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_38: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut t_41: u8 = 0u8;
let mut t_42: u8 = 0u8;
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1.clone());
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_schema_ObjectAction_of_55de556e(a2.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_bdfa7315::C0 => {
r_7 = 0u8;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
v_3 = __f0.clone();
t_4 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_rules_effective_permission_f4c239b6_u(a0.clone(), a1.clone());
t_6 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(v_1, v_3)) };
r_7 = k_std_set_has_81408bc7_u(t_4, t_5, t_6);
}
_ => {
__nm_trap();
}
}
}
r_9 = r_7;
}
__nm_Tstrata_types_Resource::C1 => {
r_9 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_9 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_9 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_8 = __f0.clone();
r_9 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_13 = k_std_set_has_4580e789_u(t_11, x_0.clone(), t_12);
t_14 = a0.f_5.clone();
t_36 = { let __c0 = x_0; let __c1 = a2.clone(); let __c2 = a3.clone(); (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_rules_may_attempt_b0c6b353_u_l_15(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
t_37 = t_14.f_6.clone();
t_38 = k_std_map_values_8f64977d(t_37);
t_39 = k_std_array_any_44989b9c_u(t_36, t_38);
t_40 = k_strata_kernel_rules_may_attempt_through__d75b4633_u(a0, a1, a2, a3);
t_41 = ((t_39) | (t_40));
t_42 = ((x_10) | (t_41));
return ((t_13) | (t_42));
}

pub fn k_strata_kernel_rules_may_attempt_b0c6b353_u_l_15(mut cp_17: Tstd_Set_a4e5261e, mut cp_22: Tstrata_types_Action, mut cp_25: Tstrata_types_Resource, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut t_16: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_21: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_31: u8 = 0u8;
let mut v_32: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
t_16 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_18 = a0.f_1.clone();
t_19 = k_std_set_has_4580e789_u(t_16, cp_17, t_18);
t_20 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_21 = a0.f_3.clone();
t_23 = k_std_set_has_996aac9e_u(t_20, t_21, cp_22);
t_24 = a0.f_2.clone();
t_26 = k_strata_types_Resource_eq_ea274497_u(t_24, cp_25.clone());
t_27 = a0.f_2.clone();
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_28 = __f0.clone();
r_33 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
{ let __nm_s = cp_25;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_29 = __f0.clone();
r_31 = 1u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_31 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_31 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_31 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_30 = __f0.clone();
r_31 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_33 = r_31;
}
__nm_Tstrata_types_Resource::C2 => {
r_33 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_33 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_32 = __f0.clone();
r_33 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_34 = ((t_26) | (r_33));
t_35 = ((t_23) & (t_34));
return ((t_19) & (t_35));
}

pub fn k_strata_kernel_rules_may_attempt_through__d75b4633_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Action, mut a3: Tstrata_types_Resource) -> u8 {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_35: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut t_39: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut t_40: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut v_43: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_44: u8 = 0u8;
let mut r_45: u8 = 0u8;
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_45 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_45 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0.clone();
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_1 = __f0.clone();
t_2 = a0.f_5.clone();
t_35 = { let __c0 = a2; let __c1 = a0.f_5.clone(); let __c2 = v_1.clone(); let __c3 = t_2.f_6.clone(); (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_39 = { let __c0 = v_1; (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_36(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_40 = a0.f_5.clone();
t_41 = k_strata_kernel_scoped_of_8d431571_u(t_40, v_0);
t_42 = k_std_array_filter_718768e5_u(t_39, t_41);
r_44 = k_std_array_any_e06f10a6_u(t_35, t_42);
}
__nm_Tstrata_types_Resource::C1 => {
r_44 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_44 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_44 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_43 = __f0.clone();
r_44 = 0u8;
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
return r_45;
}

pub fn k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_14(mut cp_16: Tstrata_types_RoleId, mut cp_20: Tstrata_types_Action, mut cp_26: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut t_15: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_19: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_23: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_27: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
t_15 = a0.f_1.clone();
t_17 = k_strata_types_RoleId_eq_72a603d0_u(t_15, cp_16);
t_18 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_19 = a0.f_3.clone();
t_21 = k_std_set_has_996aac9e_u(t_18, t_19, cp_20);
t_22 = a0.f_2.clone();
t_23 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C1) };
t_24 = k_strata_types_Resource_eq_ea274497_u(t_22, t_23);
t_25 = a0.f_2.clone();
t_27 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(cp_26)) };
t_28 = k_strata_types_Resource_eq_ea274497_u(t_25, t_27);
t_29 = ((t_24) | (t_28));
t_30 = ((t_21) & (t_29));
return ((t_17) & (t_30));
}

pub fn k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_3(mut cp_4: Tstrata_types_Action, mut cp_8: Tstrata_types_TenantSchema, mut cp_11: Tstrata_types_ObjectTypeId, mut cp_32: Tstd_Map_c09b7cca, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_5: Tstd_Option_bdfa7315 = Tstd_Option_bdfa7315::__nm_zero();
let mut v_6: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_10: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_12: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut r_13: u8 = 0u8;
let mut t_31: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8> = (Arc::new(|_p0: Tstrata_types_PolicyDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>);
let mut t_33: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_34: u8 = 0u8;
t_5 = k_strata_kernel_schema_ObjectAction_of_55de556e(cp_4.clone());
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_bdfa7315::C0 => {
r_13 = 0u8;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_9 = a0.f_1.clone();
t_10 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(cp_8, t_9);
t_12 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(cp_11.clone(), v_6)) };
r_13 = k_std_set_has_81408bc7_u(t_7, t_10, t_12);
}
_ => {
__nm_trap();
}
}
}
t_31 = { let __c0 = a0.f_1.clone(); let __c1 = cp_4; let __c2 = cp_11; (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_14(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
t_33 = k_std_map_values_8f64977d(cp_32);
t_34 = k_std_array_any_44989b9c_u(t_31, t_33);
return ((r_13) | (t_34));
}

pub fn k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_36(mut cp_38: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
t_37 = a0.f_2.clone();
return k_strata_types_ObjectTypeId_eq_ee014195_u(t_37, cp_38);
}

pub fn k_strata_kernel_rules_resource_covers_f6c63b48_u(mut a0: Tstrata_types_Resource, mut a1: Tstrata_types_Resource) -> u8 {
let mut t_0: u8 = 0u8;
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_4: u8 = 0u8;
let mut v_5: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
t_0 = k_strata_types_Resource_eq_ea274497_u(a0.clone(), a1.clone());
if (t_0) != 0 {
r_7 = 1u8;
} else {
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_1 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_2 = __f0.clone();
r_4 = 1u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_4 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_4 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_4 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_3 = __f0.clone();
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_6 = r_4;
}
__nm_Tstrata_types_Resource::C2 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_5 = __f0.clone();
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_7 = r_6;
}
return r_7;
}

pub fn k_strata_kernel_rules_role_capabilities_72752e36_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_RoleId) -> Tstd_Set_284063f7 {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut r_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(a0, a1);
t_2 = k_std_set_elements_900ebbb8(t_1);
t_3 = Arc::new(Vec::<Arc<str>>::new());
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.rules.role_capabilities");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_Grant::C0(__f0) => {
v_9 = __f0.clone();
r_12 = { let mut __t = t_4; let __v = v_9; __nm_push("strata.kernel.rules.role_capabilities", &mut __t, __v); __t };
}
__nm_Tstrata_types_Grant::C1(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_12 = t_4;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_12;
t_6 = (t_6).wrapping_add(1u64);
}
return k_std_set_of_array_7ceb5b19_u(t_0, t_4);
}

pub fn k_strata_kernel_rules_roles_of_b70b3808_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> Tstd_Set_a4e5261e {
let mut t_0: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_3: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut t_4: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_5: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_6: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_9: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_10: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_11: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_11 = k_std_set_empty_1c7e9b02();
}
__nm_Tstrata_types_Principal::C1 => {
t_0 = k_strata_kernel_types_public_role_c2db6245(0u8);
r_11 = k_std_set_singleton_da42c43d(t_0);
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_1 = __f0.clone();
t_2 = a0.f_5.clone();
x_3 = k_strata_kernel_automation_automation_role_d889f745_u(t_2, v_1.clone());
{ let __nm_s = x_3;
match &*__nm_s.v {
__nm_Tstd_Option_c3522f9c::C0 => {
t_4 = a0.f_6.clone();
t_5 = a0.f_5.clone();
x_6 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(t_4, t_5, v_1);
t_7 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_types_public_role_c2db6245(0u8);
r_10 = k_std_set_insert_d807bca6_u(t_7, x_6, t_8);
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_9 = __f0.clone();
r_10 = v_9;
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
return r_11;
}

