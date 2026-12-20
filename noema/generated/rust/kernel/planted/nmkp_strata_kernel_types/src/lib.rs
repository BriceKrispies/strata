#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_set::*;
use nmkp_strata_types_1::*;

pub fn k_strata_kernel_types_FieldType_admits_1f78a871(mut a0: Tstrata_types_FieldType) -> Arc<dyn Fn(Tstrata_types_Value) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_types_FieldType_admits_1f78a871_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
}

pub fn k_strata_kernel_types_FieldType_admits_1f78a871_l_0(mut cp_1: Tstrata_types_FieldType, mut a0: Tstrata_types_Value) -> u8 {
let mut v_2: u8 = 0u8;
let mut v_3: i64 = 0i64;
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: i64 = 0i64;
let mut v_6: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_7: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_8: u8 = 0u8;
let mut v_9: u8 = 0u8;
let mut v_10: i64 = 0i64;
let mut v_11: Arc<String> = Arc::new(String::new());
let mut v_12: i64 = 0i64;
let mut v_13: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_14: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_15: u8 = 0u8;
let mut v_16: u8 = 0u8;
let mut v_17: i64 = 0i64;
let mut v_18: Arc<String> = Arc::new(String::new());
let mut v_19: i64 = 0i64;
let mut v_20: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_21: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_22: u8 = 0u8;
let mut v_23: u8 = 0u8;
let mut v_24: i64 = 0i64;
let mut v_25: Arc<String> = Arc::new(String::new());
let mut v_26: i64 = 0i64;
let mut v_27: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_28: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_29: u8 = 0u8;
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_32: u8 = 0u8;
let mut v_33: i64 = 0i64;
let mut v_34: Arc<String> = Arc::new(String::new());
let mut v_35: i64 = 0i64;
let mut v_36: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_37: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_38: u8 = 0u8;
let mut v_39: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_40: u8 = 0u8;
let mut v_41: i64 = 0i64;
let mut v_42: Arc<String> = Arc::new(String::new());
let mut v_43: i64 = 0i64;
let mut v_44: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_45: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_46: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut r_47: u8 = 0u8;
let mut v_48: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_49: u64 = 0u64;
let mut v_50: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut v_51: u8 = 0u8;
let mut v_52: i64 = 0i64;
let mut v_53: Arc<String> = Arc::new(String::new());
let mut v_54: i64 = 0i64;
let mut v_55: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_56: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_57: u8 = 0u8;
let mut v_58: u8 = 0u8;
let mut v_59: i64 = 0i64;
let mut v_60: Arc<String> = Arc::new(String::new());
let mut v_61: i64 = 0i64;
let mut v_62: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_63: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_64: u8 = 0u8;
let mut r_65: u8 = 0u8;
{ let __nm_s = cp_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_2 = __f0;
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_3 = __f0;
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_4 = __f0;
r_8 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_5 = __f0;
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_6 = __f0;
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_7 = __f0;
r_8 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_65 = r_8;
}
__nm_Tstrata_types_FieldType::C1 => {
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_15 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_9 = __f0;
r_15 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_10 = __f0;
r_15 = 1u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_11 = __f0;
r_15 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_12 = __f0;
r_15 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_13 = __f0;
r_15 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_14 = __f0;
r_15 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_65 = r_15;
}
__nm_Tstrata_types_FieldType::C2 => {
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_22 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_16 = __f0;
r_22 = 1u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_17 = __f0;
r_22 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_18 = __f0;
r_22 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_19 = __f0;
r_22 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_20 = __f0;
r_22 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_21 = __f0;
r_22 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_65 = r_22;
}
__nm_Tstrata_types_FieldType::C3 => {
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_29 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_23 = __f0;
r_29 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_24 = __f0;
r_29 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_25 = __f0;
r_29 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_26 = __f0;
r_29 = 1u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_27 = __f0;
r_29 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_28 = __f0;
r_29 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_65 = r_29;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_30 = __f0;
v_31 = __f1;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_38 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_32 = __f0;
r_38 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_33 = __f0;
r_38 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_34 = __f0;
r_38 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_35 = __f0;
r_38 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_36 = __f0;
r_38 = 1u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_37 = __f0;
r_38 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_65 = r_38;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_39 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_40 = __f0;
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_41 = __f0;
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_42 = __f0;
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_43 = __f0;
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_44 = __f0;
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_45 = __f0;
t_46 = k_strata_kernel_types_FieldType_admits_1f78a871(v_39);
r_47 = k_std_array_all_5c74c297_u(t_46, v_45);
}
_ => {
__nm_trap();
}
}
}
r_65 = r_47;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_48 = __f0;
v_49 = __f1;
v_50 = __f2;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_57 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_51 = __f0;
r_57 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_52 = __f0;
r_57 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_53 = __f0;
r_57 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_54 = __f0;
r_57 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_55 = __f0;
r_57 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_56 = __f0;
r_57 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_65 = r_57;
}
__nm_Tstrata_types_FieldType::C7 => {
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_64 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_58 = __f0;
r_64 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_59 = __f0;
r_64 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_60 = __f0;
r_64 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_61 = __f0;
r_64 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_62 = __f0;
r_64 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_63 = __f0;
r_64 = 0u8;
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
return r_65;
}

pub fn k_strata_kernel_types_FieldType_admits_1f78a871_u(mut a0: Tstrata_types_FieldType, mut a1: Tstrata_types_Value) -> u8 {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
let mut v_7: u8 = 0u8;
let mut v_8: i64 = 0i64;
let mut v_9: Arc<String> = Arc::new(String::new());
let mut v_10: i64 = 0i64;
let mut v_11: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_12: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
let mut v_14: u8 = 0u8;
let mut v_15: i64 = 0i64;
let mut v_16: Arc<String> = Arc::new(String::new());
let mut v_17: i64 = 0i64;
let mut v_18: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_19: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_20: u8 = 0u8;
let mut v_21: u8 = 0u8;
let mut v_22: i64 = 0i64;
let mut v_23: Arc<String> = Arc::new(String::new());
let mut v_24: i64 = 0i64;
let mut v_25: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_26: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_27: u8 = 0u8;
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_30: u8 = 0u8;
let mut v_31: i64 = 0i64;
let mut v_32: Arc<String> = Arc::new(String::new());
let mut v_33: i64 = 0i64;
let mut v_34: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_35: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_36: u8 = 0u8;
let mut v_37: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_38: u8 = 0u8;
let mut v_39: i64 = 0i64;
let mut v_40: Arc<String> = Arc::new(String::new());
let mut v_41: i64 = 0i64;
let mut v_42: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_43: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_44: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut r_45: u8 = 0u8;
let mut v_46: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_47: u64 = 0u64;
let mut v_48: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut v_49: u8 = 0u8;
let mut v_50: i64 = 0i64;
let mut v_51: Arc<String> = Arc::new(String::new());
let mut v_52: i64 = 0i64;
let mut v_53: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_54: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_55: u8 = 0u8;
let mut v_56: u8 = 0u8;
let mut v_57: i64 = 0i64;
let mut v_58: Arc<String> = Arc::new(String::new());
let mut v_59: i64 = 0i64;
let mut v_60: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_61: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_62: u8 = 0u8;
let mut r_63: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0;
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0;
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0;
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0;
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0;
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_63 = r_6;
}
__nm_Tstrata_types_FieldType::C1 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_13 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_7 = __f0;
r_13 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_8 = __f0;
r_13 = 1u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_9 = __f0;
r_13 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_10 = __f0;
r_13 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_11 = __f0;
r_13 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_12 = __f0;
r_13 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_63 = r_13;
}
__nm_Tstrata_types_FieldType::C2 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_20 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_14 = __f0;
r_20 = 1u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_15 = __f0;
r_20 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_16 = __f0;
r_20 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_17 = __f0;
r_20 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_18 = __f0;
r_20 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_19 = __f0;
r_20 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_63 = r_20;
}
__nm_Tstrata_types_FieldType::C3 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_21 = __f0;
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_22 = __f0;
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_23 = __f0;
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_24 = __f0;
r_27 = 1u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_25 = __f0;
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_26 = __f0;
r_27 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_63 = r_27;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_28 = __f0;
v_29 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_36 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_30 = __f0;
r_36 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_31 = __f0;
r_36 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_32 = __f0;
r_36 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_33 = __f0;
r_36 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_34 = __f0;
r_36 = 1u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_35 = __f0;
r_36 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_63 = r_36;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_37 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_45 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_38 = __f0;
r_45 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_39 = __f0;
r_45 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_40 = __f0;
r_45 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_41 = __f0;
r_45 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_42 = __f0;
r_45 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_43 = __f0;
t_44 = k_strata_kernel_types_FieldType_admits_1f78a871(v_37);
r_45 = k_std_array_all_5c74c297_u(t_44, v_43);
}
_ => {
__nm_trap();
}
}
}
r_63 = r_45;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_46 = __f0;
v_47 = __f1;
v_48 = __f2;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_55 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_49 = __f0;
r_55 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_50 = __f0;
r_55 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_51 = __f0;
r_55 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_52 = __f0;
r_55 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_53 = __f0;
r_55 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_54 = __f0;
r_55 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_63 = r_55;
}
__nm_Tstrata_types_FieldType::C7 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_62 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_56 = __f0;
r_62 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_57 = __f0;
r_62 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_58 = __f0;
r_62 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_59 = __f0;
r_62 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_60 = __f0;
r_62 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_61 = __f0;
r_62 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_63 = r_62;
}
_ => {
__nm_trap();
}
}
}
return r_63;
}

pub fn k_strata_kernel_types_FieldType_name_f8696b0f(mut a0: Tstrata_types_FieldType) -> Arc<String> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut v_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_11: u64 = 0u64;
let mut v_12: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_13: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_13 = k_strata_kernel_types_FieldType_name_f8696b0f_k942769ff();
}
__nm_Tstrata_types_FieldType::C1 => {
r_13 = k_strata_kernel_types_FieldType_name_f8696b0f_kfbbe1d45();
}
__nm_Tstrata_types_FieldType::C2 => {
r_13 = k_strata_kernel_types_FieldType_name_f8696b0f_k2e3ffe37();
}
__nm_Tstrata_types_FieldType::C3 => {
r_13 = k_strata_kernel_types_FieldType_name_f8696b0f_k1b32bf99();
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
t_2 = k_strata_kernel_types_FieldType_name_f8696b0f_k35be24f6();
t_3 = __nm_cat(t_2, &*{v_0.f_0});
t_4 = k_strata_kernel_types_FieldType_name_f8696b0f_k7ad8b0f9();
r_13 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_types_FieldType_name_f8696b0f_kc65013c7();
t_7 = k_strata_kernel_types_FieldType_name_f8696b0f(v_5);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_types_FieldType_name_f8696b0f_k7ad8b0f9();
r_13 = __nm_cat(t_8, &*{t_9});
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
r_13 = k_strata_kernel_types_FieldType_name_f8696b0f_kbb8638fb();
}
__nm_Tstrata_types_FieldType::C7 => {
r_13 = k_strata_kernel_types_FieldType_name_f8696b0f_k78ea24f7();
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

fn k_strata_kernel_types_FieldType_name_f8696b0f_k1b32bf99__nm_init() -> Arc<String> {
return Arc::new(String::from("timestamp"));
}

pub fn k_strata_kernel_types_FieldType_name_f8696b0f_k1b32bf99() -> Arc<String> { __nm_konst(8580055781385786611u64, "k_strata_kernel_types_FieldType_name_f8696b0f_k1b32bf99", k_strata_kernel_types_FieldType_name_f8696b0f_k1b32bf99__nm_init) }

fn k_strata_kernel_types_FieldType_name_f8696b0f_k2e3ffe37__nm_init() -> Arc<String> {
return Arc::new(String::from("bool"));
}

pub fn k_strata_kernel_types_FieldType_name_f8696b0f_k2e3ffe37() -> Arc<String> { __nm_konst(516916586511926109u64, "k_strata_kernel_types_FieldType_name_f8696b0f_k2e3ffe37", k_strata_kernel_types_FieldType_name_f8696b0f_k2e3ffe37__nm_init) }

fn k_strata_kernel_types_FieldType_name_f8696b0f_k35be24f6__nm_init() -> Arc<String> {
return Arc::new(String::from("reference<"));
}

pub fn k_strata_kernel_types_FieldType_name_f8696b0f_k35be24f6() -> Arc<String> { __nm_konst(1222537891462108432u64, "k_strata_kernel_types_FieldType_name_f8696b0f_k35be24f6", k_strata_kernel_types_FieldType_name_f8696b0f_k35be24f6__nm_init) }

fn k_strata_kernel_types_FieldType_name_f8696b0f_k78ea24f7__nm_init() -> Arc<String> {
return Arc::new(String::from("language"));
}

pub fn k_strata_kernel_types_FieldType_name_f8696b0f_k78ea24f7() -> Arc<String> { __nm_konst(12030091664184831880u64, "k_strata_kernel_types_FieldType_name_f8696b0f_k78ea24f7", k_strata_kernel_types_FieldType_name_f8696b0f_k78ea24f7__nm_init) }

fn k_strata_kernel_types_FieldType_name_f8696b0f_k7ad8b0f9__nm_init() -> Arc<String> {
return Arc::new(String::from(">"));
}

pub fn k_strata_kernel_types_FieldType_name_f8696b0f_k7ad8b0f9() -> Arc<String> { __nm_konst(12531168336041697902u64, "k_strata_kernel_types_FieldType_name_f8696b0f_k7ad8b0f9", k_strata_kernel_types_FieldType_name_f8696b0f_k7ad8b0f9__nm_init) }

fn k_strata_kernel_types_FieldType_name_f8696b0f_k942769ff__nm_init() -> Arc<String> {
return Arc::new(String::from("string"));
}

pub fn k_strata_kernel_types_FieldType_name_f8696b0f_k942769ff() -> Arc<String> { __nm_konst(1757532902993230451u64, "k_strata_kernel_types_FieldType_name_f8696b0f_k942769ff", k_strata_kernel_types_FieldType_name_f8696b0f_k942769ff__nm_init) }

fn k_strata_kernel_types_FieldType_name_f8696b0f_kbb8638fb__nm_init() -> Arc<String> {
return Arc::new(String::from("file"));
}

pub fn k_strata_kernel_types_FieldType_name_f8696b0f_kbb8638fb() -> Arc<String> { __nm_konst(18399806578910294055u64, "k_strata_kernel_types_FieldType_name_f8696b0f_kbb8638fb", k_strata_kernel_types_FieldType_name_f8696b0f_kbb8638fb__nm_init) }

fn k_strata_kernel_types_FieldType_name_f8696b0f_kc65013c7__nm_init() -> Arc<String> {
return Arc::new(String::from("list<"));
}

pub fn k_strata_kernel_types_FieldType_name_f8696b0f_kc65013c7() -> Arc<String> { __nm_konst(4593302482446132599u64, "k_strata_kernel_types_FieldType_name_f8696b0f_kc65013c7", k_strata_kernel_types_FieldType_name_f8696b0f_kc65013c7__nm_init) }

fn k_strata_kernel_types_FieldType_name_f8696b0f_kfbbe1d45__nm_init() -> Arc<String> {
return Arc::new(String::from("int"));
}

pub fn k_strata_kernel_types_FieldType_name_f8696b0f_kfbbe1d45() -> Arc<String> { __nm_konst(16073577561540071744u64, "k_strata_kernel_types_FieldType_name_f8696b0f_kfbbe1d45", k_strata_kernel_types_FieldType_name_f8696b0f_kfbbe1d45__nm_init) }

pub fn k_strata_kernel_types_FieldType_ref_target_01044950(mut a0: Tstrata_types_FieldType) -> Tstd_Option_7c596d00 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_2: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut v_3: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_6: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut v_7: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_9: u64 = 0u64;
let mut v_10: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_11: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_13: u64 = 0u64;
let mut v_14: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_15: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_15 = k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc();
}
__nm_Tstrata_types_FieldType::C1 => {
r_15 = k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc();
}
__nm_Tstrata_types_FieldType::C2 => {
r_15 = k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc();
}
__nm_Tstrata_types_FieldType::C3 => {
r_15 = k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc();
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
t_2 = Tstd_Tuple3_80823475 { f_0: v_0, f_1: v_1, f_2: 0u8 };
r_15 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C1(t_2)) };
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_3 = __f0;
{ let __nm_s = v_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_11 = k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc();
}
__nm_Tstrata_types_FieldType::C1 => {
r_11 = k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc();
}
__nm_Tstrata_types_FieldType::C2 => {
r_11 = k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc();
}
__nm_Tstrata_types_FieldType::C3 => {
r_11 = k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc();
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_4 = __f0;
v_5 = __f1;
t_6 = Tstd_Tuple3_80823475 { f_0: v_4, f_1: v_5, f_2: 1u8 };
r_11 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C1(t_6)) };
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_7 = __f0;
r_11 = k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc();
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_8 = __f0;
v_9 = __f1;
v_10 = __f2;
r_11 = k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc();
}
__nm_Tstrata_types_FieldType::C7 => {
r_11 = k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc();
}
_ => {
__nm_trap();
}
}
}
r_15 = r_11;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_12 = __f0;
v_13 = __f1;
v_14 = __f2;
r_15 = k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc();
}
__nm_Tstrata_types_FieldType::C7 => {
r_15 = k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc();
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

fn k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc__nm_init() -> Tstd_Option_7c596d00 {
return Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}

pub fn k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc() -> Tstd_Option_7c596d00 { __nm_konst(6188449479410163416u64, "k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc", k_strata_kernel_types_FieldType_ref_target_01044950_k217796dc__nm_init) }

pub fn k_strata_kernel_types_Value_as_str_0cf6370d(mut a0: Tstrata_types_Value) -> Tstd_Option_ac72a09a {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_6 = k_strata_kernel_types_Value_as_str_0cf6370d_k9acdd5f4();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
r_6 = k_strata_kernel_types_Value_as_str_0cf6370d_k9acdd5f4();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0;
r_6 = k_strata_kernel_types_Value_as_str_0cf6370d_k9acdd5f4();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0;
r_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_2)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0;
r_6 = k_strata_kernel_types_Value_as_str_0cf6370d_k9acdd5f4();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0;
r_6 = k_strata_kernel_types_Value_as_str_0cf6370d_k9acdd5f4();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0;
r_6 = k_strata_kernel_types_Value_as_str_0cf6370d_k9acdd5f4();
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

fn k_strata_kernel_types_Value_as_str_0cf6370d_k9acdd5f4__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_types_Value_as_str_0cf6370d_k9acdd5f4() -> Tstd_Option_ac72a09a { __nm_konst(7415651297008379612u64, "k_strata_kernel_types_Value_as_str_0cf6370d_k9acdd5f4", k_strata_kernel_types_Value_as_str_0cf6370d_k9acdd5f4__nm_init) }

pub fn k_strata_kernel_types_Value_is_null_1f043704(mut a0: Tstrata_types_Value) -> u8 {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0;
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0;
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0;
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0;
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0;
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_types_Value_kind_9a8444fc(mut a0: Tstrata_types_Value) -> Arc<String> {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_6 = k_strata_kernel_types_Value_kind_9a8444fc_k9a8a4d45();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
r_6 = k_strata_kernel_types_Value_kind_9a8444fc_keec49daf();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0;
r_6 = k_strata_kernel_types_Value_kind_9a8444fc_k1a0ae09f();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0;
r_6 = k_strata_kernel_types_Value_kind_9a8444fc_k4938b627();
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0;
r_6 = k_strata_kernel_types_Value_kind_9a8444fc_kb3243fa0();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0;
r_6 = k_strata_kernel_types_Value_kind_9a8444fc_kf08c7894();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0;
r_6 = k_strata_kernel_types_Value_kind_9a8444fc_k7487580d();
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

fn k_strata_kernel_types_Value_kind_9a8444fc_k1a0ae09f__nm_init() -> Arc<String> {
return Arc::new(String::from("int"));
}

pub fn k_strata_kernel_types_Value_kind_9a8444fc_k1a0ae09f() -> Arc<String> { __nm_konst(9056736033346919102u64, "k_strata_kernel_types_Value_kind_9a8444fc_k1a0ae09f", k_strata_kernel_types_Value_kind_9a8444fc_k1a0ae09f__nm_init) }

fn k_strata_kernel_types_Value_kind_9a8444fc_k4938b627__nm_init() -> Arc<String> {
return Arc::new(String::from("string"));
}

pub fn k_strata_kernel_types_Value_kind_9a8444fc_k4938b627() -> Arc<String> { __nm_konst(15372935904513394628u64, "k_strata_kernel_types_Value_kind_9a8444fc_k4938b627", k_strata_kernel_types_Value_kind_9a8444fc_k4938b627__nm_init) }

fn k_strata_kernel_types_Value_kind_9a8444fc_k7487580d__nm_init() -> Arc<String> {
return Arc::new(String::from("list"));
}

pub fn k_strata_kernel_types_Value_kind_9a8444fc_k7487580d() -> Arc<String> { __nm_konst(14940654123102793563u64, "k_strata_kernel_types_Value_kind_9a8444fc_k7487580d", k_strata_kernel_types_Value_kind_9a8444fc_k7487580d__nm_init) }

fn k_strata_kernel_types_Value_kind_9a8444fc_k9a8a4d45__nm_init() -> Arc<String> {
return Arc::new(String::from("null"));
}

pub fn k_strata_kernel_types_Value_kind_9a8444fc_k9a8a4d45() -> Arc<String> { __nm_konst(16514453169629394355u64, "k_strata_kernel_types_Value_kind_9a8444fc_k9a8a4d45", k_strata_kernel_types_Value_kind_9a8444fc_k9a8a4d45__nm_init) }

fn k_strata_kernel_types_Value_kind_9a8444fc_kb3243fa0__nm_init() -> Arc<String> {
return Arc::new(String::from("timestamp"));
}

pub fn k_strata_kernel_types_Value_kind_9a8444fc_kb3243fa0() -> Arc<String> { __nm_konst(17960929900154208082u64, "k_strata_kernel_types_Value_kind_9a8444fc_kb3243fa0", k_strata_kernel_types_Value_kind_9a8444fc_kb3243fa0__nm_init) }

fn k_strata_kernel_types_Value_kind_9a8444fc_keec49daf__nm_init() -> Arc<String> {
return Arc::new(String::from("bool"));
}

pub fn k_strata_kernel_types_Value_kind_9a8444fc_keec49daf() -> Arc<String> { __nm_konst(2859775232710324690u64, "k_strata_kernel_types_Value_kind_9a8444fc_keec49daf", k_strata_kernel_types_Value_kind_9a8444fc_keec49daf__nm_init) }

fn k_strata_kernel_types_Value_kind_9a8444fc_kf08c7894__nm_init() -> Arc<String> {
return Arc::new(String::from("reference"));
}

pub fn k_strata_kernel_types_Value_kind_9a8444fc_kf08c7894() -> Arc<String> { __nm_konst(4636924539079014102u64, "k_strata_kernel_types_Value_kind_9a8444fc_kf08c7894", k_strata_kernel_types_Value_kind_9a8444fc_kf08c7894__nm_init) }

pub fn k_strata_kernel_types_owner_role_01c29659(mut a0: u8) -> Tstrata_types_RoleId {
return k_strata_kernel_types_owner_role_01c29659_k5d714dac();
}

fn k_strata_kernel_types_owner_role_01c29659_k5d714dac__nm_init() -> Tstrata_types_RoleId {
return Tstrata_types_RoleId { f_0: Arc::new(String::from("owner")) };
}

pub fn k_strata_kernel_types_owner_role_01c29659_k5d714dac() -> Tstrata_types_RoleId { __nm_konst(8040875216784251679u64, "k_strata_kernel_types_owner_role_01c29659_k5d714dac", k_strata_kernel_types_owner_role_01c29659_k5d714dac__nm_init) }

pub fn k_strata_kernel_types_public_role_c2db6245(mut a0: u8) -> Tstrata_types_RoleId {
return k_strata_kernel_types_public_role_c2db6245_k610d61a8();
}

fn k_strata_kernel_types_public_role_c2db6245_k610d61a8__nm_init() -> Tstrata_types_RoleId {
return Tstrata_types_RoleId { f_0: Arc::new(String::from("public")) };
}

pub fn k_strata_kernel_types_public_role_c2db6245_k610d61a8() -> Tstrata_types_RoleId { __nm_konst(8851235686654348084u64, "k_strata_kernel_types_public_role_c2db6245_k610d61a8", k_strata_kernel_types_public_role_c2db6245_k610d61a8__nm_init) }

pub fn k_strata_kernel_types_refs_in_8ba8161a(mut a0: Tstrata_types_Value) -> Arc<Vec<Tstrata_types_RecordId>> {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_6: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut r_14: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_14 = k_strata_kernel_types_refs_in_8ba8161a_k86566858();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
r_14 = k_strata_kernel_types_refs_in_8ba8161a_k86566858();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0;
r_14 = k_strata_kernel_types_refs_in_8ba8161a_k86566858();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0;
r_14 = k_strata_kernel_types_refs_in_8ba8161a_k86566858();
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0;
r_14 = k_strata_kernel_types_refs_in_8ba8161a_k86566858();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0;
t_5 = k_strata_kernel_types_refs_in_8ba8161a_k86566858();
r_14 = { let mut __t = t_5; let __v = v_4; __nm_push("strata.kernel.types.refs_in", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_6 = __f0;
t_7 = k_strata_kernel_types_refs_in_8ba8161a_k86566858();
t_8 = t_7;
t_10 = 0u64;
t_11 = (v_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.types.refs_in");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = v_6[__nm_ix(t_10)].clone();
t_13 = k_strata_kernel_types_refs_in_8ba8161a(t_9);
t_8 = k_std_array_concat_e58aa8c5_u(t_8, t_13);
t_10 = (t_10).wrapping_add(1u64);
}
r_14 = t_8;
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

fn k_strata_kernel_types_refs_in_8ba8161a_k86566858__nm_init() -> Arc<Vec<Tstrata_types_RecordId>> {
return Arc::new(Vec::<Tstrata_types_RecordId>::new());
}

pub fn k_strata_kernel_types_refs_in_8ba8161a_k86566858() -> Arc<Vec<Tstrata_types_RecordId>> { __nm_konst(9558809984703115192u64, "k_strata_kernel_types_refs_in_8ba8161a_k86566858", k_strata_kernel_types_refs_in_8ba8161a_k86566858__nm_init) }

