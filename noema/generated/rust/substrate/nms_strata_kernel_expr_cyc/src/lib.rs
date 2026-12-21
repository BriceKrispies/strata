#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_array::*;
use nms_std_char_cyc_1::*;
use nms_std_char_cyc_2::*;
use nms_std_char_cyc_3::*;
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
pub fn __nm_zero() -> Self { __nm_c748d5846b8237367() }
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
pub fn __nm_zero() -> Self { __nm_c47e228dc861c67ea() }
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
pub fn __nm_zero() -> Self { Tstrata_kernel_expr_Row { f_0: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } } } }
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
pub fn __nm_zero() -> Self { Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } } }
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
let mut t_0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Value>;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fb6d630f>;
t_0 = k_strata_kernel_expr_Row_system_attribute_fa5c2375(a0.clone());
t_1 = k_strata_kernel_expr_Row_field_0a6d7961(a0);
return Tstrata_kernel_model_core_tenant_rule_language_Record { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_expr_Row_field_0a6d7961(mut a0: Tstrata_kernel_expr_Row) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fb6d630f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_fb6d630f { k_strata_kernel_expr_Row_field_0a6d7961_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fb6d630f>) };
}

pub fn k_strata_kernel_expr_Row_field_0a6d7961_l_0(mut cp_1: Tstrata_kernel_expr_Row, mut a0: Arc<String>) -> Tstrata_types_Result_fb6d630f {
return k_strata_kernel_expr_Row_field_0a6d7961_u(cp_1, a0);
}

pub fn k_strata_kernel_expr_Row_field_0a6d7961_u(mut a0: Tstrata_kernel_expr_Row, mut a1: Arc<String>) -> Tstrata_types_Result_fb6d630f {
let mut t_0: Tstrata_types_Result_b389dc1d;
let mut r_5: Tstrata_types_Result_fb6d630f;
t_0 = k_strata_kernel_model_FieldId_new_e8fb91f0(a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_1: Tstrata_types_FieldId;
let mut t_2: Tstrata_types_Value;
v_1 = __f0;
t_2 = k_strata_kernel_state_Record_get_4ef205d7_u(a0.f_0, v_1);
r_5 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_2)) };
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut v_3: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_4: Arc<String>;
v_3 = __f0;
t_4 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_3);
r_5 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_expr_Row_system_attribute_fa5c2375(mut a0: Tstrata_kernel_expr_Row) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Value> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Value { k_strata_kernel_expr_Row_system_attribute_fa5c2375_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Value>) };
}

pub fn k_strata_kernel_expr_Row_system_attribute_fa5c2375_l_0(mut cp_1: Tstrata_kernel_expr_Row, mut a0: Arc<String>) -> Tstrata_types_Value {
return k_strata_kernel_expr_Row_system_attribute_fa5c2375_u(cp_1, a0);
}

pub fn k_strata_kernel_expr_Row_system_attribute_fa5c2375_u(mut a0: Tstrata_kernel_expr_Row, mut a1: Arc<String>) -> Tstrata_types_Value {
let mut t_0: Tstd_Option_c822ccc5;
let mut r_2: Tstrata_types_Value;
t_0 = k_strata_kernel_expr_system_attribute_0b598687_u(a0.f_0, a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_2 = __nm_c053eefea213274eb();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_1: Tstrata_types_Value;
v_1 = __f0;
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_0(mut cp_13: Tstrata_kernel_expr_Scopes, mut a0: Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>> { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_1(mut cp_11: Tstrata_kernel_expr_Scopes, mut cp_12: Arc<String>, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d> { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_2(mut cp_8: Tstrata_kernel_expr_Scopes, mut cp_9: Arc<String>, mut cp_10: Arc<String>, mut a0: Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d> {
return { let __c0 = cp_8; let __c1 = cp_9; let __c2 = cp_10; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Tstrata_types_Result_f9bc265d { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_3(mut cp_4: Tstrata_kernel_expr_Scopes, mut cp_5: Arc<String>, mut cp_6: Arc<String>, mut cp_7: Tstrata_types_RecordId, mut a0: Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d {
return k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_u(cp_4, cp_5, cp_6, cp_7, a0);
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_u(mut a0: Tstrata_kernel_expr_Scopes, mut a1: Arc<String>, mut a2: Arc<String>, mut a3: Tstrata_types_RecordId, mut a4: Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d {
let mut t_0: Tstd_Option_af2ab5ca;
let mut r_9: Tstrata_types_Result_f9bc265d;
t_0 = a0.f_0.f_7;
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_af2ab5ca::C0 => {
let mut t_1: Arc<String>;
let mut t_2: Tstrata_types_EvalError;
t_1 = __nm_cat(a2, &*{" cannot be walked here"});
t_2 = Tstrata_types_EvalError { f_0: t_1 };
r_9 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(t_2)) };
}
__nm_Tstd_Option_af2ab5ca::C1(__f0) => {
let mut v_3: Tstrata_kernel_rules_Lookup;
let mut t_4: Tstrata_types_Result_c4a3b3f7;
let mut r_8: Tstrata_types_Result_f9bc265d;
v_3 = __f0;
t_4 = k_strata_kernel_expr_ancestor_walk_40ecc9ea_u(v_3, a1, a2, a3, a4);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_5: u8;
v_5 = __f0;
r_8 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(v_5)) };
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_6: Tstrata_types_DomainError;
let mut t_7: Tstrata_types_EvalError;
v_6 = __f0;
t_7 = Tstrata_types_EvalError { f_0: v_6.f_1 };
r_8 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(t_7)) };
}
_ => {
__nm_trap();
}
}
}
r_9 = r_8;
}
_ => {
__nm_trap();
}
}
}
return r_9;
}

pub fn k_strata_kernel_expr_Scopes_as_env_0b7f4305(mut a0: Tstrata_kernel_expr_Scopes) -> Tstrata_kernel_model_core_tenant_rule_language_Env {
let mut t_0: Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>;
let mut t_1: Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>>;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>>;
let mut t_3: Arc<dyn Fn(Arc<String>) -> Tstd_Option_c822ccc5>;
let mut t_6: Arc<dyn Fn(u8) -> i64>;
let mut t_9: Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a>;
let mut t_10: Arc<dyn Fn(Arc<String>) -> u8>;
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

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Scope| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> { k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>>) };
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_0(mut cp_8: Tstrata_kernel_expr_Scopes, mut a0: Tstrata_types_Scope) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5> { k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>) };
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_1(mut cp_6: Tstrata_kernel_expr_Scopes, mut cp_7: Tstrata_types_Scope, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Tstrata_types_Result_7ece02a5 { k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>) };
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_2(mut cp_3: Tstrata_kernel_expr_Scopes, mut cp_4: Tstrata_types_Scope, mut cp_5: Arc<String>, mut a0: Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5 {
return k_strata_kernel_expr_Scopes_follow_1bc7a87a_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_u(mut a0: Tstrata_kernel_expr_Scopes, mut a1: Tstrata_types_Scope, mut a2: Arc<String>, mut a3: Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5 {
let mut t_0: Tstd_Option_af2ab5ca;
let mut r_45: Tstrata_types_Result_7ece02a5;
t_0 = a0.f_0.f_7.clone();
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_af2ab5ca::C0 => {
let mut t_1: Arc<String>;
let mut t_2: Tstrata_types_EvalError;
t_1 = __nm_cat(a2, &*{" cannot be followed here"});
t_2 = Tstrata_types_EvalError { f_0: t_1 };
r_45 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_2)) };
}
__nm_Tstd_Option_af2ab5ca::C1(__f0) => {
let mut v_3: Tstrata_kernel_rules_Lookup;
let mut t_4: Tstd_Option_be7687be;
let mut r_44: Tstrata_types_Result_7ece02a5;
v_3 = __f0;
t_4 = k_strata_kernel_expr_Scopes_row_7bb2817f_u(a0, a1);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_be7687be::C0 => {
r_44 = k_strata_kernel_expr_Scopes_follow_1bc7a87a_u_ked413161();
}
__nm_Tstd_Option_be7687be::C1(__f0) => {
let mut v_5: Tstrata_kernel_expr_Row;
let mut t_6: Tstrata_types_Result_b389dc1d;
let mut r_43: Tstrata_types_Result_7ece02a5;
v_5 = __f0;
t_6 = k_strata_kernel_model_FieldId_new_e8fb91f0(a2.clone());
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_7: Tstrata_types_FieldId;
let mut t_8: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_9: Tstrata_types_TenantSchema;
let mut t_10: Tstrata_types_ObjectTypeId;
let mut t_11: Tstd_Option_c840c1c2;
let mut r_39: Tstrata_types_Result_7ece02a5;
v_7 = __f0;
t_8 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_9 = v_3.f_0.f_5.clone();
t_10 = v_5.f_0.f_1;
t_11 = k_std_map_get_72d7be2b_u(t_8, t_9.f_1, t_10);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_12: Arc<String>;
let mut t_13: Tstrata_types_EvalError;
t_12 = __nm_cat(a2, &*{" is not a reference"});
t_13 = Tstrata_types_EvalError { f_0: t_12 };
r_39 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_13)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_14: Tstrata_types_ObjectTypeDef;
let mut t_15: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_16: Tstd_Option_0e9265c3;
let mut r_38: Tstrata_types_Result_7ece02a5;
v_14 = __f0;
t_15 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_16 = k_std_map_get_57f6cd71_u(t_15, v_14.f_2, v_7);
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_17: Arc<String>;
let mut t_18: Tstrata_types_EvalError;
t_17 = __nm_cat(a2, &*{" is not a reference"});
t_18 = Tstrata_types_EvalError { f_0: t_17 };
r_38 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_18)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_19: Tstrata_types_FieldDef;
let mut t_20: Tstd_Option_7c596d00;
let mut r_37: Tstrata_types_Result_7ece02a5;
v_19 = __f0;
t_20 = k_strata_kernel_types_FieldType_ref_target_01044950(v_19.f_2);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
let mut t_21: Arc<String>;
let mut t_22: Tstrata_types_EvalError;
t_21 = __nm_cat(a2, &*{" is not a reference"});
t_22 = Tstrata_types_EvalError { f_0: t_21 };
r_37 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_22)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_23: Tstd_Tuple3_80823475;
let mut r_36: Tstrata_types_Result_7ece02a5;
v_23 = __f0;
if (v_23.f_2) != 0 {
let mut t_24: Arc<String>;
let mut t_25: Tstrata_types_EvalError;
t_24 = __nm_cat(a2, &*{" is not a reference"});
t_25 = Tstrata_types_EvalError { f_0: t_24 };
r_36 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_25)) };
} else {
let mut t_26: Tstrata_types_Result_0fb4ac60;
let mut r_35: Tstrata_types_Result_7ece02a5;
t_26 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(v_3, v_23.f_0, a3);
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_27: Tstd_Option_f8e46209;
let mut r_32: Tstrata_types_Result_7ece02a5;
v_27 = __f0;
{ let __nm_s = v_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_32 = k_strata_kernel_expr_Scopes_follow_1bc7a87a_u_ked413161();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_28: Tstrata_types_Record;
let mut t_29: Tstrata_kernel_expr_Row;
let mut t_30: Tstrata_kernel_model_core_tenant_rule_language_Record;
let mut t_31: Tstd_Option_59b01493;
v_28 = __f0;
t_29 = Tstrata_kernel_expr_Row { f_0: v_28 };
t_30 = k_strata_kernel_expr_Row_as_record_9b9f3838(t_29);
t_31 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C1(t_30)) };
r_32 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C0(t_31)) };
}
_ => {
__nm_trap();
}
}
}
r_35 = r_32;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_33: Tstrata_types_DomainError;
let mut t_34: Tstrata_types_EvalError;
v_33 = __f0;
t_34 = Tstrata_types_EvalError { f_0: v_33.f_1 };
r_35 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_34)) };
}
_ => {
__nm_trap();
}
}
}
r_36 = r_35;
}
r_37 = r_36;
}
_ => {
__nm_trap();
}
}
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
r_43 = r_39;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut v_40: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_41: Arc<String>;
let mut t_42: Tstrata_types_EvalError;
v_40 = __f0;
t_41 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_40);
t_42 = Tstrata_types_EvalError { f_0: t_41 };
r_43 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_42)) };
}
_ => {
__nm_trap();
}
}
}
r_44 = r_43;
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

fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_u_ked413161__nm_init() -> Tstrata_types_Result_7ece02a5 {
let mut t_0: Tstd_Option_59b01493;
t_0 = __nm_cbb0a8aa7379e001d();
return Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C0(t_0)) };
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_u_ked413161() -> Tstrata_types_Result_7ece02a5 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_expr_Scopes_follow_1bc7a87a_u_ked413161, k_strata_kernel_expr_Scopes_follow_1bc7a87a_u_ked413161__nm_init)) }

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Arc<String>) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_expr_Scopes_has_role_138fd85a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
}

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a_l_0(mut cp_1: Tstrata_kernel_expr_Scopes, mut a0: Arc<String>) -> u8 {
return k_strata_kernel_expr_Scopes_has_role_138fd85a_u(cp_1, a0);
}

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a_u(mut a0: Tstrata_kernel_expr_Scopes, mut a1: Arc<String>) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> u8>;
let mut t_3: Tstd_Set_a4e5261e;
let mut t_4: Arc<Vec<Tstrata_types_RoleId>>;
t_2 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_expr_Scopes_has_role_138fd85a_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_3 = a0.f_0.f_6;
t_4 = k_std_set_elements_7ed4fff1(t_3);
return k_std_array_any_223d1bcd_u(t_2, t_4);
}

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a_u_l_0(mut cp_1: Arc<String>, mut a0: Tstrata_types_RoleId) -> u8 {
return __nm_seq(&*{a0.f_0}, &*{cp_1});
}

pub fn k_strata_kernel_expr_Scopes_new_c5fc776a(mut a0: Tstrata_kernel_expr_Env) -> Tstrata_kernel_expr_Scopes {
let mut r_2: Tstd_Option_be7687be;
let mut r_5: Tstd_Option_be7687be;
let mut r_8: Tstd_Option_be7687be;
{ let __nm_s = a0.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_2 = __nm_c47e228dc861c67ea();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_0: Tstrata_types_Record;
let mut t_1: Tstrata_kernel_expr_Row;
v_0 = __f0.clone();
t_1 = Tstrata_kernel_expr_Row { f_0: v_0 };
r_2 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C1(t_1)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_5 = __nm_c47e228dc861c67ea();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_3: Tstrata_types_Record;
let mut t_4: Tstrata_kernel_expr_Row;
v_3 = __f0.clone();
t_4 = Tstrata_kernel_expr_Row { f_0: v_3 };
r_5 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C1(t_4)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_8 = __nm_c47e228dc861c67ea();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_6: Tstrata_types_Record;
let mut t_7: Tstrata_kernel_expr_Row;
v_6 = __f0.clone();
t_7 = Tstrata_kernel_expr_Row { f_0: v_6 };
r_8 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C1(t_7)) };
}
_ => {
__nm_trap();
}
}
}
return Tstrata_kernel_expr_Scopes { f_0: a0, f_1: r_2, f_2: r_5, f_3: r_8 };
}

pub fn k_strata_kernel_expr_Scopes_now_642f2c56(mut a0: Tstrata_kernel_expr_Scopes) -> i64 {
let mut t_0: Tstrata_types_Timestamp;
t_0 = a0.f_0.f_4;
return t_0.f_0;
}

pub fn k_strata_kernel_expr_Scopes_param_16061c00(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_c822ccc5> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Option_c822ccc5 { k_strata_kernel_expr_Scopes_param_16061c00_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Option_c822ccc5>) };
}

pub fn k_strata_kernel_expr_Scopes_param_16061c00_l_0(mut cp_1: Tstrata_kernel_expr_Scopes, mut a0: Arc<String>) -> Tstd_Option_c822ccc5 {
return k_strata_kernel_expr_Scopes_param_16061c00_u(cp_1, a0);
}

pub fn k_strata_kernel_expr_Scopes_param_16061c00_u(mut a0: Tstrata_kernel_expr_Scopes, mut a1: Arc<String>) -> Tstd_Option_c822ccc5 {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Tstd_Map_7ba94ddd;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = a0.f_0.f_3;
return k_std_map_get_ede6dc89_u(t_0, t_1, a1);
}

pub fn k_strata_kernel_expr_Scopes_principal_cc21cfb7(mut a0: Tstrata_kernel_expr_Scopes) -> Tstd_Option_ac72a09a {
let mut t_0: Tstrata_types_Principal;
let mut r_2: Tstd_Option_ac72a09a;
t_0 = a0.f_0.f_5;
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_1: Tstrata_types_PrincipalId;
v_1 = __f0;
r_2 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_1.f_0)) };
}
_ => {
r_2 = __nm_ce976b50b3a22bcf2();
}
}
}
return r_2;
}

pub fn k_strata_kernel_expr_Scopes_record_df66cd70(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Scope| -> Tstd_Option_59b01493 { k_strata_kernel_expr_Scopes_record_df66cd70_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>) };
}

pub fn k_strata_kernel_expr_Scopes_record_df66cd70_l_0(mut cp_1: Tstrata_kernel_expr_Scopes, mut a0: Tstrata_types_Scope) -> Tstd_Option_59b01493 {
return k_strata_kernel_expr_Scopes_record_df66cd70_u(cp_1, a0);
}

pub fn k_strata_kernel_expr_Scopes_record_df66cd70_u(mut a0: Tstrata_kernel_expr_Scopes, mut a1: Tstrata_types_Scope) -> Tstd_Option_59b01493 {
let mut t_0: Tstd_Option_be7687be;
let mut r_3: Tstd_Option_59b01493;
t_0 = k_strata_kernel_expr_Scopes_row_7bb2817f_u(a0, a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_be7687be::C0 => {
r_3 = __nm_cbb0a8aa7379e001d();
}
__nm_Tstd_Option_be7687be::C1(__f0) => {
let mut v_1: Tstrata_kernel_expr_Row;
let mut t_2: Tstrata_kernel_model_core_tenant_rule_language_Record;
v_1 = __f0;
t_2 = k_strata_kernel_expr_Row_as_record_9b9f3838(v_1);
r_3 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C1(t_2)) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_expr_Scopes_row_7bb2817f_u(mut a0: Tstrata_kernel_expr_Scopes, mut a1: Tstrata_types_Scope) -> Tstd_Option_be7687be {
let mut r_0: Tstd_Option_be7687be;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_0 = a0.f_1;
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = a0.f_2;
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = a0.f_3;
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067> { k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>>) };
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_0(mut cp_4: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_6525f067 { k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>) };
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_1(mut cp_2: Tstrata_kernel_expr_TypeEnv, mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_types_Result_6525f067 {
return k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_u(mut a0: Tstrata_kernel_expr_TypeEnv, mut a1: Arc<String>, mut a2: Arc<String>) -> Tstrata_types_Result_6525f067 {
let mut t_0: Tstrata_types_Result_7a93bc8b;
let mut r_33: Tstrata_types_Result_6525f067;
t_0 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(a1.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
let mut v_1: Tstrata_types_ObjectTypeId;
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_3: Tstd_Option_c840c1c2;
let mut r_30: Tstrata_types_Result_6525f067;
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_72d7be2b_u(t_2, a0.f_3, v_1.clone());
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_4: Arc<String>;
t_4 = __nm_cat(__nm_t28c996166ebda0a9(), &*{a1});
r_30 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_4)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_5: Tstrata_types_ObjectTypeDef;
let mut t_6: Tstrata_types_Result_b389dc1d;
let mut r_29: Tstrata_types_Result_6525f067;
v_5 = __f0;
t_6 = k_strata_kernel_model_FieldId_new_e8fb91f0(a2.clone());
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_7: Tstrata_types_FieldId;
let mut t_8: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_0e9265c3;
let mut r_26: Tstrata_types_Result_6525f067;
v_7 = __f0;
t_8 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_57f6cd71_u(t_8, v_5.f_2, v_7);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
t_10 = __nm_cat(__nm_t65e27d27df0983a1(), &*{a2});
t_11 = __nm_cat(t_10, &*{" of "});
t_12 = __nm_cat(t_11, &*{a1});
r_26 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_12)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_13: Tstrata_types_FieldDef;
let mut t_14: Tstd_Option_7c596d00;
let mut r_25: Tstrata_types_Result_6525f067;
v_13 = __f0;
t_14 = k_strata_kernel_types_FieldType_ref_target_01044950(v_13.f_2);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_15 = __nm_cat(a2, &*{" is not a single reference to "});
t_16 = __nm_cat(t_15, &*{a1});
r_25 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_16)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_17: Tstd_Tuple3_80823475;
let mut r_24: Tstrata_types_Result_6525f067;
v_17 = __f0;
if (v_17.f_2) != 0 {
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
t_18 = __nm_cat(a2, &*{" is not a single reference to "});
t_19 = __nm_cat(t_18, &*{a1});
r_24 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_19)) };
} else {
let mut t_20: u8;
let mut r_23: Tstrata_types_Result_6525f067;
t_20 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_17.f_0, v_1);
if (t_20) != 0 {
r_23 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_u_k2de36b92();
} else {
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
t_21 = __nm_cat(a2, &*{" is not a single reference to "});
t_22 = __nm_cat(t_21, &*{a1});
r_23 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_22)) };
}
r_24 = r_23;
}
r_25 = r_24;
}
_ => {
__nm_trap();
}
}
}
r_26 = r_25;
}
_ => {
__nm_trap();
}
}
}
r_29 = r_26;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut v_27: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_28: Arc<String>;
v_27 = __f0;
t_28 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_27);
r_29 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_28)) };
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
r_33 = r_30;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
let mut v_31: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_32: Arc<String>;
v_31 = __f0;
t_32 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_31);
r_33 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_32)) };
}
_ => {
__nm_trap();
}
}
}
return r_33;
}

fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_u_k2de36b92__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_u_k2de36b92() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_u_k2de36b92, k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_u_k2de36b92__nm_init)) }

pub fn k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(mut a0: Tstrata_kernel_expr_TypeEnv) -> Tstrata_kernel_model_core_tenant_rule_language_TypeEnv {
let mut t_0: Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e>>;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>>;
let mut t_3: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_4: Arc<dyn Fn(Arc<String>) -> u8>;
t_0 = k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207(a0.clone());
t_1 = k_strata_kernel_expr_TypeEnv_follow_98027282(a0.clone());
t_2 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d(a0.clone());
t_3 = k_strata_kernel_expr_TypeEnv_has_param_49feff54(a0.clone());
t_4 = k_strata_kernel_expr_TypeEnv_has_role_2dc6deae(a0);
return Tstrata_kernel_model_core_tenant_rule_language_TypeEnv { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4 };
}

pub fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e> { k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e>>) };
}

pub fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_0(mut cp_4: Tstrata_kernel_expr_TypeEnv, mut a0: Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_5281cd8e { k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e>) };
}

pub fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_1(mut cp_2: Tstrata_kernel_expr_TypeEnv, mut cp_3: Tstd_Option_ac72a09a, mut a0: Arc<String>) -> Tstrata_types_Result_5281cd8e {
return k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_u(mut a0: Tstrata_kernel_expr_TypeEnv, mut a1: Tstd_Option_ac72a09a, mut a2: Arc<String>) -> Tstrata_types_Result_5281cd8e {
let mut r_27: Tstrata_types_Result_5281cd8e;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_0: Tstrata_types_Result_b389dc1d;
let mut r_10: Tstrata_types_Result_5281cd8e;
t_0 = k_strata_kernel_model_FieldId_new_e8fb91f0(a2.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_1: Tstrata_types_FieldId;
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_3: Tstd_Option_0e9265c3;
let mut r_7: Tstrata_types_Result_5281cd8e;
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_57f6cd71_u(t_2, a0.f_0, v_1);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_4: Arc<String>;
t_4 = __nm_cat(__nm_t65e27d27df0983a1(), &*{a2});
r_7 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_4)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_5: Tstrata_types_FieldDef;
let mut t_6: Tstrata_types_Shape;
v_5 = __f0;
t_6 = k_strata_kernel_expr_shape_of_type_4894fda3(v_5.f_2);
r_7 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_6)) };
}
_ => {
__nm_trap();
}
}
}
r_10 = r_7;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut v_8: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_9: Arc<String>;
v_8 = __f0;
t_9 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_8);
r_10 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_9)) };
}
_ => {
__nm_trap();
}
}
}
r_27 = r_10;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_11: Arc<String>;
let mut t_12: Tstrata_types_Result_e536e12a;
let mut r_26: Tstrata_types_Result_5281cd8e;
v_11 = __f0;
t_12 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u(a0, v_11);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
let mut v_13: Tstrata_types_ObjectTypeDef;
let mut t_14: Tstrata_types_Result_b389dc1d;
let mut r_24: Tstrata_types_Result_5281cd8e;
v_13 = __f0;
t_14 = k_strata_kernel_model_FieldId_new_e8fb91f0(a2.clone());
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_15: Tstrata_types_FieldId;
let mut t_16: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_17: Tstd_Option_0e9265c3;
let mut r_21: Tstrata_types_Result_5281cd8e;
v_15 = __f0;
t_16 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_17 = k_std_map_get_57f6cd71_u(t_16, v_13.f_2, v_15);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_18: Arc<String>;
t_18 = __nm_cat(__nm_t65e27d27df0983a1(), &*{a2});
r_21 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_18)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_19: Tstrata_types_FieldDef;
let mut t_20: Tstrata_types_Shape;
v_19 = __f0;
t_20 = k_strata_kernel_expr_shape_of_type_4894fda3(v_19.f_2);
r_21 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_20)) };
}
_ => {
__nm_trap();
}
}
}
r_24 = r_21;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut v_22: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_23: Arc<String>;
v_22 = __f0;
t_23 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_22);
r_24 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_26 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_27 = r_26;
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

pub fn k_strata_kernel_expr_TypeEnv_follow_98027282(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_6525f067 { k_strata_kernel_expr_TypeEnv_follow_98027282_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>) };
}

pub fn k_strata_kernel_expr_TypeEnv_follow_98027282_l_0(mut cp_1: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<String>) -> Tstrata_types_Result_6525f067 {
return k_strata_kernel_expr_TypeEnv_follow_98027282_u(cp_1, a0);
}

pub fn k_strata_kernel_expr_TypeEnv_follow_98027282_u(mut a0: Tstrata_kernel_expr_TypeEnv, mut a1: Arc<String>) -> Tstrata_types_Result_6525f067 {
let mut t_0: Tstrata_types_Result_e536e12a;
let mut r_3: Tstrata_types_Result_6525f067;
t_0 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u(a0, a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
r_3 = k_strata_kernel_expr_TypeEnv_follow_98027282_u_ke7908c74();
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
let mut v_2: Arc<String>;
v_2 = __f0;
r_3 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_2)) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

fn k_strata_kernel_expr_TypeEnv_follow_98027282_u_ke7908c74__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_expr_TypeEnv_follow_98027282_u_ke7908c74() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_expr_TypeEnv_follow_98027282_u_ke7908c74, k_strata_kernel_expr_TypeEnv_follow_98027282_u_ke7908c74__nm_init)) }

pub fn k_strata_kernel_expr_TypeEnv_has_param_49feff54(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<String>) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_expr_TypeEnv_has_param_49feff54_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
}

pub fn k_strata_kernel_expr_TypeEnv_has_param_49feff54_l_0(mut cp_1: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<String>) -> u8 {
return k_strata_kernel_expr_TypeEnv_has_param_49feff54_u(cp_1, a0);
}

pub fn k_strata_kernel_expr_TypeEnv_has_param_49feff54_u(mut a0: Tstrata_kernel_expr_TypeEnv, mut a1: Arc<String>) -> u8 {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
return k_std_set_has_d3ea80de_u(t_0, a0.f_1, a1);
}

pub fn k_strata_kernel_expr_TypeEnv_has_role_2dc6deae(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<String>) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
}

pub fn k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_0(mut cp_1: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<String>) -> u8 {
return k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_u(cp_1, a0);
}

pub fn k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_u(mut a0: Tstrata_kernel_expr_TypeEnv, mut a1: Arc<String>) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> u8>;
let mut t_3: Arc<Vec<Tstrata_types_RoleId>>;
t_2 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_3 = k_std_set_elements_7ed4fff1(a0.f_2);
return k_std_array_any_223d1bcd_u(t_2, t_3);
}

pub fn k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_u_l_0(mut cp_1: Arc<String>, mut a0: Tstrata_types_RoleId) -> u8 {
return __nm_seq(&*{a0.f_0}, &*{cp_1});
}

pub fn k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u(mut a0: Tstrata_kernel_expr_TypeEnv, mut a1: Arc<String>) -> Tstrata_types_Result_e536e12a {
let mut t_0: Tstrata_types_Result_b389dc1d;
let mut r_22: Tstrata_types_Result_e536e12a;
t_0 = k_strata_kernel_model_FieldId_new_e8fb91f0(a1.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_1: Tstrata_types_FieldId;
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_3: Tstd_Option_0e9265c3;
let mut r_19: Tstrata_types_Result_e536e12a;
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_57f6cd71_u(t_2, a0.f_0, v_1);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_4: Arc<String>;
t_4 = __nm_cat(__nm_t65e27d27df0983a1(), &*{a1});
r_19 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_4)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_5: Tstrata_types_FieldDef;
let mut x_6: Tstrata_types_FieldType;
let mut x_7: Tstd_Option_7c596d00;
let mut r_18: Tstrata_types_Result_e536e12a;
v_5 = __f0;
x_6 = v_5.f_2;
x_7 = k_strata_kernel_types_FieldType_ref_target_01044950(x_6);
{ let __nm_s = x_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
let mut t_8: Arc<String>;
t_8 = __nm_cat(a1, &*{" is not a single reference"});
r_18 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_8)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_9: Tstd_Tuple3_80823475;
let mut r_17: Tstrata_types_Result_e536e12a;
v_9 = __f0;
if (v_9.f_2) != 0 {
let mut t_10: Arc<String>;
t_10 = __nm_cat(a1, &*{" is not a single reference"});
r_17 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_10)) };
} else {
let mut t_11: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_12: Tstd_Option_c840c1c2;
let mut r_16: Tstrata_types_Result_e536e12a;
t_11 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_12 = k_std_map_get_72d7be2b_u(t_11, a0.f_3, v_9.f_0.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_13 = v_9.f_0.f_0;
t_14 = __nm_cat(__nm_t28c996166ebda0a9(), &*{t_13});
r_16 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_14)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_15: Tstrata_types_ObjectTypeDef;
v_15 = __f0;
r_16 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C0(v_15)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_16;
}
r_18 = r_17;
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
r_22 = r_19;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut v_20: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_21: Arc<String>;
v_20 = __f0;
t_21 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_20);
r_22 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_21)) };
}
_ => {
__nm_trap();
}
}
}
return r_22;
}

pub fn k_strata_kernel_expr_ancestor_missing_da576869_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_Expr, mut a2: Tstrata_types_Expr, mut a3: Tstrata_types_Expr, mut a4: Tstrata_kernel_expr_Env, mut a5: Tstrata_kernel_rules_Lookup) -> Tstd_Option_d7d56b19 {
let mut t_0: Tstrata_types_Result_862bda5f;
let mut r_49: Tstd_Option_d7d56b19;
t_0 = k_strata_kernel_expr_eval_1a19cd7b_u(a0, a4.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_1: Tstrata_types_Value;
let mut r_47: Tstd_Option_d7d56b19;
v_1 = __f0;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_6: Tstrata_types_RecordId;
let mut x_7: Tstrata_types_RecordId;
let mut t_8: Tstrata_types_Result_862bda5f;
let mut r_45: Tstd_Option_d7d56b19;
v_6 = __f0;
x_7 = v_6;
t_8 = k_strata_kernel_expr_eval_1a19cd7b_u(a1, a4.clone());
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_9: Tstrata_types_Value;
let mut r_43: Tstd_Option_d7d56b19;
v_9 = __f0;
{ let __nm_s = v_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_14: Tstrata_types_RecordId;
let mut x_15: Tstrata_types_RecordId;
let mut t_16: Tstrata_types_Result_862bda5f;
let mut r_41: Tstd_Option_d7d56b19;
v_14 = __f0;
x_15 = v_14;
t_16 = k_strata_kernel_expr_eval_1a19cd7b_u(a2, a4.clone());
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_17: Tstrata_types_Value;
let mut r_39: Tstd_Option_d7d56b19;
v_17 = __f0;
{ let __nm_s = v_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_20: Arc<String>;
let mut t_21: Tstrata_types_Result_862bda5f;
let mut r_35: Tstd_Option_d7d56b19;
v_20 = __f0;
t_21 = k_strata_kernel_expr_eval_1a19cd7b_u(a3, a4);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_22: Tstrata_types_Value;
let mut r_33: Tstd_Option_d7d56b19;
v_22 = __f0;
{ let __nm_s = v_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_25: Arc<String>;
let mut t_26: Tstrata_types_Result_c4a3b3f7;
let mut r_29: Tstd_Option_d7d56b19;
v_25 = __f0;
t_26 = k_strata_kernel_expr_ancestor_walk_40ecc9ea_u(a5, v_20, v_25, x_7, x_15);
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
r_29 = __nm_c7541c5d03b436176();
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_28: Tstrata_types_DomainError;
v_28 = __f0;
r_29 = v_28.f_3;
}
_ => {
__nm_trap();
}
}
}
r_33 = r_29;
}
_ => {
r_33 = __nm_c7541c5d03b436176();
}
}
}
r_35 = r_33;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
r_35 = __nm_c7541c5d03b436176();
}
_ => {
__nm_trap();
}
}
}
r_39 = r_35;
}
_ => {
r_39 = __nm_c7541c5d03b436176();
}
}
}
r_41 = r_39;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
r_41 = __nm_c7541c5d03b436176();
}
_ => {
__nm_trap();
}
}
}
r_43 = r_41;
}
_ => {
r_43 = __nm_c7541c5d03b436176();
}
}
}
r_45 = r_43;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
r_45 = __nm_c7541c5d03b436176();
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
_ => {
r_47 = __nm_c7541c5d03b436176();
}
}
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
r_49 = __nm_c7541c5d03b436176();
}
_ => {
__nm_trap();
}
}
}
return r_49;
}

pub fn k_strata_kernel_expr_ancestor_walk_40ecc9ea_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Arc<String>, mut a2: Arc<String>, mut a3: Tstrata_types_RecordId, mut a4: Tstrata_types_RecordId) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: Tstrata_types_Result_7a93bc8b;
let mut r_14: Tstrata_types_Result_c4a3b3f7;
t_0 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
let mut v_1: Tstrata_types_ObjectTypeId;
let mut t_2: Tstrata_types_Result_b389dc1d;
let mut r_9: Tstrata_types_Result_c4a3b3f7;
v_1 = __f0;
t_2 = k_strata_kernel_model_FieldId_new_e8fb91f0(a2);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_3: Tstrata_types_FieldId;
let mut t_4: Tstd_Set_bfa29576;
v_3 = __f0;
t_4 = k_std_set_empty_dda9c184();
r_9 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u(v_3, v_1, a3, a0, t_4, a4, 0u32);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut v_5: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_6: Tstrata_types_ErrorKind;
let mut t_7: Arc<String>;
let mut t_8: Tstrata_types_DomainError;
v_5 = __f0;
t_6 = __nm_cbc40585e8246c5b5();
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
let mut v_10: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_11: Tstrata_types_ErrorKind;
let mut t_12: Arc<String>;
let mut t_13: Tstrata_types_DomainError;
v_10 = __f0;
t_11 = __nm_cbc40585e8246c5b5();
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
'l_tail: loop {
__nm_tick("strata.kernel.expr.ancestor_walk/loop0");
let mut t_0: u8;
let mut r_70: Tstrata_types_Result_c4a3b3f7;
t_0 = k_strata_types_RecordId_eq_5262f089_u(a5.clone(), a2.clone());
if (t_0) != 0 {
r_70 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k1a7cee56();
} else {
let mut t_1: u32;
let mut t_2: u8;
let mut r_69: Tstrata_types_Result_c4a3b3f7;
t_1 = k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(0u8);
t_2 = (((a6) == (t_1)) as u8);
if (t_2) != 0 {
let mut t_3: Tstrata_types_ErrorKind;
let mut t_4: u32;
let mut t_5: Big;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Tstrata_types_DomainError;
t_3 = __nm_cbc40585e8246c5b5();
t_4 = k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(0u8);
t_5 = __nm_bofu(((t_4) as u128));
t_6 = __nm_bdec(t_5);
t_7 = __nm_cat(__nm_ta275af5eea1b9e1e(), &*{t_6});
t_8 = __nm_cat(t_7, &*{" hops"});
t_9 = k_strata_kernel_intent_DomainError_new_996df661_u(t_3, t_8);
r_69 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_9)) };
} else {
let mut t_10: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_11: u8;
let mut r_68: Tstrata_types_Result_c4a3b3f7;
t_10 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_11 = k_std_set_has_4921f2be_u(t_10, a4.clone(), a5.clone());
if (t_11) != 0 {
let mut t_12: Tstrata_types_ErrorKind;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Tstrata_types_DomainError;
t_12 = __nm_cbc40585e8246c5b5();
t_13 = __nm_cat(__nm_t96edf8b66b5ed670(), &*{a0.f_0});
t_14 = __nm_cat(t_13, &*{" form a cycle"});
t_15 = k_strata_kernel_intent_DomainError_new_996df661_u(t_12, t_14);
r_68 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_15)) };
} else {
let mut t_16: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut x_17: Tstd_Set_bfa29576;
let mut t_18: Tstrata_types_Result_0fb4ac60;
let mut r_67: Tstrata_types_Result_c4a3b3f7;
t_16 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
x_17 = k_std_set_insert_52a42234_u(t_16, a4, a5.clone());
t_18 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a3.clone(), a1.clone(), a5);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_19: Tstd_Option_f8e46209;
let mut r_65: Tstrata_types_Result_c4a3b3f7;
v_19 = __f0;
{ let __nm_s = v_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_65 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_20: Tstrata_types_Record;
let mut x_21: Tstrata_types_Value;
let mut r_64: Tstrata_types_Result_c4a3b3f7;
v_20 = __f0;
x_21 = k_strata_kernel_state_Record_get_4ef205d7_u(v_20, a0.clone());
{ let __nm_s = x_21.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_64 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab();
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_54: Tstrata_types_RecordId;
let mut t_55: u32;
let mut tcp_a0: Tstrata_types_FieldId;
let mut tcp_a1: Tstrata_types_ObjectTypeId;
let mut tcp_a2: Tstrata_types_RecordId;
let mut tcp_a3: Tstrata_kernel_rules_Lookup;
let mut tcp_a4: Tstd_Set_bfa29576;
let mut tcp_a5: Tstrata_types_RecordId;
let mut tcp_a6: u32;
v_54 = __f0.clone();
t_55 = (a6).wrapping_add(1u32);
if ((((t_55) < (a6)) as u8)) != 0 {
__nm_fail("strata.kernel.expr.ancestor_walk/loop0", &*{"u32 overflow"});
} else {
}
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = x_17;
tcp_a5 = v_54;
tcp_a6 = t_55;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
continue 'l_tail;
}
_ => {
let mut t_23: Tstrata_types_ErrorKind;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Tstrata_types_DomainError;
t_23 = __nm_cbc40585e8246c5b5();
t_24 = __nm_cat(__nm_te95850d222b07583(), &*{a0.f_0});
t_25 = __nm_cat(t_24, &*{" holds "});
t_26 = k_strata_kernel_debug_types_Value_e585e563(x_21);
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = __nm_cat(t_27, &*{", not a reference"});
t_29 = k_strata_kernel_intent_DomainError_new_996df661_u(t_23, t_28);
r_64 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_29)) };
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
r_67 = r_65;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_66: Tstrata_types_DomainError;
v_66 = __f0;
r_67 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_66)) };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_67;
}
r_69 = r_68;
}
r_70 = r_69;
}
return r_70;
}
}

fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k1a7cee56__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
}

pub fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k1a7cee56() -> Tstrata_types_Result_c4a3b3f7 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k1a7cee56, k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k1a7cee56__nm_init)) }

fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}

pub fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab() -> Tstrata_types_Result_c4a3b3f7 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab, k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab__nm_init)) }

pub fn k_strata_kernel_expr_attribute_c35d369f_u(mut a0: Tstd_Option_f8e46209, mut a1: Arc<String>) -> Tstrata_types_Result_862bda5f {
let mut r_29: Tstrata_types_Result_862bda5f;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_29 = k_strata_kernel_expr_attribute_c35d369f_u_k6dcdca7a();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_0: Tstrata_types_Record;
let mut t_1: Tstd_Option_c822ccc5;
let mut r_28: Tstrata_types_Result_862bda5f;
v_0 = __f0;
t_1 = k_strata_kernel_expr_system_attribute_0b598687_u(v_0.clone(), a1.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: u8;
let mut r_21: u8;
let mut r_26: Tstrata_types_Result_862bda5f;
t_2 = k_std_str_char_len_96e96389(a1.clone());
t_3 = Big::S(1i64);
t_4 = __nm_blt(t_2, t_3);
if (t_4) != 0 {
r_21 = 0u8;
} else {
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: u8;
let mut r_20: u8;
t_5 = Big::S(64i64);
t_6 = k_std_str_char_len_96e96389(a1.clone());
t_7 = __nm_blt(t_5, t_6);
if (t_7) != 0 {
r_20 = 0u8;
} else {
let mut t_8: Big;
let mut t_9: u32;
let mut t_10: u8;
let mut r_19: u8;
t_8 = Big::S(0i64);
t_9 = k_std_str_char_at_1cb2f1fd_u(a1.clone(), t_8);
t_10 = k_std_char_is_ascii_lower_bf9a6c9e(t_9);
if (t_10) != 0 {
let mut t_18: Arc<dyn Fn(u32) -> u8>;
t_18 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_expr_attribute_c35d369f_u_l_11(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_19 = k_std_str_all_chars_2cab6ee1_u(a1.clone(), t_18);
} else {
r_19 = 0u8;
}
r_20 = r_19;
}
r_21 = r_20;
}
if (r_21) != 0 {
let mut x_22: Tstrata_types_FieldId;
let mut t_23: Tstrata_types_Value;
x_22 = Tstrata_types_FieldId { f_0: a1 };
t_23 = k_strata_kernel_state_Record_get_4ef205d7_u(v_0, x_22);
r_26 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_23)) };
} else {
let mut t_24: Arc<String>;
let mut t_25: Tstrata_types_EvalError;
t_24 = __nm_cat(__nm_t0ab7e99f85fffc71(), &*{a1});
t_25 = Tstrata_types_EvalError { f_0: t_24 };
r_26 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_25)) };
}
r_28 = r_26;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_27: Tstrata_types_Value;
v_27 = __f0;
r_28 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(v_27)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_28;
}
_ => {
__nm_trap();
}
}
}
return r_29;
}

fn k_strata_kernel_expr_attribute_c35d369f_u_k6dcdca7a__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Value;
t_0 = __nm_c053eefea213274eb();
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_expr_attribute_c35d369f_u_k6dcdca7a() -> Tstrata_types_Result_862bda5f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_expr_attribute_c35d369f_u_k6dcdca7a, k_strata_kernel_expr_attribute_c35d369f_u_k6dcdca7a__nm_init)) }

pub fn k_strata_kernel_expr_attribute_c35d369f_u_l_11(mut a0: u32) -> u8 {
let mut t_12: u8;
let mut r_17: u8;
t_12 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_12) != 0 {
r_17 = 1u8;
} else {
let mut t_13: u8;
let mut r_16: u8;
t_13 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_13) != 0 {
r_16 = 1u8;
} else {
let mut t_14: Big;
let mut t_15: Big;
t_14 = k_std_char_code_b1b749bb(a0);
t_15 = Big::S(95i64);
r_16 = __nm_beq(t_14, t_15);
}
r_17 = r_16;
}
return r_17;
}

pub fn k_strata_kernel_expr_eval_1a19cd7b_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_kernel_expr_Scopes;
let mut t_1: Tstrata_kernel_model_core_tenant_rule_language_Env;
t_0 = k_strata_kernel_expr_Scopes_new_c5fc776a(a1);
t_1 = k_strata_kernel_expr_Scopes_as_env_0b7f4305(t_0);
return k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(a0, t_1);
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env, mut a2: Tstrata_kernel_rules_Lookup) -> Tstd_Option_d7d56b19 {
'l_tail: loop {
__nm_tick("strata.kernel.expr.first_missing");
let mut r_142: Tstd_Option_d7d56b19;
let mut tcp_a0: Tstrata_types_Expr;
let mut tcp_a1: Tstrata_kernel_expr_Env;
let mut tcp_a2: Tstrata_kernel_rules_Lookup;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_3: Tstrata_types_Scope;
let mut v_4: Arc<String>;
v_3 = __f0;
v_4 = __f1;
r_142 = k_strata_kernel_expr_first_missing_b7eaeee1_u_o0(v_3, a1, v_4, a2);
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_58: Tstrata_types_Expr;
v_58 = __f0;
tcp_a0 = v_58;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_59: Arc<Vec<Tstrata_types_Expr>>;
v_59 = __f0;
r_142 = k_strata_kernel_expr_first_missing_b7eaeee1_u_o1(v_59, a1, a2);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_68: Arc<Vec<Tstrata_types_Expr>>;
v_68 = __f0;
r_142 = k_strata_kernel_expr_first_missing_b7eaeee1_u_o2(v_68, a1, a2);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_78: Tstrata_types_Expr;
let mut v_79: Tstrata_types_Expr;
let mut t_80: Tstd_Option_d7d56b19;
let mut r_82: Tstd_Option_d7d56b19;
v_78 = __f1;
v_79 = __f2;
t_80 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_78, a1.clone(), a2.clone());
{ let __nm_s = t_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_79;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_81: Tstrata_types_StateNeed;
v_81 = __f0;
r_82 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_81)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_82;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_83: Tstrata_types_Expr;
let mut v_84: Tstrata_types_Expr;
let mut t_85: Tstd_Option_d7d56b19;
let mut r_87: Tstd_Option_d7d56b19;
v_83 = __f0;
v_84 = __f1;
t_85 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_83, a1.clone(), a2.clone());
{ let __nm_s = t_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_84;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_86: Tstrata_types_StateNeed;
v_86 = __f0;
r_87 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_86)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_87;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_88: Tstrata_types_Expr;
v_88 = __f0;
tcp_a0 = v_88;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_89: Tstrata_types_Expr;
v_89 = __f0;
tcp_a0 = v_89;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_90: Tstrata_types_Expr;
v_90 = __f0;
tcp_a0 = v_90;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_91: Tstrata_types_Expr;
let mut v_92: Tstrata_types_Expr;
let mut t_93: Tstd_Option_d7d56b19;
let mut r_95: Tstd_Option_d7d56b19;
v_91 = __f0;
v_92 = __f1;
t_93 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_91, a1.clone(), a2.clone());
{ let __nm_s = t_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_92;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_94: Tstrata_types_StateNeed;
v_94 = __f0;
r_95 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_94)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_95;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_96: Tstrata_types_Expr;
let mut v_97: Tstrata_types_Expr;
let mut t_98: Tstd_Option_d7d56b19;
let mut r_100: Tstd_Option_d7d56b19;
v_96 = __f0;
v_97 = __f1;
t_98 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_96, a1.clone(), a2.clone());
{ let __nm_s = t_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_97;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_99: Tstrata_types_StateNeed;
v_99 = __f0;
r_100 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_99)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_100;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_101: Tstrata_types_Expr;
v_101 = __f0;
tcp_a0 = v_101;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_102: Tstrata_types_Expr;
v_102 = __f0;
tcp_a0 = v_102;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_103: Tstrata_types_Expr;
v_103 = __f0;
tcp_a0 = v_103;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_104: Tstrata_types_Expr;
let mut v_105: Tstrata_types_Expr;
let mut v_106: Tstrata_types_Expr;
let mut v_107: Tstrata_types_Expr;
v_104 = __f0;
v_105 = __f1;
v_106 = __f2;
v_107 = __f3;
r_142 = k_strata_kernel_expr_first_missing_b7eaeee1_u_o3(v_104, a1, a2, v_105, v_106, v_107);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_114: Tstrata_types_Expr;
let mut v_115: Tstrata_types_Expr;
let mut v_116: Tstrata_types_Expr;
let mut t_117: Tstd_Option_d7d56b19;
let mut r_122: Tstd_Option_d7d56b19;
v_114 = __f0;
v_115 = __f1;
v_116 = __f2;
t_117 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_114, a1.clone(), a2.clone());
{ let __nm_s = t_117;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
let mut t_118: Tstd_Option_d7d56b19;
let mut r_120: Tstd_Option_d7d56b19;
t_118 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_115, a1.clone(), a2.clone());
{ let __nm_s = t_118;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_116;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_119: Tstrata_types_StateNeed;
v_119 = __f0;
r_120 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_120;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_121: Tstrata_types_StateNeed;
v_121 = __f0;
r_122 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_121)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_122;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_124: Tstrata_types_Expr;
let mut v_125: Tstrata_types_Expr;
let mut t_126: Tstd_Option_d7d56b19;
let mut r_128: Tstd_Option_d7d56b19;
v_124 = __f1;
v_125 = __f2;
t_126 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_124, a1.clone(), a2.clone());
{ let __nm_s = t_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_125;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_127: Tstrata_types_StateNeed;
v_127 = __f0;
r_128 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_127)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_128;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_129: Tstrata_types_Expr;
let mut v_130: Tstrata_types_Expr;
let mut t_131: Tstd_Option_d7d56b19;
let mut r_133: Tstd_Option_d7d56b19;
v_129 = __f0;
v_130 = __f1;
t_131 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_129, a1.clone(), a2.clone());
{ let __nm_s = t_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_130;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_132: Tstrata_types_StateNeed;
v_132 = __f0;
r_133 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_132)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_133;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_135: Tstrata_types_Expr;
v_135 = __f1;
tcp_a0 = v_135;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_136: Tstrata_types_Expr;
let mut v_137: Tstrata_types_Expr;
let mut t_138: Tstd_Option_d7d56b19;
let mut r_140: Tstd_Option_d7d56b19;
v_136 = __f0;
v_137 = __f1;
t_138 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_136, a1.clone(), a2.clone());
{ let __nm_s = t_138;
match Arc::unwrap_or_clone(__nm_s.v) {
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
let mut v_139: Tstrata_types_StateNeed;
v_139 = __f0;
r_140 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_139)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_140;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_141: Tstrata_types_Expr;
v_141 = __f0;
tcp_a0 = v_141;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
_ => {
r_142 = __nm_c7541c5d03b436176();
}
}
}
return r_142;
}
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u_l_18(mut a0: u32) -> u8 {
let mut t_19: u8;
let mut r_24: u8;
t_19 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_19) != 0 {
r_24 = 1u8;
} else {
let mut t_20: u8;
let mut r_23: u8;
t_20 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_20) != 0 {
r_23 = 1u8;
} else {
let mut t_21: Big;
let mut t_22: Big;
t_21 = k_std_char_code_b1b749bb(a0);
t_22 = Big::S(95i64);
r_23 = __nm_beq(t_21, t_22);
}
r_24 = r_23;
}
return r_24;
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u_o0(mut v_3: Tstrata_types_Scope, mut a1: Tstrata_kernel_expr_Env, mut v_4: Arc<String>, mut a2: Tstrata_kernel_rules_Lookup) -> Tstd_Option_d7d56b19 {
let mut r_6: Tstd_Option_f8e46209;
let mut r_55: Tstd_Option_d7d56b19;
let mut r_142: Tstd_Option_d7d56b19;
{ let __nm_s = v_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_6 = a1.f_0;
}
__nm_Tstrata_types_Scope::C1 => {
r_6 = a1.f_1;
}
__nm_Tstrata_types_Scope::C2 => {
r_6 = a1.f_2;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_55 = __nm_c7541c5d03b436176();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_7: Tstrata_types_Record;
let mut x_8: Tstrata_types_FieldId;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: u8;
let mut r_28: u8;
let mut t_29: u8;
let mut r_54: Tstd_Option_d7d56b19;
v_7 = __f0;
x_8 = Tstrata_types_FieldId { f_0: v_4.clone() };
t_9 = k_std_str_char_len_96e96389(v_4.clone());
t_10 = Big::S(1i64);
t_11 = __nm_blt(t_9, t_10);
if (t_11) != 0 {
r_28 = 0u8;
} else {
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut r_27: u8;
t_12 = Big::S(64i64);
t_13 = k_std_str_char_len_96e96389(v_4.clone());
t_14 = __nm_blt(t_12, t_13);
if (t_14) != 0 {
r_27 = 0u8;
} else {
let mut t_15: Big;
let mut t_16: u32;
let mut t_17: u8;
let mut r_26: u8;
t_15 = Big::S(0i64);
t_16 = k_std_str_char_at_1cb2f1fd_u(v_4.clone(), t_15);
t_17 = k_std_char_is_ascii_lower_bf9a6c9e(t_16);
if (t_17) != 0 {
let mut t_25: Arc<dyn Fn(u32) -> u8>;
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
r_54 = __nm_c7541c5d03b436176();
} else {
let mut x_30: Tstrata_types_Value;
let mut r_53: Tstd_Option_d7d56b19;
x_30 = k_strata_kernel_state_Record_get_4ef205d7_u(v_7.clone(), x_8.clone());
{ let __nm_s = x_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_35: Tstrata_types_RecordId;
let mut x_36: Tstrata_types_RecordId;
let mut t_37: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_38: Tstrata_types_TenantSchema;
let mut t_39: Tstd_Option_c840c1c2;
let mut r_42: Tstd_Option_0e9265c3;
let mut r_44: Tstd_Option_7c596d00;
let mut r_51: Tstd_Option_d7d56b19;
v_35 = __f0;
x_36 = v_35;
t_37 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_38 = a2.f_0.f_5.clone();
t_39 = k_std_map_get_72d7be2b_u(t_37, t_38.f_1, v_7.f_1);
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_42 = __nm_c40fe626116957586();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_40: Tstrata_types_ObjectTypeDef;
let mut t_41: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
v_40 = __f0;
t_41 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_42 = k_std_map_get_57f6cd71_u(t_41, v_40.f_2, x_8);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_44 = __nm_c3be3d1401b04b4c7();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_43: Tstrata_types_FieldDef;
v_43 = __f0;
r_44 = k_strata_kernel_types_FieldType_ref_target_01044950(v_43.f_2);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_51 = __nm_c7541c5d03b436176();
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_45: Tstd_Tuple3_80823475;
let mut r_50: Tstd_Option_d7d56b19;
v_45 = __f0;
if (v_45.f_2) != 0 {
r_50 = __nm_c7541c5d03b436176();
} else {
let mut t_46: Tstrata_types_Result_0fb4ac60;
let mut r_49: Tstd_Option_d7d56b19;
t_46 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a2, v_45.f_0, x_36);
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
r_49 = __nm_c7541c5d03b436176();
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_48: Tstrata_types_DomainError;
v_48 = __f0;
r_49 = v_48.f_3;
}
_ => {
__nm_trap();
}
}
}
r_50 = r_49;
}
r_51 = r_50;
}
_ => {
__nm_trap();
}
}
}
r_53 = r_51;
}
_ => {
r_53 = __nm_c7541c5d03b436176();
}
}
}
r_54 = r_53;
}
r_55 = r_54;
}
_ => {
__nm_trap();
}
}
}
r_142 = r_55;
return r_142;
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u_o1(mut v_59: Arc<Vec<Tstrata_types_Expr>>, mut a1: Tstrata_kernel_expr_Env, mut a2: Tstrata_kernel_rules_Lookup) -> Tstd_Option_d7d56b19 {
let mut t_60: Tstd_Option_d7d56b19;
let mut t_61: Tstd_Option_d7d56b19;
let mut t_63: u64;
let mut t_64: u64;
let mut r_142: Tstd_Option_d7d56b19;
t_60 = __nm_c7541c5d03b436176();
t_61 = t_60;
t_63 = 0u64;
t_64 = (v_59.len() as u64);
'l_L_65: loop {
__nm_tick("strata.kernel.expr.first_missing");
let mut t_62: Tstrata_types_Expr;
let mut r_67: Tstd_Option_d7d56b19;
if ((((t_63) >= (t_64)) as u8)) != 0 {
break 'l_L_65;
} else {
}
t_62 = v_59[__nm_ix(t_63)].clone();
{ let __nm_s = t_61.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_67 = k_strata_kernel_expr_first_missing_b7eaeee1_u(t_62, a1.clone(), a2.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
r_67 = t_61;
}
_ => {
__nm_trap();
}
}
}
t_61 = r_67;
t_63 = (t_63).wrapping_add(1u64);
}
r_142 = t_61;
return r_142;
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u_o2(mut v_68: Arc<Vec<Tstrata_types_Expr>>, mut a1: Tstrata_kernel_expr_Env, mut a2: Tstrata_kernel_rules_Lookup) -> Tstd_Option_d7d56b19 {
let mut t_69: Tstd_Option_d7d56b19;
let mut t_70: Tstd_Option_d7d56b19;
let mut t_72: u64;
let mut t_73: u64;
let mut r_142: Tstd_Option_d7d56b19;
t_69 = __nm_c7541c5d03b436176();
t_70 = t_69;
t_72 = 0u64;
t_73 = (v_68.len() as u64);
'l_L_74: loop {
__nm_tick("strata.kernel.expr.first_missing");
let mut t_71: Tstrata_types_Expr;
let mut r_76: Tstd_Option_d7d56b19;
if ((((t_72) >= (t_73)) as u8)) != 0 {
break 'l_L_74;
} else {
}
t_71 = v_68[__nm_ix(t_72)].clone();
{ let __nm_s = t_70.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_76 = k_strata_kernel_expr_first_missing_b7eaeee1_u(t_71, a1.clone(), a2.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
r_76 = t_70;
}
_ => {
__nm_trap();
}
}
}
t_70 = r_76;
t_72 = (t_72).wrapping_add(1u64);
}
r_142 = t_70;
return r_142;
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u_o3(mut v_104: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env, mut a2: Tstrata_kernel_rules_Lookup, mut v_105: Tstrata_types_Expr, mut v_106: Tstrata_types_Expr, mut v_107: Tstrata_types_Expr) -> Tstd_Option_d7d56b19 {
let mut t_108: Tstd_Option_d7d56b19;
let mut r_113: Tstd_Option_d7d56b19;
let mut r_142: Tstd_Option_d7d56b19;
t_108 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_104.clone(), a1.clone(), a2.clone());
{ let __nm_s = t_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
let mut t_109: Tstd_Option_d7d56b19;
let mut r_111: Tstd_Option_d7d56b19;
t_109 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_105.clone(), a1.clone(), a2.clone());
{ let __nm_s = t_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_111 = k_strata_kernel_expr_ancestor_missing_da576869_u(v_104, v_105, v_106, v_107, a1, a2);
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_110: Tstrata_types_StateNeed;
v_110 = __f0;
r_111 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_110)) };
}
_ => {
__nm_trap();
}
}
}
r_113 = r_111;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_112: Tstrata_types_StateNeed;
v_112 = __f0;
r_113 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_112)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_113;
return r_142;
}

pub fn k_strata_kernel_expr_holds_7b3c8b1f_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_f9bc265d {
let mut t_0: Tstrata_kernel_expr_Scopes;
let mut t_1: Tstrata_kernel_model_core_tenant_rule_language_Env;
t_0 = k_strata_kernel_expr_Scopes_new_c5fc776a(a1);
t_1 = k_strata_kernel_expr_Scopes_as_env_0b7f4305(t_0);
return k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u(a0, t_1);
}

pub fn k_strata_kernel_expr_missing_d44c9965_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstd_Option_d7d56b19 {
let mut r_1: Tstd_Option_d7d56b19;
{ let __nm_s = a1.f_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_af2ab5ca::C0 => {
r_1 = __nm_c7541c5d03b436176();
}
__nm_Tstd_Option_af2ab5ca::C1(__f0) => {
let mut v_0: Tstrata_kernel_rules_Lookup;
v_0 = __f0.clone();
r_1 = k_strata_kernel_expr_first_missing_b7eaeee1_u(a0, a1, v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_kernel_expr_shape_of_type_4894fda3(mut a0: Tstrata_types_FieldType) -> Tstrata_types_Shape {
let mut r_6: Tstrata_types_Shape;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
r_6 = __nm_c3c38e3731f53ecd3();
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = __nm_ca9fda66cd665eaa2();
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = __nm_ca4031d6280991d54();
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
r_6 = __nm_c849d5159edbca3dc();
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
r_6 = __nm_c36c1606ce0a834a8();
}
_ => {
r_6 = __nm_c0d1130738e181488();
}
}
}
return r_6;
}

pub fn k_strata_kernel_expr_system_attribute_0b598687_u(mut a0: Tstrata_types_Record, mut a1: Arc<String>) -> Tstd_Option_c822ccc5 {
let mut t_0: u8;
let mut r_18: Tstd_Option_c822ccc5;
t_0 = __nm_seq(&*{a1.as_str()}, &*{"$id"});
if (t_0) != 0 {
let mut t_1: Tstrata_types_Value;
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(a0.f_0)) };
r_18 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_1)) };
} else {
let mut t_2: u8;
let mut r_17: Tstd_Option_c822ccc5;
t_2 = __nm_seq(&*{a1.as_str()}, &*{"$version"});
if (t_2) != 0 {
let mut t_3: i64;
let mut t_4: Tstrata_types_Value;
t_3 = ((a0.f_2) as i64);
t_4 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_3)) };
r_17 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_4)) };
} else {
let mut t_5: u8;
let mut r_16: Tstd_Option_c822ccc5;
t_5 = __nm_seq(&*{a1.as_str()}, &*{"$created_at"});
if (t_5) != 0 {
let mut t_6: i64;
let mut t_7: Tstrata_types_Value;
t_6 = a0.f_4.f_0;
t_7 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_6)) };
r_16 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_7)) };
} else {
let mut t_8: u8;
let mut r_15: Tstd_Option_c822ccc5;
t_8 = __nm_seq(&*{a1.as_str()}, &*{"$updated_at"});
if (t_8) != 0 {
let mut t_9: i64;
let mut t_10: Tstrata_types_Value;
t_9 = a0.f_5.f_0;
t_10 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_9)) };
r_15 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_10)) };
} else {
let mut t_11: u8;
let mut r_14: Tstd_Option_c822ccc5;
t_11 = __nm_seq(&*{a1}, &*{"$created_by"});
if (t_11) != 0 {
let mut r_13: Tstrata_types_Value;
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_13 = __nm_c053eefea213274eb();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_12: Tstrata_types_PrincipalId;
v_12 = __f0;
r_13 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_12.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_14 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(r_13)) };
} else {
r_14 = __nm_c12b78aca4344a45f();
}
r_15 = r_14;
}
r_16 = r_15;
}
r_17 = r_16;
}
r_18 = r_17;
}
return r_18;
}

pub fn k_strata_kernel_rules_Lookup_by_field_d16e860c_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId, mut a3: Tstrata_types_Value) -> Tstrata_types_Result_ead41353 {
let mut x_0: Tstrata_types_StateNeed;
let mut t_1: u8;
let mut r_24: Tstrata_types_Result_ead41353;
x_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(a1.clone(), a2.clone(), a3.clone())) };
t_1 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1, x_0.clone());
if (t_1) != 0 {
let mut t_16: Arc<dyn Fn(Tstrata_types_Record) -> u8>;
let mut t_17: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_18: Tstd_Map_4bb70482;
let mut x_19: Tstd_Option_91f6afcc;
let mut r_21: Arc<Vec<Tstrata_types_Record>>;
let mut t_22: Arc<Vec<Tstrata_types_Record>>;
t_16 = { let __c0 = a2; let __c1 = a3; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_2(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
t_17 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_18 = a0.f_0.f_7;
x_19 = k_std_map_get_c0f25c9a_u(t_17, t_18, a1);
{ let __nm_s = x_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_21 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u_k087bf1fe();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
let mut v_20: Tstd_Map_b6bfd7da;
v_20 = __f0;
r_21 = k_std_map_values_f3310c06(v_20);
}
_ => {
__nm_trap();
}
}
}
t_22 = k_std_array_filter_7cea53a3_u(t_16, r_21);
r_24 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_22)) };
} else {
let mut t_23: Tstrata_types_DomainError;
t_23 = k_strata_kernel_rules_insufficient_f1fa08ec(x_0);
r_24 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_23)) };
}
return r_24;
}

fn k_strata_kernel_rules_Lookup_by_field_d16e860c_u_k087bf1fe__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_rules_Lookup_by_field_d16e860c_u_k087bf1fe() -> Arc<Vec<Tstrata_types_Record>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_rules_Lookup_by_field_d16e860c_u_k087bf1fe, k_strata_kernel_rules_Lookup_by_field_d16e860c_u_k087bf1fe__nm_init)) }

pub fn k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_12(mut cp_13: Tstrata_types_Value, mut a0: Tstrata_types_Value) -> u8 {
return k_strata_types_Value_eq_f48447d0_u(a0, cp_13);
}

pub fn k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_2(mut cp_3: Tstrata_types_FieldId, mut cp_5: Tstrata_types_Value, mut a0: Tstrata_types_Record) -> u8 {
let mut x_4: Tstrata_types_Value;
let mut r_15: u8;
x_4 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, cp_3);
{ let __nm_s = x_4.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_11: Arc<Vec<Tstrata_types_Value>>;
let mut t_14: Arc<dyn Fn(Tstrata_types_Value) -> u8>;
v_11 = __f0.clone();
t_14 = { let __c0 = cp_5; (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_12(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
r_15 = k_std_array_any_8ead2542_u(t_14, v_11);
}
_ => {
r_15 = k_strata_types_Value_eq_f48447d0_u(x_4, cp_5);
}
}
}
return r_15;
}

pub fn k_strata_kernel_rules_Lookup_record_8d5eac75_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_RecordId) -> Tstrata_types_Result_0fb4ac60 {
let mut x_0: Tstrata_types_StateNeed;
let mut t_1: u8;
let mut r_4: Tstrata_types_Result_0fb4ac60;
x_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(a1.clone(), a2.clone())) };
t_1 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1, x_0.clone());
if (t_1) != 0 {
let mut t_2: Tstd_Option_f8e46209;
t_2 = k_strata_kernel_state_TenantState_record_0f3416b9_u(a0.f_0, a1, a2);
r_4 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(t_2)) };
} else {
let mut t_3: Tstrata_types_DomainError;
t_3 = k_strata_kernel_rules_insufficient_f1fa08ec(x_0);
r_4 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(t_3)) };
}
return r_4;
}

pub fn k_strata_kernel_rules_Subject_record_2546f624(mut a0: Tstrata_kernel_rules_Subject) -> Tstd_Option_f8e46209 {
let mut r_1: Tstd_Option_f8e46209;
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_1 = a0.f_1;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_0: Tstrata_types_Record;
v_0 = __f0;
r_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_0)) };
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_kernel_rules_Subject_stored_2b30de6e(mut a0: Tstrata_types_Record) -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209;
let mut t_1: Tstd_Option_f8e46209;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a0.clone())) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a0)) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_rules_assigned_roles_a8e09eeb_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_PrincipalId) -> Tstd_Set_a4e5261e {
let mut t_0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut x_1: Tstd_Option_c3522f9c;
let mut r_3: Tstd_Set_a4e5261e;
let mut x_4: Tstd_Set_a4e5261e;
let mut t_5: Arc<Vec<Tstrata_types_TeamDef>>;
let mut t_6: Tstd_Set_a4e5261e;
let mut t_8: u64;
let mut t_9: u64;
t_0 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_30473c54_u(t_0, a0, a2.clone());
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c3522f9c::C0 => {
r_3 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
let mut v_2: Tstd_Set_a4e5261e;
v_2 = __f0;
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
let mut t_7: Tstrata_types_TeamDef;
let mut t_11: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_12: u8;
let mut r_14: Tstd_Set_a4e5261e;
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_5[__nm_ix(t_8)].clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_12 = k_std_set_has_f7dc0dff_u(t_11, t_7.f_2, a2.clone());
if (t_12) != 0 {
let mut t_13: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
t_13 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_14 = k_std_set_union_8cc807ba_u(t_13, t_6, t_7.f_3);
} else {
r_14 = t_6;
}
t_6 = r_14;
t_8 = (t_8).wrapping_add(1u64);
}
return t_6;
}

pub fn k_strata_kernel_rules_authorize_6067ffab_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_Principal, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut a6: Tstrata_kernel_rules_Subject, mut a7: Tstd_Option_af2ab5ca) -> Tstd_Tuple2_2c640bef {
let mut t_0: Tstd_Tuple3_77dd2460;
t_0 = k_strata_kernel_rules_authorize_needing_68404312_u(a0, a1, a2, a3, a4, a5, a6, a7);
return Tstd_Tuple2_2c640bef { f_0: t_0.f_0, f_1: t_0.f_1 };
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_Principal, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut a6: Tstrata_kernel_rules_Subject, mut a7: Tstd_Option_af2ab5ca) -> Tstd_Tuple3_77dd2460 {
let mut x_0: Tstd_Set_a4e5261e;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut x_4: Arc<String>;
let mut t_5: Tstd_Option_f8e46209;
let mut t_6: Tstd_Map_7ba94ddd;
let mut x_7: Tstrata_kernel_expr_Env;
let mut t_8: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_9: Tstrata_types_RoleId;
let mut t_10: u8;
let mut r_416: Tstd_Tuple3_77dd2460;
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a2.clone());
t_1 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_2 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_3 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_2});
x_4 = __nm_cat(t_1, &*{t_3});
t_5 = k_strata_kernel_rules_Subject_record_2546f624(a6.clone());
t_6 = k_std_map_empty_a5915e25();
x_7 = Tstrata_kernel_expr_Env { f_0: t_5, f_1: a6.f_0, f_2: a6.f_1, f_3: t_6, f_4: a3, f_5: a2.clone(), f_6: x_0.clone(), f_7: a7 };
t_8 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_9 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_10 = k_std_set_has_4580e789_u(t_8, x_0.clone(), t_9);
if (t_10) != 0 {
let mut t_11: Arc<Vec<Tstrata_types_Check>>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_Check;
let mut t_17: Arc<Vec<Tstrata_types_Check>>;
let mut t_18: Tstd_Option_d7d56b19;
t_11 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_12 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_13 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_14 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_13});
t_15 = __nm_cat(t_12, &*{t_14});
t_16 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(__nm_t3bc41e5e703883eb(), t_15);
t_17 = { let mut __t = t_11; let __v = t_16; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_18 = __nm_c7541c5d03b436176();
r_416 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_17, f_2: t_18 };
} else {
r_416 = k_strata_kernel_rules_authorize_needing_68404312_u_o0(a5, a4, a0, a2, a1, x_0, x_7);
}
return r_416;
}

fn k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1, k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1__nm_init)) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_k3194a195__nm_init() -> Tstrata_types_Result_e4a67d84 {
let mut t_0: Arc<Vec<Tstrata_types_Check>>;
let mut t_1: Tstd_Option_d7d56b19;
let mut t_2: Tstd_Tuple2_921eda06;
t_0 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_1 = __nm_c7541c5d03b436176();
t_2 = Tstd_Tuple2_921eda06 { f_0: t_0, f_1: t_1 };
return Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_2)) };
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_k3194a195() -> Tstrata_types_Result_e4a67d84 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_rules_authorize_needing_68404312_u_k3194a195, k_strata_kernel_rules_authorize_needing_68404312_u_k3194a195__nm_init)) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b__nm_init() -> Arc<Vec<Tstrata_types_ScopedRole>> {
return Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b() -> Arc<Vec<Tstrata_types_ScopedRole>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b, k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b__nm_init)) }

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_l_124(mut cp_125: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ScopedRole) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_2, cp_125);
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o0(mut a5: Tstrata_types_Resource, mut a4: Tstrata_types_Action, mut a0: Tstrata_types_TenantState, mut a2: Tstrata_types_Principal, mut a1: Tstrata_types_TenantSchema, mut x_0: Tstd_Set_a4e5261e, mut x_7: Tstrata_kernel_expr_Env) -> Tstd_Tuple3_77dd2460 {
let mut r_27: u8;
let mut r_415: Tstd_Tuple3_77dd2460;
let mut r_416: Tstd_Tuple3_77dd2460;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_19: Tstrata_types_ObjectTypeId;
let mut t_20: Tstd_Option_bdfa7315;
let mut r_25: u8;
v_19 = __f0.clone();
t_20 = k_strata_kernel_schema_ObjectAction_of_55de556e(a4.clone());
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bdfa7315::C0 => {
r_25 = 0u8;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
let mut v_21: Tstrata_types_ObjectAction;
let mut t_22: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>;
let mut t_23: Tstd_Set_1aa56dfa;
let mut t_24: Tstrata_types_Grant;
v_21 = __f0;
t_22 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_23 = k_strata_kernel_rules_effective_permission_f4c239b6_u(a0, a2.clone());
t_24 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(v_19, v_21)) };
r_25 = k_std_set_has_81408bc7_u(t_22, t_23, t_24);
}
_ => {
__nm_trap();
}
}
}
r_27 = r_25;
}
_ => {
r_27 = 0u8;
}
}
}
if (r_27) != 0 {
let mut t_28: Arc<Vec<Tstrata_types_Check>>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Tstrata_types_Check;
let mut t_34: Arc<Vec<Tstrata_types_Check>>;
let mut t_35: Tstd_Option_d7d56b19;
t_28 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_29 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_30 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_31 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_30});
t_32 = __nm_cat(t_29, &*{t_31});
t_33 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(__nm_t49099cb04d19a031(), t_32);
t_34 = { let mut __t = t_28; let __v = t_33; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_35 = __nm_c7541c5d03b436176();
r_415 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_34, f_2: t_35 };
} else {
r_415 = k_strata_kernel_rules_authorize_needing_68404312_u_o1(a1, x_0, a4, a5, x_7, a2);
}
r_416 = r_415;
return r_416;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o1(mut a1: Tstrata_types_TenantSchema, mut x_0: Tstd_Set_a4e5261e, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut x_7: Tstrata_kernel_expr_Env, mut a2: Tstrata_types_Principal) -> Tstd_Tuple3_77dd2460 {
let mut t_36: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_37: Tstrata_types_Result_e4a67d84;
let mut t_38: Tstrata_types_Result_e4a67d84;
let mut t_40: u64;
let mut t_41: u64;
let mut x_121: Tstrata_types_Result_e4a67d84;
let mut r_130: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_131: Tstrata_types_Result_e4a67d84;
let mut t_133: u64;
let mut t_134: u64;
let mut x_399: Tstrata_types_Result_e4a67d84;
let mut r_414: Tstd_Tuple3_77dd2460;
let mut r_415: Tstd_Tuple3_77dd2460;
t_36 = k_std_map_values_8f64977d(a1.f_6.clone());
t_37 = k_strata_kernel_rules_authorize_needing_68404312_u_k3194a195();
t_38 = t_37;
t_40 = 0u64;
t_41 = (t_36.len() as u64);
'l_L_42: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
let mut t_39: Tstrata_types_PolicyDef;
let mut r_120: Tstrata_types_Result_e4a67d84;
if ((((t_40) >= (t_41)) as u8)) != 0 {
break 'l_L_42;
} else {
}
t_39 = t_36[__nm_ix(t_40)].clone();
{ let __nm_s = t_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
let mut v_43: Tstd_Tuple3_77dd2460;
v_43 = __f0;
r_120 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_43)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
let mut v_44: Tstd_Tuple2_921eda06;
v_44 = __f0;
r_120 = k_strata_kernel_rules_authorize_needing_68404312_u_o2(x_0.clone(), t_39, a4.clone(), a5.clone(), x_7.clone(), v_44);
}
_ => {
__nm_trap();
}
}
}
t_38 = r_120;
t_40 = (t_40).wrapping_add(1u64);
}
x_121 = t_38;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_122: Tstrata_types_PrincipalId;
let mut r_129: Arc<Vec<Tstrata_types_ScopedRole>>;
v_122 = __f0;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_123: Tstrata_types_ObjectTypeId;
let mut t_126: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>;
let mut t_127: Arc<Vec<Tstrata_types_ScopedRole>>;
v_123 = __f0.clone();
t_126 = { let __c0 = v_123; (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_rules_authorize_needing_68404312_u_l_124(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_127 = k_strata_kernel_scoped_of_8d431571_u(a1.clone(), v_122);
r_129 = k_std_array_filter_718768e5_u(t_126, t_127);
}
_ => {
r_129 = k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b();
}
}
}
r_130 = r_129;
}
_ => {
r_130 = k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b();
}
}
}
t_131 = x_121;
t_133 = 0u64;
t_134 = (r_130.len() as u64);
'l_L_135: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
let mut t_132: Tstrata_types_ScopedRole;
let mut r_398: Tstrata_types_Result_e4a67d84;
if ((((t_133) >= (t_134)) as u8)) != 0 {
break 'l_L_135;
} else {
}
t_132 = r_130[__nm_ix(t_133)].clone();
{ let __nm_s = t_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
let mut v_136: Tstd_Tuple3_77dd2460;
v_136 = __f0;
r_398 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_136)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
let mut v_137: Tstd_Tuple2_921eda06;
v_137 = __f0;
r_398 = k_strata_kernel_rules_authorize_needing_68404312_u_o3(t_132, x_7.clone(), a4.clone(), a1.clone(), v_137, a5.clone());
}
_ => {
__nm_trap();
}
}
}
t_131 = r_398;
t_133 = (t_133).wrapping_add(1u64);
}
x_399 = t_131;
{ let __nm_s = x_399;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
let mut v_400: Tstd_Tuple3_77dd2460;
v_400 = __f0;
r_414 = v_400;
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
let mut v_401: Tstd_Tuple2_921eda06;
v_401 = __f0;
r_414 = k_strata_kernel_rules_authorize_needing_68404312_u_o12(v_401, a4, a5);
}
_ => {
__nm_trap();
}
}
}
r_415 = r_414;
return r_415;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o10(mut t_132: Tstrata_types_ScopedRole, mut v_139: Tstrata_types_Value, mut v_137: Tstd_Tuple2_921eda06) -> Tstrata_types_Result_e4a67d84 {
let mut t_375: Arc<String>;
let mut t_376: Arc<String>;
let mut t_377: Arc<String>;
let mut t_378: u8;
let mut r_379: Arc<String>;
let mut t_380: Arc<String>;
let mut t_381: Arc<String>;
let mut t_382: Tstrata_types_Check;
let mut t_383: Arc<Vec<Tstrata_types_Check>>;
let mut t_384: Tstd_Tuple2_921eda06;
let mut r_385: Tstrata_types_Result_e4a67d84;
t_375 = t_132.f_1.f_0;
t_376 = __nm_cat(__nm_t76b9b9e6c9f963ec(), &*{t_375});
t_377 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_132.f_3);
t_378 = k_strata_kernel_types_Value_is_null_1f043704(v_139);
if (t_378) != 0 {
r_379 = __nm_t77413b11a83af426();
} else {
r_379 = __nm_tb4fa2cc3b3605c12();
}
t_380 = __nm_cat(__nm_t37ff06bfdfdc9b43(), &*{r_379});
t_381 = __nm_cat(t_377, &*{t_380});
t_382 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_376, t_381);
t_383 = { let mut __t = v_137.f_0; let __v = t_382; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_384 = Tstd_Tuple2_921eda06 { f_0: t_383, f_1: v_137.f_1 };
r_385 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_384)) };
return r_385;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o11(mut t_132: Tstrata_types_ScopedRole, mut v_386: Tstrata_types_EvalError, mut v_137: Tstd_Tuple2_921eda06, mut x_7: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_e4a67d84 {
let mut t_387: Arc<String>;
let mut t_388: Arc<String>;
let mut t_389: Arc<String>;
let mut t_390: Arc<String>;
let mut t_391: Arc<String>;
let mut t_392: Tstrata_types_Check;
let mut t_393: Arc<Vec<Tstrata_types_Check>>;
let mut r_395: Tstd_Option_d7d56b19;
let mut t_396: Tstd_Tuple2_921eda06;
let mut r_397: Tstrata_types_Result_e4a67d84;
t_387 = t_132.f_1.f_0;
t_388 = __nm_cat(__nm_t76b9b9e6c9f963ec(), &*{t_387});
t_389 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_132.f_3.clone());
t_390 = __nm_cat(__nm_t845cbaf71d78daef(), &*{v_386.f_0});
t_391 = __nm_cat(t_389, &*{t_390});
t_392 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_388, t_391);
t_393 = { let mut __t = v_137.f_0; let __v = t_392; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
{ let __nm_s = v_137.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_395 = k_strata_kernel_expr_missing_d44c9965_u(t_132.f_3, x_7);
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_394: Tstrata_types_StateNeed;
v_394 = __f0;
r_395 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_394)) };
}
_ => {
__nm_trap();
}
}
}
t_396 = Tstd_Tuple2_921eda06 { f_0: t_393, f_1: r_395 };
r_397 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_396)) };
return r_397;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o12(mut v_401: Tstd_Tuple2_921eda06, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource) -> Tstd_Tuple3_77dd2460 {
let mut t_402: Big;
let mut t_403: Big;
let mut t_404: u8;
let mut r_413: Tstd_Tuple3_77dd2460;
let mut r_414: Tstd_Tuple3_77dd2460;
t_402 = __nm_bofu((((v_401.f_0.len() as u64)) as u128));
t_403 = Big::S(0i64);
t_404 = __nm_beq(t_402, t_403);
if (t_404) != 0 {
let mut t_405: Arc<Vec<Tstrata_types_Check>>;
let mut t_406: Arc<String>;
let mut t_407: Arc<String>;
let mut t_408: Arc<String>;
let mut t_409: Arc<String>;
let mut t_410: Arc<String>;
let mut t_411: Tstrata_types_Check;
let mut t_412: Arc<Vec<Tstrata_types_Check>>;
t_405 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_406 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_407 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_408 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_407});
t_409 = __nm_cat(t_406, &*{t_408});
t_410 = __nm_cat(__nm_t34ec40d5596e4cca(), &*{t_409});
t_411 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_td11d891040c0dcfc(), t_410);
t_412 = { let mut __t = t_405; let __v = t_411; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
r_413 = Tstd_Tuple3_77dd2460 { f_0: 0u8, f_1: t_412, f_2: v_401.f_1 };
} else {
r_413 = Tstd_Tuple3_77dd2460 { f_0: 0u8, f_1: v_401.f_0, f_2: v_401.f_1 };
}
r_414 = r_413;
return r_414;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o2(mut x_0: Tstd_Set_a4e5261e, mut t_39: Tstrata_types_PolicyDef, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut x_7: Tstrata_kernel_expr_Env, mut v_44: Tstd_Tuple2_921eda06) -> Tstrata_types_Result_e4a67d84 {
let mut t_45: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_46: u8;
let mut t_47: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_48: u8;
let mut t_49: u8;
let mut r_55: u8;
let mut t_56: u8;
let mut t_57: u8;
let mut t_58: u8;
let mut r_119: Tstrata_types_Result_e4a67d84;
let mut r_120: Tstrata_types_Result_e4a67d84;
t_45 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_46 = k_std_set_has_4580e789_u(t_45, x_0, t_39.f_1);
t_47 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_48 = k_std_set_has_996aac9e_u(t_47, t_39.f_3, a4.clone());
t_49 = k_strata_types_Resource_eq_ea274497_u(t_39.f_2.clone(), a5.clone());
{ let __nm_s = t_39.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C1 => {
let mut r_53: u8;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
r_53 = 1u8;
}
_ => {
r_53 = 0u8;
}
}
}
r_55 = r_53;
}
_ => {
r_55 = 0u8;
}
}
}
t_56 = ((t_49) | (r_55));
t_57 = ((t_48) & (t_56));
t_58 = ((t_46) & (t_57));
if (t_58) != 0 {
let mut r_117: Tstrata_types_Result_e4a67d84;
{ let __nm_s = t_39.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
let mut t_59: Arc<Vec<Tstrata_types_Check>>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Tstrata_types_Check;
let mut t_67: Arc<Vec<Tstrata_types_Check>>;
let mut t_68: Tstd_Option_d7d56b19;
let mut t_69: Tstd_Tuple3_77dd2460;
t_59 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_60 = t_39.f_0.f_0;
t_61 = __nm_cat(__nm_t3443643f98558050(), &*{t_60});
t_62 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_63 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_64 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_63});
t_65 = __nm_cat(t_62, &*{t_64});
t_66 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_61, t_65);
t_67 = { let mut __t = t_59; let __v = t_66; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_68 = __nm_c7541c5d03b436176();
t_69 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_67, f_2: t_68 };
r_117 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_69)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_70: Tstrata_types_Expr;
let mut t_71: Tstrata_types_Result_862bda5f;
let mut r_116: Tstrata_types_Result_e4a67d84;
v_70 = __f0;
t_71 = k_strata_kernel_expr_eval_1a19cd7b_u(v_70.clone(), x_7.clone());
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_72: Tstrata_types_Value;
let mut r_79: u8;
let mut r_104: Tstrata_types_Result_e4a67d84;
v_72 = __f0;
{ let __nm_s = v_72.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_73: u8;
v_73 = __f0.clone();
r_79 = v_73;
}
_ => {
r_79 = 0u8;
}
}
}
if (r_79) != 0 {
let mut t_80: Arc<Vec<Tstrata_types_Check>>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_types_Check;
let mut t_91: Arc<Vec<Tstrata_types_Check>>;
let mut t_92: Tstd_Option_d7d56b19;
let mut t_93: Tstd_Tuple3_77dd2460;
t_80 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_81 = t_39.f_0.f_0;
t_82 = __nm_cat(__nm_t3443643f98558050(), &*{t_81});
t_83 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_84 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_85 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_84});
t_86 = __nm_cat(t_83, &*{t_85});
t_87 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_70);
t_88 = __nm_cat(__nm_t8d0ddf9c9fee418c(), &*{t_87});
t_89 = __nm_cat(t_86, &*{t_88});
t_90 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_82, t_89);
t_91 = { let mut __t = t_80; let __v = t_90; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_92 = __nm_c7541c5d03b436176();
t_93 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_91, f_2: t_92 };
r_104 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_93)) };
} else {
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: u8;
let mut r_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Tstrata_types_Check;
let mut t_102: Arc<Vec<Tstrata_types_Check>>;
let mut t_103: Tstd_Tuple2_921eda06;
t_94 = t_39.f_0.f_0;
t_95 = __nm_cat(__nm_t3443643f98558050(), &*{t_94});
t_96 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_70);
t_97 = k_strata_kernel_types_Value_is_null_1f043704(v_72);
if (t_97) != 0 {
r_98 = __nm_t77413b11a83af426();
} else {
r_98 = __nm_tb4fa2cc3b3605c12();
}
t_99 = __nm_cat(__nm_t37ff06bfdfdc9b43(), &*{r_98});
t_100 = __nm_cat(t_96, &*{t_99});
t_101 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_95, t_100);
t_102 = { let mut __t = v_44.f_0; let __v = t_101; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_103 = Tstd_Tuple2_921eda06 { f_0: t_102, f_1: v_44.f_1 };
r_104 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_103)) };
}
r_116 = r_104;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_105: Tstrata_types_EvalError;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Tstrata_types_Check;
let mut t_112: Arc<Vec<Tstrata_types_Check>>;
let mut r_114: Tstd_Option_d7d56b19;
let mut t_115: Tstd_Tuple2_921eda06;
v_105 = __f0;
t_106 = t_39.f_0.f_0;
t_107 = __nm_cat(__nm_t3443643f98558050(), &*{t_106});
t_108 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_70.clone());
t_109 = __nm_cat(__nm_t845cbaf71d78daef(), &*{v_105.f_0});
t_110 = __nm_cat(t_108, &*{t_109});
t_111 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_107, t_110);
t_112 = { let mut __t = v_44.f_0; let __v = t_111; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
{ let __nm_s = v_44.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_114 = k_strata_kernel_expr_missing_d44c9965_u(v_70, x_7);
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_113: Tstrata_types_StateNeed;
v_113 = __f0;
r_114 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_113)) };
}
_ => {
__nm_trap();
}
}
}
t_115 = Tstd_Tuple2_921eda06 { f_0: t_112, f_1: r_114 };
r_116 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_115)) };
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
r_119 = r_117;
} else {
let mut t_118: Tstd_Tuple2_921eda06;
t_118 = Tstd_Tuple2_921eda06 { f_0: v_44.f_0, f_1: v_44.f_1 };
r_119 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_118)) };
}
r_120 = r_119;
return r_120;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o3(mut t_132: Tstrata_types_ScopedRole, mut x_7: Tstrata_kernel_expr_Env, mut a4: Tstrata_types_Action, mut a1: Tstrata_types_TenantSchema, mut v_137: Tstd_Tuple2_921eda06, mut a5: Tstrata_types_Resource) -> Tstrata_types_Result_e4a67d84 {
let mut t_138: Tstrata_types_Result_862bda5f;
let mut r_397: Tstrata_types_Result_e4a67d84;
let mut r_398: Tstrata_types_Result_e4a67d84;
t_138 = k_strata_kernel_expr_eval_1a19cd7b_u(t_132.f_3.clone(), x_7.clone());
{ let __nm_s = t_138;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_139: Tstrata_types_Value;
v_139 = __f0;
r_397 = k_strata_kernel_rules_authorize_needing_68404312_u_o4(v_139, a4, a1, v_137, t_132, a5, x_7);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_386: Tstrata_types_EvalError;
v_386 = __f0;
r_397 = k_strata_kernel_rules_authorize_needing_68404312_u_o11(t_132, v_386, v_137, x_7);
}
_ => {
__nm_trap();
}
}
}
r_398 = r_397;
return r_398;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o4(mut v_139: Tstrata_types_Value, mut a4: Tstrata_types_Action, mut a1: Tstrata_types_TenantSchema, mut v_137: Tstd_Tuple2_921eda06, mut t_132: Tstrata_types_ScopedRole, mut a5: Tstrata_types_Resource, mut x_7: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_e4a67d84 {
let mut r_146: u8;
let mut r_385: Tstrata_types_Result_e4a67d84;
let mut r_397: Tstrata_types_Result_e4a67d84;
{ let __nm_s = v_139.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_140: u8;
v_140 = __f0.clone();
r_146 = v_140;
}
_ => {
r_146 = 0u8;
}
}
}
if (r_146) != 0 {
r_385 = k_strata_kernel_rules_authorize_needing_68404312_u_o5(a4, a1, v_137, t_132, a5, x_7);
} else {
r_385 = k_strata_kernel_rules_authorize_needing_68404312_u_o10(t_132, v_139, v_137);
}
r_397 = r_385;
return r_397;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o5(mut a4: Tstrata_types_Action, mut a1: Tstrata_types_TenantSchema, mut v_137: Tstd_Tuple2_921eda06, mut t_132: Tstrata_types_ScopedRole, mut a5: Tstrata_types_Resource, mut x_7: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_e4a67d84 {
let mut t_147: Tstd_Option_bdfa7315;
let mut r_374: Tstrata_types_Result_e4a67d84;
let mut r_385: Tstrata_types_Result_e4a67d84;
t_147 = k_strata_kernel_schema_ObjectAction_of_55de556e(a4.clone());
{ let __nm_s = t_147;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bdfa7315::C0 => {
r_374 = k_strata_kernel_rules_authorize_needing_68404312_u_o6(a1, v_137, t_132, a4, a5, x_7);
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
let mut v_251: Tstrata_types_ObjectAction;
v_251 = __f0;
r_374 = k_strata_kernel_rules_authorize_needing_68404312_u_o7(a1, t_132, v_251, a4, a5, v_137, x_7);
}
_ => {
__nm_trap();
}
}
}
r_385 = r_374;
return r_385;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o6(mut a1: Tstrata_types_TenantSchema, mut v_137: Tstd_Tuple2_921eda06, mut t_132: Tstrata_types_ScopedRole, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut x_7: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_e4a67d84 {
let mut t_148: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_149: Tstd_Tuple2_921eda06;
let mut t_150: Tstrata_types_Result_e4a67d84;
let mut t_151: Tstrata_types_Result_e4a67d84;
let mut t_153: u64;
let mut t_154: u64;
let mut r_374: Tstrata_types_Result_e4a67d84;
t_148 = k_std_map_values_8f64977d(a1.f_6);
t_149 = Tstd_Tuple2_921eda06 { f_0: v_137.f_0, f_1: v_137.f_1 };
t_150 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_149)) };
t_151 = t_150;
t_153 = 0u64;
t_154 = (t_148.len() as u64);
'l_L_155: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
let mut t_152: Tstrata_types_PolicyDef;
let mut r_250: Tstrata_types_Result_e4a67d84;
if ((((t_153) >= (t_154)) as u8)) != 0 {
break 'l_L_155;
} else {
}
t_152 = t_148[__nm_ix(t_153)].clone();
{ let __nm_s = t_151;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
let mut v_156: Tstd_Tuple3_77dd2460;
v_156 = __f0;
r_250 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_156)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
let mut v_157: Tstd_Tuple2_921eda06;
let mut t_158: u8;
let mut t_159: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_160: u8;
let mut t_161: u8;
let mut r_167: u8;
let mut t_168: u8;
let mut t_169: u8;
let mut t_170: u8;
let mut r_249: Tstrata_types_Result_e4a67d84;
v_157 = __f0;
t_158 = k_strata_types_RoleId_eq_72a603d0_u(t_152.f_1, t_132.f_1.clone());
t_159 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_160 = k_std_set_has_996aac9e_u(t_159, t_152.f_3, a4.clone());
t_161 = k_strata_types_Resource_eq_ea274497_u(t_152.f_2.clone(), a5.clone());
{ let __nm_s = t_152.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C1 => {
let mut r_165: u8;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
r_165 = 1u8;
}
_ => {
r_165 = 0u8;
}
}
}
r_167 = r_165;
}
_ => {
r_167 = 0u8;
}
}
}
t_168 = ((t_161) | (r_167));
t_169 = ((t_160) & (t_168));
t_170 = ((t_158) & (t_169));
if (t_170) != 0 {
let mut r_247: Tstrata_types_Result_e4a67d84;
{ let __nm_s = t_152.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
let mut t_171: Arc<Vec<Tstrata_types_Check>>;
let mut t_172: Arc<String>;
let mut t_173: Arc<String>;
let mut t_174: Arc<String>;
let mut t_175: Arc<String>;
let mut t_176: Arc<String>;
let mut t_177: Arc<String>;
let mut t_178: Arc<String>;
let mut t_179: Arc<String>;
let mut t_180: Arc<String>;
let mut t_181: Arc<String>;
let mut t_182: Arc<String>;
let mut t_183: Arc<String>;
let mut t_184: Tstrata_types_Check;
let mut t_185: Arc<Vec<Tstrata_types_Check>>;
let mut t_186: Tstd_Option_d7d56b19;
let mut t_187: Tstd_Tuple3_77dd2460;
t_171 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_172 = t_152.f_0.f_0;
t_173 = t_132.f_1.f_0.clone();
t_174 = __nm_cat(__nm_tad4f21a841a08fa1(), &*{t_173});
t_175 = __nm_cat(t_172, &*{t_174});
t_176 = __nm_cat(__nm_t3443643f98558050(), &*{t_175});
t_177 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_178 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_179 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_178});
t_180 = __nm_cat(t_177, &*{t_179});
t_181 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_132.f_3.clone());
t_182 = __nm_cat(__nm_t8d0ddf9c9fee418c(), &*{t_181});
t_183 = __nm_cat(t_180, &*{t_182});
t_184 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_176, t_183);
t_185 = { let mut __t = t_171; let __v = t_184; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_186 = __nm_c7541c5d03b436176();
t_187 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_185, f_2: t_186 };
r_247 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_187)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_188: Tstrata_types_Expr;
let mut t_189: Tstrata_types_Result_862bda5f;
let mut r_246: Tstrata_types_Result_e4a67d84;
v_188 = __f0;
t_189 = k_strata_kernel_expr_eval_1a19cd7b_u(v_188.clone(), x_7.clone());
{ let __nm_s = t_189;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_190: Tstrata_types_Value;
let mut r_197: u8;
let mut r_231: Tstrata_types_Result_e4a67d84;
v_190 = __f0;
{ let __nm_s = v_190.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_191: u8;
v_191 = __f0.clone();
r_197 = v_191;
}
_ => {
r_197 = 0u8;
}
}
}
if (r_197) != 0 {
let mut t_198: Arc<Vec<Tstrata_types_Check>>;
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
let mut t_209: Arc<String>;
let mut t_210: Arc<String>;
let mut t_211: Arc<String>;
let mut t_212: Arc<String>;
let mut t_213: Arc<String>;
let mut t_214: Tstrata_types_Check;
let mut t_215: Arc<Vec<Tstrata_types_Check>>;
let mut t_216: Tstd_Option_d7d56b19;
let mut t_217: Tstd_Tuple3_77dd2460;
t_198 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_199 = t_152.f_0.f_0;
t_200 = t_132.f_1.f_0.clone();
t_201 = __nm_cat(__nm_tad4f21a841a08fa1(), &*{t_200});
t_202 = __nm_cat(t_199, &*{t_201});
t_203 = __nm_cat(__nm_t3443643f98558050(), &*{t_202});
t_204 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_205 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_206 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_205});
t_207 = __nm_cat(t_204, &*{t_206});
t_208 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_188);
t_209 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_132.f_3.clone());
t_210 = __nm_cat(__nm_te8800e4c78fe295d(), &*{t_209});
t_211 = __nm_cat(t_208, &*{t_210});
t_212 = __nm_cat(__nm_t8d0ddf9c9fee418c(), &*{t_211});
t_213 = __nm_cat(t_207, &*{t_212});
t_214 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_203, t_213);
t_215 = { let mut __t = t_198; let __v = t_214; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_216 = __nm_c7541c5d03b436176();
t_217 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_215, f_2: t_216 };
r_231 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_217)) };
} else {
let mut t_218: Arc<String>;
let mut t_219: Arc<String>;
let mut t_220: Arc<String>;
let mut t_221: Arc<String>;
let mut t_222: Arc<String>;
let mut t_223: Arc<String>;
let mut t_224: u8;
let mut r_225: Arc<String>;
let mut t_226: Arc<String>;
let mut t_227: Arc<String>;
let mut t_228: Tstrata_types_Check;
let mut t_229: Arc<Vec<Tstrata_types_Check>>;
let mut t_230: Tstd_Tuple2_921eda06;
t_218 = t_152.f_0.f_0;
t_219 = t_132.f_1.f_0.clone();
t_220 = __nm_cat(__nm_tad4f21a841a08fa1(), &*{t_219});
t_221 = __nm_cat(t_218, &*{t_220});
t_222 = __nm_cat(__nm_t3443643f98558050(), &*{t_221});
t_223 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_188);
t_224 = k_strata_kernel_types_Value_is_null_1f043704(v_190);
if (t_224) != 0 {
r_225 = __nm_t77413b11a83af426();
} else {
r_225 = __nm_tb4fa2cc3b3605c12();
}
t_226 = __nm_cat(__nm_t37ff06bfdfdc9b43(), &*{r_225});
t_227 = __nm_cat(t_223, &*{t_226});
t_228 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_222, t_227);
t_229 = { let mut __t = v_157.f_0; let __v = t_228; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_230 = Tstd_Tuple2_921eda06 { f_0: t_229, f_1: v_157.f_1 };
r_231 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_230)) };
}
r_246 = r_231;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_232: Tstrata_types_EvalError;
let mut t_233: Arc<String>;
let mut t_234: Arc<String>;
let mut t_235: Arc<String>;
let mut t_236: Arc<String>;
let mut t_237: Arc<String>;
let mut t_238: Arc<String>;
let mut t_239: Arc<String>;
let mut t_240: Arc<String>;
let mut t_241: Tstrata_types_Check;
let mut t_242: Arc<Vec<Tstrata_types_Check>>;
let mut r_244: Tstd_Option_d7d56b19;
let mut t_245: Tstd_Tuple2_921eda06;
v_232 = __f0;
t_233 = t_152.f_0.f_0;
t_234 = t_132.f_1.f_0.clone();
t_235 = __nm_cat(__nm_tad4f21a841a08fa1(), &*{t_234});
t_236 = __nm_cat(t_233, &*{t_235});
t_237 = __nm_cat(__nm_t3443643f98558050(), &*{t_236});
t_238 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_188.clone());
t_239 = __nm_cat(__nm_t845cbaf71d78daef(), &*{v_232.f_0});
t_240 = __nm_cat(t_238, &*{t_239});
t_241 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_237, t_240);
t_242 = { let mut __t = v_157.f_0; let __v = t_241; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
{ let __nm_s = v_157.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_244 = k_strata_kernel_expr_missing_d44c9965_u(v_188, x_7.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_243: Tstrata_types_StateNeed;
v_243 = __f0;
r_244 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_243)) };
}
_ => {
__nm_trap();
}
}
}
t_245 = Tstd_Tuple2_921eda06 { f_0: t_242, f_1: r_244 };
r_246 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_245)) };
}
_ => {
__nm_trap();
}
}
}
r_247 = r_246;
}
_ => {
__nm_trap();
}
}
}
r_249 = r_247;
} else {
let mut t_248: Tstd_Tuple2_921eda06;
t_248 = Tstd_Tuple2_921eda06 { f_0: v_157.f_0, f_1: v_157.f_1 };
r_249 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_248)) };
}
r_250 = r_249;
}
_ => {
__nm_trap();
}
}
}
t_151 = r_250;
t_153 = (t_153).wrapping_add(1u64);
}
r_374 = t_151;
return r_374;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o7(mut a1: Tstrata_types_TenantSchema, mut t_132: Tstrata_types_ScopedRole, mut v_251: Tstrata_types_ObjectAction, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut v_137: Tstd_Tuple2_921eda06, mut x_7: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_e4a67d84 {
let mut t_252: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>;
let mut t_253: Tstd_Set_1aa56dfa;
let mut t_254: Tstrata_types_Grant;
let mut t_255: u8;
let mut r_373: Tstrata_types_Result_e4a67d84;
let mut r_374: Tstrata_types_Result_e4a67d84;
t_252 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_253 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(a1.clone(), t_132.f_1.clone());
t_254 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(t_132.f_2.clone(), v_251)) };
t_255 = k_std_set_has_81408bc7_u(t_252, t_253, t_254);
if (t_255) != 0 {
r_373 = k_strata_kernel_rules_authorize_needing_68404312_u_o8(t_132, a4, a5);
} else {
r_373 = k_strata_kernel_rules_authorize_needing_68404312_u_o9(a1, v_137, t_132, a4, a5, x_7);
}
r_374 = r_373;
return r_374;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o8(mut t_132: Tstrata_types_ScopedRole, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource) -> Tstrata_types_Result_e4a67d84 {
let mut t_256: Arc<Vec<Tstrata_types_Check>>;
let mut t_257: Arc<String>;
let mut t_258: Arc<String>;
let mut t_259: Arc<String>;
let mut t_260: Arc<String>;
let mut t_261: Arc<String>;
let mut t_262: Arc<String>;
let mut t_263: Arc<String>;
let mut t_264: Arc<String>;
let mut t_265: Arc<String>;
let mut t_266: Tstrata_types_Check;
let mut t_267: Arc<Vec<Tstrata_types_Check>>;
let mut t_268: Tstd_Option_d7d56b19;
let mut t_269: Tstd_Tuple3_77dd2460;
let mut r_373: Tstrata_types_Result_e4a67d84;
t_256 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_257 = t_132.f_1.f_0;
t_258 = __nm_cat(__nm_tf10f56694a0b739d(), &*{t_257});
t_259 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_260 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_261 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_260});
t_262 = __nm_cat(t_259, &*{t_261});
t_263 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_132.f_3);
t_264 = __nm_cat(__nm_t8d0ddf9c9fee418c(), &*{t_263});
t_265 = __nm_cat(t_262, &*{t_264});
t_266 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_258, t_265);
t_267 = { let mut __t = t_256; let __v = t_266; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_268 = __nm_c7541c5d03b436176();
t_269 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_267, f_2: t_268 };
r_373 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_269)) };
return r_373;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o9(mut a1: Tstrata_types_TenantSchema, mut v_137: Tstd_Tuple2_921eda06, mut t_132: Tstrata_types_ScopedRole, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut x_7: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_e4a67d84 {
let mut t_270: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_271: Tstd_Tuple2_921eda06;
let mut t_272: Tstrata_types_Result_e4a67d84;
let mut t_273: Tstrata_types_Result_e4a67d84;
let mut t_275: u64;
let mut t_276: u64;
let mut r_373: Tstrata_types_Result_e4a67d84;
t_270 = k_std_map_values_8f64977d(a1.f_6);
t_271 = Tstd_Tuple2_921eda06 { f_0: v_137.f_0, f_1: v_137.f_1 };
t_272 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_271)) };
t_273 = t_272;
t_275 = 0u64;
t_276 = (t_270.len() as u64);
'l_L_277: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
let mut t_274: Tstrata_types_PolicyDef;
let mut r_372: Tstrata_types_Result_e4a67d84;
if ((((t_275) >= (t_276)) as u8)) != 0 {
break 'l_L_277;
} else {
}
t_274 = t_270[__nm_ix(t_275)].clone();
{ let __nm_s = t_273;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
let mut v_278: Tstd_Tuple3_77dd2460;
v_278 = __f0;
r_372 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_278)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
let mut v_279: Tstd_Tuple2_921eda06;
let mut t_280: u8;
let mut t_281: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_282: u8;
let mut t_283: u8;
let mut r_289: u8;
let mut t_290: u8;
let mut t_291: u8;
let mut t_292: u8;
let mut r_371: Tstrata_types_Result_e4a67d84;
v_279 = __f0;
t_280 = k_strata_types_RoleId_eq_72a603d0_u(t_274.f_1, t_132.f_1.clone());
t_281 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_282 = k_std_set_has_996aac9e_u(t_281, t_274.f_3, a4.clone());
t_283 = k_strata_types_Resource_eq_ea274497_u(t_274.f_2.clone(), a5.clone());
{ let __nm_s = t_274.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C1 => {
let mut r_287: u8;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
r_287 = 1u8;
}
_ => {
r_287 = 0u8;
}
}
}
r_289 = r_287;
}
_ => {
r_289 = 0u8;
}
}
}
t_290 = ((t_283) | (r_289));
t_291 = ((t_282) & (t_290));
t_292 = ((t_280) & (t_291));
if (t_292) != 0 {
let mut r_369: Tstrata_types_Result_e4a67d84;
{ let __nm_s = t_274.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
let mut t_293: Arc<Vec<Tstrata_types_Check>>;
let mut t_294: Arc<String>;
let mut t_295: Arc<String>;
let mut t_296: Arc<String>;
let mut t_297: Arc<String>;
let mut t_298: Arc<String>;
let mut t_299: Arc<String>;
let mut t_300: Arc<String>;
let mut t_301: Arc<String>;
let mut t_302: Arc<String>;
let mut t_303: Arc<String>;
let mut t_304: Arc<String>;
let mut t_305: Arc<String>;
let mut t_306: Tstrata_types_Check;
let mut t_307: Arc<Vec<Tstrata_types_Check>>;
let mut t_308: Tstd_Option_d7d56b19;
let mut t_309: Tstd_Tuple3_77dd2460;
t_293 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_294 = t_274.f_0.f_0;
t_295 = t_132.f_1.f_0.clone();
t_296 = __nm_cat(__nm_tad4f21a841a08fa1(), &*{t_295});
t_297 = __nm_cat(t_294, &*{t_296});
t_298 = __nm_cat(__nm_t3443643f98558050(), &*{t_297});
t_299 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_300 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_301 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_300});
t_302 = __nm_cat(t_299, &*{t_301});
t_303 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_132.f_3.clone());
t_304 = __nm_cat(__nm_t8d0ddf9c9fee418c(), &*{t_303});
t_305 = __nm_cat(t_302, &*{t_304});
t_306 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_298, t_305);
t_307 = { let mut __t = t_293; let __v = t_306; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_308 = __nm_c7541c5d03b436176();
t_309 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_307, f_2: t_308 };
r_369 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_309)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_310: Tstrata_types_Expr;
let mut t_311: Tstrata_types_Result_862bda5f;
let mut r_368: Tstrata_types_Result_e4a67d84;
v_310 = __f0;
t_311 = k_strata_kernel_expr_eval_1a19cd7b_u(v_310.clone(), x_7.clone());
{ let __nm_s = t_311;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_312: Tstrata_types_Value;
let mut r_319: u8;
let mut r_353: Tstrata_types_Result_e4a67d84;
v_312 = __f0;
{ let __nm_s = v_312.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_313: u8;
v_313 = __f0.clone();
r_319 = v_313;
}
_ => {
r_319 = 0u8;
}
}
}
if (r_319) != 0 {
let mut t_320: Arc<Vec<Tstrata_types_Check>>;
let mut t_321: Arc<String>;
let mut t_322: Arc<String>;
let mut t_323: Arc<String>;
let mut t_324: Arc<String>;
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
let mut t_336: Tstrata_types_Check;
let mut t_337: Arc<Vec<Tstrata_types_Check>>;
let mut t_338: Tstd_Option_d7d56b19;
let mut t_339: Tstd_Tuple3_77dd2460;
t_320 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_321 = t_274.f_0.f_0;
t_322 = t_132.f_1.f_0.clone();
t_323 = __nm_cat(__nm_tad4f21a841a08fa1(), &*{t_322});
t_324 = __nm_cat(t_321, &*{t_323});
t_325 = __nm_cat(__nm_t3443643f98558050(), &*{t_324});
t_326 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_327 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_328 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_327});
t_329 = __nm_cat(t_326, &*{t_328});
t_330 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_310);
t_331 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_132.f_3.clone());
t_332 = __nm_cat(__nm_te8800e4c78fe295d(), &*{t_331});
t_333 = __nm_cat(t_330, &*{t_332});
t_334 = __nm_cat(__nm_t8d0ddf9c9fee418c(), &*{t_333});
t_335 = __nm_cat(t_329, &*{t_334});
t_336 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_325, t_335);
t_337 = { let mut __t = t_320; let __v = t_336; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_338 = __nm_c7541c5d03b436176();
t_339 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_337, f_2: t_338 };
r_353 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_339)) };
} else {
let mut t_340: Arc<String>;
let mut t_341: Arc<String>;
let mut t_342: Arc<String>;
let mut t_343: Arc<String>;
let mut t_344: Arc<String>;
let mut t_345: Arc<String>;
let mut t_346: u8;
let mut r_347: Arc<String>;
let mut t_348: Arc<String>;
let mut t_349: Arc<String>;
let mut t_350: Tstrata_types_Check;
let mut t_351: Arc<Vec<Tstrata_types_Check>>;
let mut t_352: Tstd_Tuple2_921eda06;
t_340 = t_274.f_0.f_0;
t_341 = t_132.f_1.f_0.clone();
t_342 = __nm_cat(__nm_tad4f21a841a08fa1(), &*{t_341});
t_343 = __nm_cat(t_340, &*{t_342});
t_344 = __nm_cat(__nm_t3443643f98558050(), &*{t_343});
t_345 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_310);
t_346 = k_strata_kernel_types_Value_is_null_1f043704(v_312);
if (t_346) != 0 {
r_347 = __nm_t77413b11a83af426();
} else {
r_347 = __nm_tb4fa2cc3b3605c12();
}
t_348 = __nm_cat(__nm_t37ff06bfdfdc9b43(), &*{r_347});
t_349 = __nm_cat(t_345, &*{t_348});
t_350 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_344, t_349);
t_351 = { let mut __t = v_279.f_0; let __v = t_350; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_352 = Tstd_Tuple2_921eda06 { f_0: t_351, f_1: v_279.f_1 };
r_353 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_352)) };
}
r_368 = r_353;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_354: Tstrata_types_EvalError;
let mut t_355: Arc<String>;
let mut t_356: Arc<String>;
let mut t_357: Arc<String>;
let mut t_358: Arc<String>;
let mut t_359: Arc<String>;
let mut t_360: Arc<String>;
let mut t_361: Arc<String>;
let mut t_362: Arc<String>;
let mut t_363: Tstrata_types_Check;
let mut t_364: Arc<Vec<Tstrata_types_Check>>;
let mut r_366: Tstd_Option_d7d56b19;
let mut t_367: Tstd_Tuple2_921eda06;
v_354 = __f0;
t_355 = t_274.f_0.f_0;
t_356 = t_132.f_1.f_0.clone();
t_357 = __nm_cat(__nm_tad4f21a841a08fa1(), &*{t_356});
t_358 = __nm_cat(t_355, &*{t_357});
t_359 = __nm_cat(__nm_t3443643f98558050(), &*{t_358});
t_360 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_310.clone());
t_361 = __nm_cat(__nm_t845cbaf71d78daef(), &*{v_354.f_0});
t_362 = __nm_cat(t_360, &*{t_361});
t_363 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_359, t_362);
t_364 = { let mut __t = v_279.f_0; let __v = t_363; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
{ let __nm_s = v_279.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_366 = k_strata_kernel_expr_missing_d44c9965_u(v_310, x_7.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_365: Tstrata_types_StateNeed;
v_365 = __f0;
r_366 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_365)) };
}
_ => {
__nm_trap();
}
}
}
t_367 = Tstd_Tuple2_921eda06 { f_0: t_364, f_1: r_366 };
r_368 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_367)) };
}
_ => {
__nm_trap();
}
}
}
r_369 = r_368;
}
_ => {
__nm_trap();
}
}
}
r_371 = r_369;
} else {
let mut t_370: Tstd_Tuple2_921eda06;
t_370 = Tstd_Tuple2_921eda06 { f_0: v_279.f_0, f_1: v_279.f_1 };
r_371 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_370)) };
}
r_372 = r_371;
}
_ => {
__nm_trap();
}
}
}
t_273 = r_372;
t_275 = (t_275).wrapping_add(1u64);
}
r_373 = t_273;
return r_373;
}

pub fn k_strata_kernel_rules_effective_permission_f4c239b6_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> Tstd_Set_1aa56dfa {
let mut t_0: Tstd_Set_a4e5261e;
let mut t_1: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_2: Tstd_Set_1aa56dfa;
let mut t_3: Tstd_Set_1aa56dfa;
let mut t_5: u64;
let mut t_6: u64;
t_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1);
t_1 = k_std_set_elements_7ed4fff1(t_0);
t_2 = k_std_set_empty_8023d987();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.rules.effective_permissions");
let mut t_4: Tstrata_types_RoleId;
let mut t_8: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>;
let mut t_9: Tstd_Set_1aa56dfa;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_9 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(a0.f_5.clone(), t_4);
t_3 = k_std_set_union_b5836fc7_u(t_8, t_3, t_9);
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_rules_holds_any_eacfda35_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_1aa56dfa) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Set_a4e5261e;
let mut t_2: Tstrata_types_RoleId;
let mut t_3: u8;
let mut t_4: Big;
let mut t_5: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>;
let mut t_6: Tstd_Set_1aa56dfa;
let mut t_7: Tstd_Set_1aa56dfa;
let mut t_8: Big;
let mut t_9: u8;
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
let mut x_0: Tstd_Set_a4e5261e;
let mut t_1: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_2: Tstrata_types_RoleId;
let mut t_3: u8;
let mut r_32: u8;
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1.clone());
t_1 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_3 = k_std_set_has_4580e789_u(t_1, x_0.clone(), t_2);
if (t_3) != 0 {
r_32 = 1u8;
} else {
let mut r_12: u8;
let mut r_31: u8;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_4: Tstrata_types_ObjectTypeId;
let mut t_5: Tstd_Option_bdfa7315;
let mut r_10: u8;
v_4 = __f0.clone();
t_5 = k_strata_kernel_schema_ObjectAction_of_55de556e(a2.clone());
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bdfa7315::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
let mut v_6: Tstrata_types_ObjectAction;
let mut t_7: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>;
let mut t_8: Tstd_Set_1aa56dfa;
let mut t_9: Tstrata_types_Grant;
v_6 = __f0;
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
_ => {
r_12 = 0u8;
}
}
}
if (r_12) != 0 {
r_31 = 1u8;
} else {
let mut t_28: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>;
let mut t_29: Tstd_Map_c09b7cca;
let mut t_30: Arc<Vec<Tstrata_types_PolicyDef>>;
t_28 = { let __c0 = x_0; let __c1 = a2; let __c2 = a3; let __c3 = a4; (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_rules_holds_policy_power_6059967a_u_l_13(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
t_29 = a0.f_5.f_6;
t_30 = k_std_map_values_8f64977d(t_29);
r_31 = k_std_array_any_44989b9c_u(t_28, t_30);
}
r_32 = r_31;
}
return r_32;
}

pub fn k_strata_kernel_rules_holds_policy_power_6059967a_u_l_13(mut cp_15: Tstd_Set_a4e5261e, mut cp_18: Tstrata_types_Action, mut cp_20: Tstrata_types_Resource, mut cp_24: Tstd_Option_28e54c83, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut t_14: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_16: u8;
let mut t_17: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_19: u8;
let mut t_21: u8;
let mut r_25: u8;
let mut t_26: u8;
let mut t_27: u8;
t_14 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_16 = k_std_set_has_4580e789_u(t_14, cp_15, a0.f_1);
t_17 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_19 = k_std_set_has_996aac9e_u(t_17, a0.f_3, cp_18);
t_21 = k_strata_kernel_rules_resource_covers_f6c63b48_u(a0.f_2, cp_20);
{ let __nm_s = a0.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_25 = 1u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut t_23: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>;
t_23 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
r_25 = k_std_Option_eq_bcc6a724_u(t_23, a0.f_4, cp_24);
}
_ => {
__nm_trap();
}
}
}
t_26 = ((t_21) & (r_25));
t_27 = ((t_19) & (t_26));
return ((t_16) & (t_27));
}

pub fn k_strata_kernel_rules_holds_power_ba340abd_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Action, mut a3: Tstrata_types_Resource) -> u8 {
let mut t_0: Tstd_Option_28e54c83;
t_0 = __nm_c1cb97e7aea4839a7();
return k_strata_kernel_rules_holds_policy_power_6059967a_u(a0, a1, a2, a3, t_0);
}

pub fn k_strata_kernel_rules_insufficient_f1fa08ec(mut a0: Tstrata_types_StateNeed) -> Tstrata_types_DomainError {
let mut x_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_2: Tstrata_types_Check;
let mut t_3: Tstrata_types_ErrorKind;
let mut t_4: Arc<Vec<Tstrata_types_Check>>;
let mut t_5: Arc<Vec<Tstrata_types_Check>>;
let mut t_6: Tstd_Option_d7d56b19;
x_0 = k_strata_kernel_debug_types_StateNeed_daab0f04(a0.clone());
x_1 = __nm_cat(__nm_t55a796e6e2a74813(), &*{x_0.as_str()});
x_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_te9e0780b014284be(), x_0);
t_3 = __nm_c565af3e4c61071da();
t_4 = k_strata_kernel_rules_insufficient_f1fa08ec_k28925ec0();
t_5 = { let mut __t = t_4; let __v = x_2; __nm_push("strata.kernel.rules.insufficient", &mut __t, __v); __t };
t_6 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(a0)) };
return Tstrata_types_DomainError { f_0: t_3, f_1: x_1, f_2: t_5, f_3: t_6 };
}

fn k_strata_kernel_rules_insufficient_f1fa08ec_k28925ec0__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_rules_insufficient_f1fa08ec_k28925ec0() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_rules_insufficient_f1fa08ec_k28925ec0, k_strata_kernel_rules_insufficient_f1fa08ec_k28925ec0__nm_init)) }

pub fn k_strata_kernel_rules_may_attempt_b0c6b353_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Action, mut a3: Tstrata_types_Resource) -> u8 {
let mut x_0: Tstd_Set_a4e5261e;
let mut r_9: u8;
let mut x_10: u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_12: Tstrata_types_RoleId;
let mut t_13: u8;
let mut t_31: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>;
let mut t_32: Tstd_Map_c09b7cca;
let mut t_33: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_34: u8;
let mut t_35: u8;
let mut t_36: u8;
let mut t_37: u8;
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1.clone());
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_1: Tstrata_types_ObjectTypeId;
let mut t_2: Tstd_Option_bdfa7315;
let mut r_7: u8;
v_1 = __f0.clone();
t_2 = k_strata_kernel_schema_ObjectAction_of_55de556e(a2.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bdfa7315::C0 => {
r_7 = 0u8;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
let mut v_3: Tstrata_types_ObjectAction;
let mut t_4: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>;
let mut t_5: Tstd_Set_1aa56dfa;
let mut t_6: Tstrata_types_Grant;
v_3 = __f0;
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
_ => {
r_9 = 0u8;
}
}
}
x_10 = r_9;
t_11 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_13 = k_std_set_has_4580e789_u(t_11, x_0.clone(), t_12);
t_31 = { let __c0 = x_0; let __c1 = a2.clone(); let __c2 = a3.clone(); (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_rules_may_attempt_b0c6b353_u_l_14(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
t_32 = a0.f_5.f_6.clone();
t_33 = k_std_map_values_8f64977d(t_32);
t_34 = k_std_array_any_44989b9c_u(t_31, t_33);
t_35 = k_strata_kernel_rules_may_attempt_through__d75b4633_u(a0, a1, a2, a3);
t_36 = ((t_34) | (t_35));
t_37 = ((x_10) | (t_36));
return ((t_13) | (t_37));
}

pub fn k_strata_kernel_rules_may_attempt_b0c6b353_u_l_14(mut cp_16: Tstd_Set_a4e5261e, mut cp_19: Tstrata_types_Action, mut cp_21: Tstrata_types_Resource, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut t_15: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_17: u8;
let mut t_18: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_20: u8;
let mut t_22: u8;
let mut r_28: u8;
let mut t_29: u8;
let mut t_30: u8;
t_15 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_17 = k_std_set_has_4580e789_u(t_15, cp_16, a0.f_1);
t_18 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_20 = k_std_set_has_996aac9e_u(t_18, a0.f_3, cp_19);
t_22 = k_strata_types_Resource_eq_ea274497_u(a0.f_2.clone(), cp_21.clone());
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C1 => {
let mut r_26: u8;
{ let __nm_s = cp_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
r_26 = 1u8;
}
_ => {
r_26 = 0u8;
}
}
}
r_28 = r_26;
}
_ => {
r_28 = 0u8;
}
}
}
t_29 = ((t_22) | (r_28));
t_30 = ((t_20) & (t_29));
return ((t_17) & (t_30));
}

pub fn k_strata_kernel_rules_may_attempt_through__d75b4633_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Action, mut a3: Tstrata_types_Resource) -> u8 {
let mut r_37: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_0: Tstrata_types_PrincipalId;
let mut r_36: u8;
v_0 = __f0;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_1: Tstrata_types_ObjectTypeId;
let mut t_29: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>;
let mut t_32: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>;
let mut t_33: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_34: Arc<Vec<Tstrata_types_ScopedRole>>;
v_1 = __f0;
t_29 = { let __c0 = a2; let __c1 = a0.f_5.clone(); let __c2 = v_1.clone(); let __c3 = a0.f_5.f_6.clone(); (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_2(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_32 = { let __c0 = v_1; (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_30(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_33 = k_strata_kernel_scoped_of_8d431571_u(a0.f_5, v_0);
t_34 = k_std_array_filter_718768e5_u(t_32, t_33);
r_36 = k_std_array_any_e06f10a6_u(t_29, t_34);
}
_ => {
r_36 = 0u8;
}
}
}
r_37 = r_36;
}
_ => {
r_37 = 0u8;
}
}
}
return r_37;
}

pub fn k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_12(mut cp_13: Tstrata_types_RoleId, mut cp_16: Tstrata_types_Action, mut cp_20: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut t_14: u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_17: u8;
let mut t_18: Tstrata_types_Resource;
let mut t_19: u8;
let mut t_21: Tstrata_types_Resource;
let mut t_22: u8;
let mut t_23: u8;
let mut t_24: u8;
t_14 = k_strata_types_RoleId_eq_72a603d0_u(a0.f_1, cp_13);
t_15 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_17 = k_std_set_has_996aac9e_u(t_15, a0.f_3, cp_16);
t_18 = __nm_ccfc0a74771f0e8eb();
t_19 = k_strata_types_Resource_eq_ea274497_u(a0.f_2.clone(), t_18);
t_21 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(cp_20)) };
t_22 = k_strata_types_Resource_eq_ea274497_u(a0.f_2, t_21);
t_23 = ((t_19) | (t_22));
t_24 = ((t_17) & (t_23));
return ((t_14) & (t_24));
}

pub fn k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_2(mut cp_3: Tstrata_types_Action, mut cp_7: Tstrata_types_TenantSchema, mut cp_9: Tstrata_types_ObjectTypeId, mut cp_26: Tstd_Map_c09b7cca, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_4: Tstd_Option_bdfa7315;
let mut r_11: u8;
let mut t_25: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>;
let mut t_27: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_28: u8;
t_4 = k_strata_kernel_schema_ObjectAction_of_55de556e(cp_3.clone());
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bdfa7315::C0 => {
r_11 = 0u8;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
let mut v_5: Tstrata_types_ObjectAction;
let mut t_6: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>;
let mut t_8: Tstd_Set_1aa56dfa;
let mut t_10: Tstrata_types_Grant;
v_5 = __f0;
t_6 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(cp_7, a0.f_1.clone());
t_10 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(cp_9.clone(), v_5)) };
r_11 = k_std_set_has_81408bc7_u(t_6, t_8, t_10);
}
_ => {
__nm_trap();
}
}
}
t_25 = { let __c0 = a0.f_1; let __c1 = cp_3; let __c2 = cp_9; (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_12(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
t_27 = k_std_map_values_8f64977d(cp_26);
t_28 = k_std_array_any_44989b9c_u(t_25, t_27);
return ((r_11) | (t_28));
}

pub fn k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_30(mut cp_31: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ScopedRole) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_2, cp_31);
}

pub fn k_strata_kernel_rules_resource_covers_f6c63b48_u(mut a0: Tstrata_types_Resource, mut a1: Tstrata_types_Resource) -> u8 {
let mut t_0: u8;
let mut r_7: u8;
t_0 = k_strata_types_Resource_eq_ea274497_u(a0.clone(), a1.clone());
if (t_0) != 0 {
r_7 = 1u8;
} else {
let mut r_6: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C1 => {
let mut r_4: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
r_4 = 1u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_4 = 1u8;
}
_ => {
r_4 = 0u8;
}
}
}
r_6 = r_4;
}
_ => {
r_6 = 0u8;
}
}
}
r_7 = r_6;
}
return r_7;
}

pub fn k_strata_kernel_rules_role_capabilities_72752e36_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_RoleId) -> Tstd_Set_284063f7 {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Tstd_Set_1aa56dfa;
let mut t_2: Arc<Vec<Tstrata_types_Grant>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_6: u64;
let mut t_7: u64;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(a0, a1);
t_2 = k_std_set_elements_900ebbb8(t_1);
t_3 = k_strata_kernel_rules_role_capabilities_72752e36_u_k07bb6011();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.rules.role_capabilities");
let mut t_5: Tstrata_types_Grant;
let mut r_12: Arc<Vec<Arc<String>>>;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Grant::C0(__f0) => {
let mut v_9: Arc<String>;
v_9 = __f0;
r_12 = { let mut __t = t_4; let __v = v_9; __nm_push("strata.kernel.rules.role_capabilities", &mut __t, __v); __t };
}
__nm_Tstrata_types_Grant::C1(__f0, __f1) => {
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

fn k_strata_kernel_rules_role_capabilities_72752e36_u_k07bb6011__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_rules_role_capabilities_72752e36_u_k07bb6011() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_rules_role_capabilities_72752e36_u_k07bb6011, k_strata_kernel_rules_role_capabilities_72752e36_u_k07bb6011__nm_init)) }

pub fn k_strata_kernel_rules_roles_of_b70b3808_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> Tstd_Set_a4e5261e {
let mut r_8: Tstd_Set_a4e5261e;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_8 = k_std_set_empty_1c7e9b02();
}
__nm_Tstrata_types_Principal::C1 => {
let mut t_0: Tstrata_types_RoleId;
t_0 = k_strata_kernel_types_public_role_c2db6245(0u8);
r_8 = k_std_set_singleton_da42c43d(t_0);
}
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_1: Tstrata_types_PrincipalId;
let mut x_2: Tstd_Option_c3522f9c;
let mut r_7: Tstd_Set_a4e5261e;
v_1 = __f0;
x_2 = k_strata_kernel_automation_automation_role_d889f745_u(a0.f_5.clone(), v_1.clone());
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c3522f9c::C0 => {
let mut x_3: Tstd_Set_a4e5261e;
let mut t_4: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_5: Tstrata_types_RoleId;
x_3 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(a0.f_6, a0.f_5, v_1);
t_4 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_types_public_role_c2db6245(0u8);
r_7 = k_std_set_insert_d807bca6_u(t_4, x_3, t_5);
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
let mut v_6: Tstd_Set_a4e5261e;
v_6 = __f0;
r_7 = v_6;
}
_ => {
__nm_trap();
}
}
}
r_8 = r_7;
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

struct __nm_Ks {
__nm_c053eefea213274eb: std::cell::RefCell<Option<Tstrata_types_Value>>,
__nm_c0d1130738e181488: std::cell::RefCell<Option<Tstrata_types_Shape>>,
__nm_c12b78aca4344a45f: std::cell::RefCell<Option<Tstd_Option_c822ccc5>>,
__nm_c1cb97e7aea4839a7: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
__nm_c36c1606ce0a834a8: std::cell::RefCell<Option<Tstrata_types_Shape>>,
__nm_c3be3d1401b04b4c7: std::cell::RefCell<Option<Tstd_Option_7c596d00>>,
__nm_c3c38e3731f53ecd3: std::cell::RefCell<Option<Tstrata_types_Shape>>,
__nm_c40fe626116957586: std::cell::RefCell<Option<Tstd_Option_0e9265c3>>,
__nm_c47e228dc861c67ea: std::cell::RefCell<Option<Tstd_Option_be7687be>>,
__nm_c565af3e4c61071da: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_c748d5846b8237367: std::cell::RefCell<Option<Tstd_Option_af2ab5ca>>,
__nm_c7541c5d03b436176: std::cell::RefCell<Option<Tstd_Option_d7d56b19>>,
__nm_c849d5159edbca3dc: std::cell::RefCell<Option<Tstrata_types_Shape>>,
__nm_ca4031d6280991d54: std::cell::RefCell<Option<Tstrata_types_Shape>>,
__nm_ca9fda66cd665eaa2: std::cell::RefCell<Option<Tstrata_types_Shape>>,
__nm_cbb0a8aa7379e001d: std::cell::RefCell<Option<Tstd_Option_59b01493>>,
__nm_cbc40585e8246c5b5: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_ccfc0a74771f0e8eb: std::cell::RefCell<Option<Tstrata_types_Resource>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_t0ab7e99f85fffc71: std::cell::RefCell<Option<Arc<String>>>,
__nm_t28c996166ebda0a9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3443643f98558050: std::cell::RefCell<Option<Arc<String>>>,
__nm_t34ec40d5596e4cca: std::cell::RefCell<Option<Arc<String>>>,
__nm_t37ff06bfdfdc9b43: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3bc41e5e703883eb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t48ce91d1cc303714: std::cell::RefCell<Option<Arc<String>>>,
__nm_t49099cb04d19a031: std::cell::RefCell<Option<Arc<String>>>,
__nm_t55a796e6e2a74813: std::cell::RefCell<Option<Arc<String>>>,
__nm_t65e27d27df0983a1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t76b9b9e6c9f963ec: std::cell::RefCell<Option<Arc<String>>>,
__nm_t77413b11a83af426: std::cell::RefCell<Option<Arc<String>>>,
__nm_t845cbaf71d78daef: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8d0ddf9c9fee418c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t96edf8b66b5ed670: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta275af5eea1b9e1e: std::cell::RefCell<Option<Arc<String>>>,
__nm_tad4f21a841a08fa1: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb4fa2cc3b3605c12: std::cell::RefCell<Option<Arc<String>>>,
__nm_td11d891040c0dcfc: std::cell::RefCell<Option<Arc<String>>>,
__nm_te8800e4c78fe295d: std::cell::RefCell<Option<Arc<String>>>,
__nm_te95850d222b07583: std::cell::RefCell<Option<Arc<String>>>,
__nm_te9e0780b014284be: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf10f56694a0b739d: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_expr_Scopes_follow_1bc7a87a_u_ked413161: std::cell::RefCell<Option<Tstrata_types_Result_7ece02a5>>,
k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_u_k2de36b92: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_kernel_expr_TypeEnv_follow_98027282_u_ke7908c74: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k1a7cee56: std::cell::RefCell<Option<Tstrata_types_Result_c4a3b3f7>>,
k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab: std::cell::RefCell<Option<Tstrata_types_Result_c4a3b3f7>>,
k_strata_kernel_expr_attribute_c35d369f_u_k6dcdca7a: std::cell::RefCell<Option<Tstrata_types_Result_862bda5f>>,
k_strata_kernel_rules_Lookup_by_field_d16e860c_u_k087bf1fe: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Record>>>>,
k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
k_strata_kernel_rules_authorize_needing_68404312_u_k3194a195: std::cell::RefCell<Option<Tstrata_types_Result_e4a67d84>>,
k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_ScopedRole>>>>,
k_strata_kernel_rules_insufficient_f1fa08ec_k28925ec0: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
k_strata_kernel_rules_role_capabilities_72752e36_u_k07bb6011: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c053eefea213274eb: std::cell::RefCell::new(None), __nm_c0d1130738e181488: std::cell::RefCell::new(None), __nm_c12b78aca4344a45f: std::cell::RefCell::new(None), __nm_c1cb97e7aea4839a7: std::cell::RefCell::new(None), __nm_c36c1606ce0a834a8: std::cell::RefCell::new(None), __nm_c3be3d1401b04b4c7: std::cell::RefCell::new(None), __nm_c3c38e3731f53ecd3: std::cell::RefCell::new(None), __nm_c40fe626116957586: std::cell::RefCell::new(None), __nm_c47e228dc861c67ea: std::cell::RefCell::new(None), __nm_c565af3e4c61071da: std::cell::RefCell::new(None), __nm_c748d5846b8237367: std::cell::RefCell::new(None), __nm_c7541c5d03b436176: std::cell::RefCell::new(None), __nm_c849d5159edbca3dc: std::cell::RefCell::new(None), __nm_ca4031d6280991d54: std::cell::RefCell::new(None), __nm_ca9fda66cd665eaa2: std::cell::RefCell::new(None), __nm_cbb0a8aa7379e001d: std::cell::RefCell::new(None), __nm_cbc40585e8246c5b5: std::cell::RefCell::new(None), __nm_ccfc0a74771f0e8eb: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_t0ab7e99f85fffc71: std::cell::RefCell::new(None), __nm_t28c996166ebda0a9: std::cell::RefCell::new(None), __nm_t3443643f98558050: std::cell::RefCell::new(None), __nm_t34ec40d5596e4cca: std::cell::RefCell::new(None), __nm_t37ff06bfdfdc9b43: std::cell::RefCell::new(None), __nm_t3bc41e5e703883eb: std::cell::RefCell::new(None), __nm_t48ce91d1cc303714: std::cell::RefCell::new(None), __nm_t49099cb04d19a031: std::cell::RefCell::new(None), __nm_t55a796e6e2a74813: std::cell::RefCell::new(None), __nm_t65e27d27df0983a1: std::cell::RefCell::new(None), __nm_t76b9b9e6c9f963ec: std::cell::RefCell::new(None), __nm_t77413b11a83af426: std::cell::RefCell::new(None), __nm_t845cbaf71d78daef: std::cell::RefCell::new(None), __nm_t8d0ddf9c9fee418c: std::cell::RefCell::new(None), __nm_t96edf8b66b5ed670: std::cell::RefCell::new(None), __nm_ta275af5eea1b9e1e: std::cell::RefCell::new(None), __nm_tad4f21a841a08fa1: std::cell::RefCell::new(None), __nm_tb4fa2cc3b3605c12: std::cell::RefCell::new(None), __nm_td11d891040c0dcfc: std::cell::RefCell::new(None), __nm_te8800e4c78fe295d: std::cell::RefCell::new(None), __nm_te95850d222b07583: std::cell::RefCell::new(None), __nm_te9e0780b014284be: std::cell::RefCell::new(None), __nm_tf10f56694a0b739d: std::cell::RefCell::new(None), k_strata_kernel_expr_Scopes_follow_1bc7a87a_u_ked413161: std::cell::RefCell::new(None), k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_u_k2de36b92: std::cell::RefCell::new(None), k_strata_kernel_expr_TypeEnv_follow_98027282_u_ke7908c74: std::cell::RefCell::new(None), k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k1a7cee56: std::cell::RefCell::new(None), k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab: std::cell::RefCell::new(None), k_strata_kernel_expr_attribute_c35d369f_u_k6dcdca7a: std::cell::RefCell::new(None), k_strata_kernel_rules_Lookup_by_field_d16e860c_u_k087bf1fe: std::cell::RefCell::new(None), k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1: std::cell::RefCell::new(None), k_strata_kernel_rules_authorize_needing_68404312_u_k3194a195: std::cell::RefCell::new(None), k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b: std::cell::RefCell::new(None), k_strata_kernel_rules_insufficient_f1fa08ec_k28925ec0: std::cell::RefCell::new(None), k_strata_kernel_rules_role_capabilities_72752e36_u_k07bb6011: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c053eefea213274eb() -> Tstrata_types_Value { __NM_KS.with(|k| __nm_kget(&k.__nm_c053eefea213274eb, || Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }
#[inline]
fn __nm_c0d1130738e181488() -> Tstrata_types_Shape { __NM_KS.with(|k| __nm_kget(&k.__nm_c0d1130738e181488, || Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) })) }
#[inline]
fn __nm_c12b78aca4344a45f() -> Tstd_Option_c822ccc5 { __NM_KS.with(|k| __nm_kget(&k.__nm_c12b78aca4344a45f, || Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) })) }
#[inline]
fn __nm_c1cb97e7aea4839a7() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.__nm_c1cb97e7aea4839a7, || Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) })) }
#[inline]
fn __nm_c36c1606ce0a834a8() -> Tstrata_types_Shape { __NM_KS.with(|k| __nm_kget(&k.__nm_c36c1606ce0a834a8, || Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C5) })) }
#[inline]
fn __nm_c3be3d1401b04b4c7() -> Tstd_Option_7c596d00 { __NM_KS.with(|k| __nm_kget(&k.__nm_c3be3d1401b04b4c7, || Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) })) }
#[inline]
fn __nm_c3c38e3731f53ecd3() -> Tstrata_types_Shape { __NM_KS.with(|k| __nm_kget(&k.__nm_c3c38e3731f53ecd3, || Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) })) }
#[inline]
fn __nm_c40fe626116957586() -> Tstd_Option_0e9265c3 { __NM_KS.with(|k| __nm_kget(&k.__nm_c40fe626116957586, || Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) })) }
#[inline]
fn __nm_c47e228dc861c67ea() -> Tstd_Option_be7687be { __NM_KS.with(|k| __nm_kget(&k.__nm_c47e228dc861c67ea, || Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) })) }
#[inline]
fn __nm_c565af3e4c61071da() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c565af3e4c61071da, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) })) }
#[inline]
fn __nm_c748d5846b8237367() -> Tstd_Option_af2ab5ca { __NM_KS.with(|k| __nm_kget(&k.__nm_c748d5846b8237367, || Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) })) }
#[inline]
fn __nm_c7541c5d03b436176() -> Tstd_Option_d7d56b19 { __NM_KS.with(|k| __nm_kget(&k.__nm_c7541c5d03b436176, || Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) })) }
#[inline]
fn __nm_c849d5159edbca3dc() -> Tstrata_types_Shape { __NM_KS.with(|k| __nm_kget(&k.__nm_c849d5159edbca3dc, || Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) })) }
#[inline]
fn __nm_ca4031d6280991d54() -> Tstrata_types_Shape { __NM_KS.with(|k| __nm_kget(&k.__nm_ca4031d6280991d54, || Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) })) }
#[inline]
fn __nm_ca9fda66cd665eaa2() -> Tstrata_types_Shape { __NM_KS.with(|k| __nm_kget(&k.__nm_ca9fda66cd665eaa2, || Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) })) }
#[inline]
fn __nm_cbb0a8aa7379e001d() -> Tstd_Option_59b01493 { __NM_KS.with(|k| __nm_kget(&k.__nm_cbb0a8aa7379e001d, || Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C0) })) }
#[inline]
fn __nm_cbc40585e8246c5b5() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cbc40585e8246c5b5, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) })) }
#[inline]
fn __nm_ccfc0a74771f0e8eb() -> Tstrata_types_Resource { __NM_KS.with(|k| __nm_kget(&k.__nm_ccfc0a74771f0e8eb, || Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C1) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_t0ab7e99f85fffc71() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0ab7e99f85fffc71, || Arc::new(String::from("unknown attribute ")))) }
#[inline]
fn __nm_t28c996166ebda0a9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t28c996166ebda0a9, || Arc::new(String::from("unknown object type ")))) }
#[inline]
fn __nm_t3443643f98558050() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3443643f98558050, || Arc::new(String::from("policy:")))) }
#[inline]
fn __nm_t34ec40d5596e4cca() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t34ec40d5596e4cca, || Arc::new(String::from("no policy grants ")))) }
#[inline]
fn __nm_t37ff06bfdfdc9b43() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t37ff06bfdfdc9b43, || Arc::new(String::from(" is ")))) }
#[inline]
fn __nm_t3bc41e5e703883eb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3bc41e5e703883eb, || Arc::new(String::from("policy:builtin_owner")))) }
#[inline]
fn __nm_t48ce91d1cc303714() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t48ce91d1cc303714, || Arc::new(String::from(" on ")))) }
#[inline]
fn __nm_t49099cb04d19a031() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t49099cb04d19a031, || Arc::new(String::from("permission:role")))) }
#[inline]
fn __nm_t55a796e6e2a74813() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t55a796e6e2a74813, || Arc::new(String::from("the snapshot does not cover ")))) }
#[inline]
fn __nm_t65e27d27df0983a1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t65e27d27df0983a1, || Arc::new(String::from("unknown field ")))) }
#[inline]
fn __nm_t76b9b9e6c9f963ec() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t76b9b9e6c9f963ec, || Arc::new(String::from("scope:")))) }
#[inline]
fn __nm_t77413b11a83af426() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t77413b11a83af426, || Arc::new(String::from("null")))) }
#[inline]
fn __nm_t845cbaf71d78daef() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t845cbaf71d78daef, || Arc::new(String::from(": ")))) }
#[inline]
fn __nm_t8d0ddf9c9fee418c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8d0ddf9c9fee418c, || Arc::new(String::from(" where ")))) }
#[inline]
fn __nm_t96edf8b66b5ed670() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t96edf8b66b5ed670, || Arc::new(String::from("ancestor_of: the references through ")))) }
#[inline]
fn __nm_ta275af5eea1b9e1e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta275af5eea1b9e1e, || Arc::new(String::from("ancestor_of: the walk is longer than ")))) }
#[inline]
fn __nm_tad4f21a841a08fa1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tad4f21a841a08fa1, || Arc::new(String::from(":scoped:")))) }
#[inline]
fn __nm_tb4fa2cc3b3605c12() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb4fa2cc3b3605c12, || Arc::new(String::from("false")))) }
#[inline]
fn __nm_td11d891040c0dcfc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td11d891040c0dcfc, || Arc::new(String::from("policy:none")))) }
#[inline]
fn __nm_te8800e4c78fe295d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te8800e4c78fe295d, || Arc::new(String::from(" and ")))) }
#[inline]
fn __nm_te95850d222b07583() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te95850d222b07583, || Arc::new(String::from("ancestor_of: ")))) }
#[inline]
fn __nm_te9e0780b014284be() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te9e0780b014284be, || Arc::new(String::from("coverage")))) }
#[inline]
fn __nm_tf10f56694a0b739d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf10f56694a0b739d, || Arc::new(String::from("permission:scoped:")))) }

