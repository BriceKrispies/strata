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
use nmk_strata_types_3::*;

pub fn k_strata_kernel_types_FieldType_admits_1f78a871(mut a0: Tstrata_types_FieldType) -> Arc<dyn Fn(Tstrata_types_Value) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_types_FieldType_admits_1f78a871_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
}

pub fn k_strata_kernel_types_FieldType_admits_1f78a871_l_0(mut cp_1: Tstrata_types_FieldType, mut a0: Tstrata_types_Value) -> u8 {
let mut v_2: u8 = 0u8;
let mut v_3: i64 = 0i64;
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: i64 = 0i64;
let mut v_6: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_7: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_8: u8 = 0u8;
let mut v_9: u8 = 0u8;
let mut v_10: i64 = 0i64;
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut v_12: i64 = 0i64;
let mut v_13: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_14: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_15: u8 = 0u8;
let mut v_16: u8 = 0u8;
let mut v_17: i64 = 0i64;
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: i64 = 0i64;
let mut v_20: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_21: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_22: u8 = 0u8;
let mut v_23: u8 = 0u8;
let mut v_24: i64 = 0i64;
let mut v_25: Arc<str> = Arc::<str>::from("");
let mut v_26: i64 = 0i64;
let mut v_27: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_28: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_29: u8 = 0u8;
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_32: u8 = 0u8;
let mut v_33: i64 = 0i64;
let mut v_34: Arc<str> = Arc::<str>::from("");
let mut v_35: i64 = 0i64;
let mut v_36: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_37: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_38: u8 = 0u8;
let mut v_39: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_40: u8 = 0u8;
let mut v_41: i64 = 0i64;
let mut v_42: Arc<str> = Arc::<str>::from("");
let mut v_43: i64 = 0i64;
let mut v_44: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_45: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_46: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut r_47: u8 = 0u8;
let mut v_48: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_49: u64 = 0u64;
let mut v_50: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut v_51: u8 = 0u8;
let mut v_52: i64 = 0i64;
let mut v_53: Arc<str> = Arc::<str>::from("");
let mut v_54: i64 = 0i64;
let mut v_55: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_56: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_57: u8 = 0u8;
let mut v_58: u8 = 0u8;
let mut v_59: i64 = 0i64;
let mut v_60: Arc<str> = Arc::<str>::from("");
let mut v_61: i64 = 0i64;
let mut v_62: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_63: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_64: u8 = 0u8;
let mut r_65: u8 = 0u8;
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_2 = __f0.clone();
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_3 = __f0.clone();
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_4 = __f0.clone();
r_8 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_5 = __f0.clone();
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_6 = __f0.clone();
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_7 = __f0.clone();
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
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_15 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_9 = __f0.clone();
r_15 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_10 = __f0.clone();
r_15 = 1u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_11 = __f0.clone();
r_15 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_12 = __f0.clone();
r_15 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_13 = __f0.clone();
r_15 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_14 = __f0.clone();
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
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_22 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_16 = __f0.clone();
r_22 = 1u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_17 = __f0.clone();
r_22 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_18 = __f0.clone();
r_22 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_19 = __f0.clone();
r_22 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_20 = __f0.clone();
r_22 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_21 = __f0.clone();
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
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_29 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_23 = __f0.clone();
r_29 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_24 = __f0.clone();
r_29 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_25 = __f0.clone();
r_29 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_26 = __f0.clone();
r_29 = 1u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_27 = __f0.clone();
r_29 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_28 = __f0.clone();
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
v_30 = __f0.clone();
v_31 = __f1.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_38 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_32 = __f0.clone();
r_38 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_33 = __f0.clone();
r_38 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_34 = __f0.clone();
r_38 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_35 = __f0.clone();
r_38 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_36 = __f0.clone();
r_38 = 1u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_37 = __f0.clone();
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
v_39 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_40 = __f0.clone();
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_41 = __f0.clone();
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_42 = __f0.clone();
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_43 = __f0.clone();
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_44 = __f0.clone();
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_45 = __f0.clone();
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
v_48 = __f0.clone();
v_49 = __f1.clone();
v_50 = __f2.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_57 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_51 = __f0.clone();
r_57 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_52 = __f0.clone();
r_57 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_53 = __f0.clone();
r_57 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_54 = __f0.clone();
r_57 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_55 = __f0.clone();
r_57 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_56 = __f0.clone();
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
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_64 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_58 = __f0.clone();
r_64 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_59 = __f0.clone();
r_64 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_60 = __f0.clone();
r_64 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_61 = __f0.clone();
r_64 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_62 = __f0.clone();
r_64 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_63 = __f0.clone();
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
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
let mut v_7: u8 = 0u8;
let mut v_8: i64 = 0i64;
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: i64 = 0i64;
let mut v_11: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_12: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
let mut v_14: u8 = 0u8;
let mut v_15: i64 = 0i64;
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut v_17: i64 = 0i64;
let mut v_18: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_19: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_20: u8 = 0u8;
let mut v_21: u8 = 0u8;
let mut v_22: i64 = 0i64;
let mut v_23: Arc<str> = Arc::<str>::from("");
let mut v_24: i64 = 0i64;
let mut v_25: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_26: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_27: u8 = 0u8;
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_30: u8 = 0u8;
let mut v_31: i64 = 0i64;
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut v_33: i64 = 0i64;
let mut v_34: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_35: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_36: u8 = 0u8;
let mut v_37: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_38: u8 = 0u8;
let mut v_39: i64 = 0i64;
let mut v_40: Arc<str> = Arc::<str>::from("");
let mut v_41: i64 = 0i64;
let mut v_42: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_43: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_44: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut r_45: u8 = 0u8;
let mut v_46: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_47: u64 = 0u64;
let mut v_48: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut v_49: u8 = 0u8;
let mut v_50: i64 = 0i64;
let mut v_51: Arc<str> = Arc::<str>::from("");
let mut v_52: i64 = 0i64;
let mut v_53: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_54: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_55: u8 = 0u8;
let mut v_56: u8 = 0u8;
let mut v_57: i64 = 0i64;
let mut v_58: Arc<str> = Arc::<str>::from("");
let mut v_59: i64 = 0i64;
let mut v_60: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_61: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_62: u8 = 0u8;
let mut r_63: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_6 = 0u8;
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
r_6 = 1u8;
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
r_63 = r_6;
}
__nm_Tstrata_types_FieldType::C1 => {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_13 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_7 = __f0.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_8 = __f0.clone();
r_13 = 1u8;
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
r_63 = r_13;
}
__nm_Tstrata_types_FieldType::C2 => {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_20 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_14 = __f0.clone();
r_20 = 1u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_15 = __f0.clone();
r_20 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_16 = __f0.clone();
r_20 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_17 = __f0.clone();
r_20 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_18 = __f0.clone();
r_20 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_19 = __f0.clone();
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
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_21 = __f0.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_22 = __f0.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_23 = __f0.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_24 = __f0.clone();
r_27 = 1u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_25 = __f0.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_26 = __f0.clone();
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
v_28 = __f0.clone();
v_29 = __f1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_36 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_30 = __f0.clone();
r_36 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_31 = __f0.clone();
r_36 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_32 = __f0.clone();
r_36 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_33 = __f0.clone();
r_36 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_34 = __f0.clone();
r_36 = 1u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_35 = __f0.clone();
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
v_37 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_45 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_38 = __f0.clone();
r_45 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_39 = __f0.clone();
r_45 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_40 = __f0.clone();
r_45 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_41 = __f0.clone();
r_45 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_42 = __f0.clone();
r_45 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_43 = __f0.clone();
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
v_46 = __f0.clone();
v_47 = __f1.clone();
v_48 = __f2.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_55 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_49 = __f0.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_50 = __f0.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_51 = __f0.clone();
r_55 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_52 = __f0.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_53 = __f0.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_54 = __f0.clone();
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
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_62 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_56 = __f0.clone();
r_62 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_57 = __f0.clone();
r_62 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_58 = __f0.clone();
r_62 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_59 = __f0.clone();
r_62 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_60 = __f0.clone();
r_62 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_61 = __f0.clone();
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

pub fn k_strata_kernel_types_Value_as_str_0cf6370d(mut a0: Tstrata_types_Value) -> Tstd_Option_ac72a09a {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
r_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_2)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0.clone();
r_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0.clone();
r_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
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

pub fn k_strata_kernel_types_refs_in_8ba8161a(mut a0: Tstrata_types_Value) -> Arc<Vec<Tstrata_types_RecordId>> {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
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
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_14 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_14 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_14 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
r_14 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0.clone();
r_14 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0.clone();
t_5 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
r_14 = { let mut __t = t_5; let __v = v_4; __nm_push("strata.kernel.types.refs_in", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_6 = __f0.clone();
t_7 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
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

