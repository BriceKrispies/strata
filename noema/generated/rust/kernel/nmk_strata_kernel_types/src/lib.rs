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

pub fn k_strata_kernel_types_FieldType_name_f8696b0f(mut a0: Tstrata_types_FieldType) -> Arc<str> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_8: u64 = 0u64;
let mut v_9: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_10: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_10 = Arc::<str>::from("string");
}
__nm_Tstrata_types_FieldType::C1 => {
r_10 = Arc::<str>::from("int");
}
__nm_Tstrata_types_FieldType::C2 => {
r_10 = Arc::<str>::from("bool");
}
__nm_Tstrata_types_FieldType::C3 => {
r_10 = Arc::<str>::from("timestamp");
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = v_0.f_0.clone();
t_3 = __nm_cat(&*(Arc::<str>::from("reference<")), &*(t_2));
r_10 = __nm_cat(&*(t_3), &*(Arc::<str>::from(">")));
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_4 = __f0.clone();
t_5 = k_strata_kernel_types_FieldType_name_f8696b0f(v_4);
t_6 = __nm_cat(&*(Arc::<str>::from("list<")), &*(t_5));
r_10 = __nm_cat(&*(t_6), &*(Arc::<str>::from(">")));
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
r_10 = Arc::<str>::from("file");
}
__nm_Tstrata_types_FieldType::C7 => {
r_10 = Arc::<str>::from("language");
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

pub fn k_strata_kernel_types_FieldType_ref_target_01044950(mut a0: Tstrata_types_FieldType) -> Tstd_Option_7c596d00 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_2: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut v_3: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_6: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut v_7: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_9: u64 = 0u64;
let mut v_10: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_11: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_13: u64 = 0u64;
let mut v_14: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_15: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_15 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
__nm_Tstrata_types_FieldType::C1 => {
r_15 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
__nm_Tstrata_types_FieldType::C2 => {
r_15 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
__nm_Tstrata_types_FieldType::C3 => {
r_15 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = Tstd_Tuple3_80823475 { f_0: v_0, f_1: v_1, f_2: 0u8 };
r_15 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C1(t_2)) };
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_3 = __f0.clone();
{ let __nm_s = v_3;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_11 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
__nm_Tstrata_types_FieldType::C1 => {
r_11 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
__nm_Tstrata_types_FieldType::C2 => {
r_11 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
__nm_Tstrata_types_FieldType::C3 => {
r_11 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
t_6 = Tstd_Tuple3_80823475 { f_0: v_4, f_1: v_5, f_2: 1u8 };
r_11 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C1(t_6)) };
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_7 = __f0.clone();
r_11 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
v_10 = __f2.clone();
r_11 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
__nm_Tstrata_types_FieldType::C7 => {
r_11 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
_ => {
__nm_trap();
}
}
}
r_15 = r_11;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
v_14 = __f2.clone();
r_15 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
__nm_Tstrata_types_FieldType::C7 => {
r_15 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

pub fn k_strata_kernel_types_Value_is_null_1f043704(mut a0: Tstrata_types_Value) -> u8 {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0.clone();
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_types_Value_kind_9a8444fc(mut a0: Tstrata_types_Value) -> Arc<str> {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_6 = Arc::<str>::from("null");
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_6 = Arc::<str>::from("bool");
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_6 = Arc::<str>::from("int");
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
r_6 = Arc::<str>::from("string");
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0.clone();
r_6 = Arc::<str>::from("timestamp");
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0.clone();
r_6 = Arc::<str>::from("reference");
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0.clone();
r_6 = Arc::<str>::from("list");
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_types_owner_role_01c29659(mut a0: u8) -> Tstrata_types_RoleId {
return Tstrata_types_RoleId { f_0: Arc::<str>::from("owner") };
}

pub fn k_strata_kernel_types_public_role_c2db6245(mut a0: u8) -> Tstrata_types_RoleId {
return Tstrata_types_RoleId { f_0: Arc::<str>::from("public") };
}

