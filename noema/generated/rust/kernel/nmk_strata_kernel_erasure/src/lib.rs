#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_1f42cbea {
C0,
C1(Tstrata_kernel_erasure_Erased),
}
#[derive(Clone)]
pub struct Tstd_Option_1f42cbea { pub v: Arc<__nm_Tstd_Option_1f42cbea> }

impl Tstd_Option_1f42cbea {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_1f42cbea { v: Arc::new(__nm_Tstd_Option_1f42cbea::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_98a2e51a {
C0,
C1(Tstrata_kernel_erasure_Declared),
}
#[derive(Clone)]
pub struct Tstd_Option_98a2e51a { pub v: Arc<__nm_Tstd_Option_98a2e51a> }

impl Tstd_Option_98a2e51a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_0b3ecc69 {
pub f_0: Tstd_Option_1f42cbea,
pub f_1: Arc<Vec<Arc<str>>>,
}

impl Tstd_Tuple2_0b3ecc69 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_0b3ecc69 { f_0: Tstd_Option_1f42cbea { v: Arc::new(__nm_Tstd_Option_1f42cbea::C0) }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_erasure_Declared {
pub f_0: Tstrata_types_ObjectTypeDef,
pub f_1: Tstd_Set_9f8c6afd,
pub f_2: Tstd_Set_9f8c6afd,
pub f_3: u8,
}

impl Tstrata_kernel_erasure_Declared {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_erasure_Declared { f_0: Tstrata_types_ObjectTypeDef { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstd_Map_32c06dab { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_59763ed2 { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) }, f_5: Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) }, f_6: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_7: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_8: Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) }, f_9: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_10: Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) } }, f_1: Tstd_Set_9f8c6afd { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_9f8c6afd { f_0: Arc::new(Vec::new()) }, f_3: 0u8 } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_erasure_Erased {
pub f_0: Tstrata_types_Record,
pub f_1: Tstrata_types_Record,
pub f_2: Arc<Vec<Tstrata_types_FieldId>>,
}

impl Tstrata_kernel_erasure_Erased {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_erasure_Erased { f_0: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } }, f_1: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } }, f_2: Arc::new(Vec::new()) } }
}

pub fn k_strata_kernel_erasure_BATCH_746b2774(mut a0: u8) -> Big {
return Big::S(100i64);
}

pub fn k_strata_kernel_erasure_declared_c3d6dc98(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_kernel_erasure_Declared>> {
let mut t_0: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_10: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_11: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_12: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut t_13: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut t_14: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_19: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_20: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut v_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_22: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_23: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_24: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_25: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_27: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_28: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_29: u8 = 0u8;
let mut v_30: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_31: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_32: u8 = 0u8;
let mut t_33: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_34: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_35: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_36: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_37: u8 = 0u8;
let mut t_38: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_39: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_40: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_41: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_42: u8 = 0u8;
let mut r_43: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut r_44: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut r_45: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut r_46: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut x_47: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut t_48: u8 = 0u8;
let mut t_49: Big = Big::default();
let mut t_50: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_51: Big = Big::default();
let mut t_52: u8 = 0u8;
let mut t_53: Big = Big::default();
let mut t_54: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_55: Big = Big::default();
let mut t_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut t_58: u8 = 0u8;
let mut t_59: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_60: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_61: u8 = 0u8;
let mut t_62: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut r_63: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
t_0 = a0.f_1.clone();
t_1 = k_std_map_values_0e7cc881(t_0);
t_2 = Arc::new(Vec::<Tstrata_kernel_erasure_Declared>::new());
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.erasure.declared");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = t_4.f_2.clone();
t_9 = k_std_map_values_e3472a93(t_8);
t_10 = k_std_set_empty_2e508217();
t_11 = k_std_set_empty_2e508217();
t_12 = Tstd_Tuple3_bf0e2766 { f_0: t_10, f_1: t_11, f_2: 0u8 };
t_13 = t_12;
t_15 = 0u64;
t_16 = (t_9.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.erasure.declared");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = t_9[__nm_ix(t_15)].clone();
t_18 = t_14.f_7.clone();
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_46 = t_13;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_19 = __f0.clone();
t_20 = v_19.f_1.clone();
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_45 = Tstd_Tuple3_bf0e2766 { f_2: 1u8, ..t_13 };
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_21 = __f0.clone();
t_22 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_23 = t_4.f_2.clone();
t_24 = k_std_map_get_57f6cd71_u(t_22, t_23, v_21.clone());
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_25 = t_13.f_0.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_27 = t_13.f_1.clone();
t_28 = k_std_set_insert_7629e770_u(t_26, t_27, v_21);
t_29 = t_13.f_2.clone();
r_44 = Tstd_Tuple3_bf0e2766 { f_0: t_25, f_1: t_28, f_2: t_29 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_30 = __f0.clone();
t_31 = v_30.f_2.clone();
t_32 = k_strata_kernel_erasure_holds_text_e9830d6b(t_31);
if (t_32) != 0 {
t_33 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_34 = t_13.f_0.clone();
t_35 = k_std_set_insert_7629e770_u(t_33, t_34, v_21);
t_36 = t_13.f_1.clone();
t_37 = t_13.f_2.clone();
r_43 = Tstd_Tuple3_bf0e2766 { f_0: t_35, f_1: t_36, f_2: t_37 };
} else {
t_38 = t_13.f_0.clone();
t_39 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_40 = t_13.f_1.clone();
t_41 = k_std_set_insert_7629e770_u(t_39, t_40, v_21);
t_42 = t_13.f_2.clone();
r_43 = Tstd_Tuple3_bf0e2766 { f_0: t_38, f_1: t_41, f_2: t_42 };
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
r_46 = r_45;
}
_ => {
__nm_trap();
}
}
}
t_13 = r_46;
t_15 = (t_15).wrapping_add(1u64);
}
x_47 = t_13;
t_48 = x_47.f_2.clone();
t_49 = Big::S(0i64);
t_50 = x_47.f_0.clone();
t_51 = k_std_set_size_ba4be943(t_50);
t_52 = __nm_blt(t_49, t_51);
t_53 = Big::S(0i64);
t_54 = x_47.f_1.clone();
t_55 = k_std_set_size_ba4be943(t_54);
t_56 = __nm_blt(t_53, t_55);
t_57 = ((t_52) | (t_56));
t_58 = ((t_48) | (t_57));
if (t_58) != 0 {
t_59 = x_47.f_0.clone();
t_60 = x_47.f_1.clone();
t_61 = x_47.f_2.clone();
t_62 = Tstrata_kernel_erasure_Declared { f_0: t_4, f_1: t_59, f_2: t_60, f_3: t_61 };
r_63 = { let mut __t = t_3; let __v = t_62; __nm_push("strata.kernel.erasure.declared", &mut __t, __v); __t };
} else {
r_63 = t_3;
}
t_3 = r_63;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_erasure_empty_of_24871891(mut a0: Tstrata_types_FieldType) -> Tstd_Option_c822ccc5 {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_6: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_10: u64 = 0u64;
let mut v_11: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_13: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::<str>::from(""))) };
r_13 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_0)) };
}
__nm_Tstrata_types_FieldType::C1 => {
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((0u64 as i64))) };
r_13 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_1)) };
}
__nm_Tstrata_types_FieldType::C2 => {
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(0u8)) };
r_13 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_2)) };
}
__nm_Tstrata_types_FieldType::C3 => {
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4((0u64 as i64))) };
r_13 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_3)) };
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_13 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_6 = __f0.clone();
t_7 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_8 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(t_7)) };
r_13 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_8)) };
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
t_12 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::<str>::from(""))) };
r_13 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_12)) };
}
__nm_Tstrata_types_FieldType::C7 => {
r_13 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

pub fn k_strata_kernel_erasure_erase_archived_3fddb9a2(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209>> { k_strata_kernel_erasure_erase_archived_3fddb9a2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209>>>) };
}

pub fn k_strata_kernel_erasure_erase_archived_3fddb9a2_l_0(mut cp_13: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209> { k_strata_kernel_erasure_erase_archived_3fddb9a2_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209>>) };
}

pub fn k_strata_kernel_erasure_erase_archived_3fddb9a2_l_1(mut cp_11: Tstrata_types_ObjectTypeDef, mut cp_12: Tstrata_types_Record, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Option_f8e46209 { k_strata_kernel_erasure_erase_archived_3fddb9a2_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209>) };
}

pub fn k_strata_kernel_erasure_erase_archived_3fddb9a2_l_2(mut cp_3: Tstrata_types_ObjectTypeDef, mut cp_4: Tstrata_types_Record, mut cp_5: Tstrata_types_PrincipalId, mut a0: Tstrata_types_Timestamp) -> Tstd_Option_f8e46209 {
let mut t_6: Tstd_Tuple2_0b3ecc69 = Tstd_Tuple2_0b3ecc69::__nm_zero();
let mut t_7: Tstd_Option_1f42cbea = Tstd_Option_1f42cbea::__nm_zero();
let mut v_8: Tstrata_kernel_erasure_Erased = Tstrata_kernel_erasure_Erased::__nm_zero();
let mut t_9: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_10: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
t_6 = k_strata_kernel_erasure_erase_record_8cf12002_u(cp_3, cp_4, cp_5, a0);
t_7 = t_6.f_0.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_1f42cbea::C0 => {
r_10 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}
__nm_Tstd_Option_1f42cbea::C1(__f0) => {
v_8 = __f0.clone();
t_9 = v_8.f_0.clone();
r_10 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_9)) };
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

pub fn k_strata_kernel_erasure_erase_archived_3fddb9a2_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_PrincipalId, mut a3: Tstrata_types_Timestamp) -> Tstd_Option_f8e46209 {
let mut t_0: Tstd_Tuple2_0b3ecc69 = Tstd_Tuple2_0b3ecc69::__nm_zero();
let mut t_1: Tstd_Option_1f42cbea = Tstd_Option_1f42cbea::__nm_zero();
let mut v_2: Tstrata_kernel_erasure_Erased = Tstrata_kernel_erasure_Erased::__nm_zero();
let mut t_3: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_4: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
t_0 = k_strata_kernel_erasure_erase_record_8cf12002_u(a0, a1, a2, a3);
t_1 = t_0.f_0.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_1f42cbea::C0 => {
r_4 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}
__nm_Tstd_Option_1f42cbea::C1(__f0) => {
v_2 = __f0.clone();
t_3 = v_2.f_0.clone();
r_4 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_3)) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_erasure_erase_record_8cf12002_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_PrincipalId, mut a3: Tstrata_types_Timestamp) -> Tstd_Tuple2_0b3ecc69 {
let mut t_0: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Tstd_Tuple5_3a1b7eb0 = Tstd_Tuple5_3a1b7eb0::__nm_zero();
let mut t_5: Tstd_Tuple5_3a1b7eb0 = Tstd_Tuple5_3a1b7eb0::__nm_zero();
let mut t_6: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_13: u8 = 0u8;
let mut t_14: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_15: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_16: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_18: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_22: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: Big = Big::default();
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_34: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: u8 = 0u8;
let mut t_46: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_47: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_48: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_49: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut v_50: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_51: u8 = 0u8;
let mut r_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut t_54: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_55: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_56: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_57: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_58: u8 = 0u8;
let mut t_59: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_60: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_61: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_62: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut v_63: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_64: u8 = 0u8;
let mut r_65: u8 = 0u8;
let mut t_66: u8 = 0u8;
let mut r_67: Tstd_Tuple5_3a1b7eb0 = Tstd_Tuple5_3a1b7eb0::__nm_zero();
let mut v_68: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_69: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_70: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_71: u8 = 0u8;
let mut t_72: u8 = 0u8;
let mut t_73: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_74: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_75: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_76: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_77: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_78: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_79: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_80: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_81: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_82: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_83: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_84: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_85: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_86: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_87: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_88: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_89: u8 = 0u8;
let mut t_90: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_91: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_92: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_93: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut v_94: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_95: u8 = 0u8;
let mut r_96: u8 = 0u8;
let mut t_97: u8 = 0u8;
let mut t_98: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_99: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_100: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_101: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_102: u8 = 0u8;
let mut t_103: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_104: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_105: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_106: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut v_107: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_108: u8 = 0u8;
let mut r_109: u8 = 0u8;
let mut t_110: u8 = 0u8;
let mut r_111: Tstd_Tuple5_3a1b7eb0 = Tstd_Tuple5_3a1b7eb0::__nm_zero();
let mut r_112: Tstd_Tuple5_3a1b7eb0 = Tstd_Tuple5_3a1b7eb0::__nm_zero();
let mut t_113: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_114: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_115: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_116: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_117: u8 = 0u8;
let mut t_118: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_119: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_120: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_121: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_122: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_123: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_124: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_125: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_126: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_128: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_129: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_130: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_131: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_132: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_133: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_134: u8 = 0u8;
let mut t_135: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_136: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_137: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_138: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut v_139: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_140: u8 = 0u8;
let mut r_141: u8 = 0u8;
let mut t_142: u8 = 0u8;
let mut t_143: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_144: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_145: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_146: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_147: u8 = 0u8;
let mut t_148: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_149: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_150: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_151: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut v_152: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_153: u8 = 0u8;
let mut r_154: u8 = 0u8;
let mut t_155: u8 = 0u8;
let mut r_156: Tstd_Tuple5_3a1b7eb0 = Tstd_Tuple5_3a1b7eb0::__nm_zero();
let mut r_157: Tstd_Tuple5_3a1b7eb0 = Tstd_Tuple5_3a1b7eb0::__nm_zero();
let mut r_158: Tstd_Tuple5_3a1b7eb0 = Tstd_Tuple5_3a1b7eb0::__nm_zero();
let mut t_159: u8 = 0u8;
let mut t_160: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_161: Big = Big::default();
let mut t_162: Big = Big::default();
let mut t_163: u8 = 0u8;
let mut t_164: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_165: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_166: u8 = 0u8;
let mut t_167: u8 = 0u8;
let mut x_168: u8 = 0u8;
let mut t_169: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_170: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut r_171: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_172: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_173: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_174: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut r_175: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_176: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_177: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_178: Big = Big::default();
let mut t_179: Big = Big::default();
let mut t_180: u8 = 0u8;
let mut t_181: u8 = 0u8;
let mut x_182: u8 = 0u8;
let mut t_183: Tstd_Option_1f42cbea = Tstd_Option_1f42cbea::__nm_zero();
let mut t_184: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_185: u64 = 0u64;
let mut t_186: Big = Big::default();
let mut t_187: u64 = 0u64;
let mut t_188: u64 = 0u64;
let mut t_189: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_190: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_191: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_192: Tstrata_kernel_erasure_Erased = Tstrata_kernel_erasure_Erased::__nm_zero();
let mut t_193: Tstd_Option_1f42cbea = Tstd_Option_1f42cbea::__nm_zero();
let mut t_194: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_195: Tstd_Tuple2_0b3ecc69 = Tstd_Tuple2_0b3ecc69::__nm_zero();
t_0 = a0.f_2.clone();
t_1 = k_std_map_entries_c5154c12(t_0);
t_2 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
t_3 = Arc::new(Vec::<Arc<str>>::new());
t_4 = Tstd_Tuple5_3a1b7eb0 { f_0: a1.clone(), f_1: a1.clone(), f_2: t_2, f_3: t_3, f_4: 0u8 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_1.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.erasure.erase_record");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_1[__nm_ix(t_7)].clone();
t_10 = t_6.f_1.clone();
t_11 = k_strata_kernel_erasure_is_subject_of_b461e7b8_u(t_10, a1.clone(), a2.clone());
if (t_11) != 0 {
t_12 = t_6.f_1.clone();
t_13 = t_12.f_3.clone();
if (t_13) != 0 {
t_14 = t_6.f_1.clone();
t_15 = t_14.f_2.clone();
t_16 = k_strata_kernel_erasure_empty_of_24871891(t_15);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
t_17 = t_6.f_0.clone();
t_18 = k_strata_kernel_state_Record_get_4ef205d7_u(a1.clone(), t_17);
t_19 = k_strata_kernel_types_Value_is_null_1f043704(t_18);
t_20 = ((t_19) ^ (1u8));
if (t_20) != 0 {
t_21 = t_5.f_0.clone();
t_22 = t_5.f_1.clone();
t_23 = t_5.f_2.clone();
t_24 = t_5.f_3.clone();
t_25 = a0.f_0.clone();
t_26 = t_25.f_0.clone();
t_27 = t_6.f_0.clone();
t_28 = t_27.f_0.clone();
t_29 = a1.f_0.clone();
t_30 = t_29.f_0.clone();
t_31 = __nm_bofu(((t_30) as u128));
t_32 = __nm_bdec(t_31);
t_33 = t_6.f_1.clone();
t_34 = t_33.f_2.clone();
t_35 = k_strata_kernel_types_FieldType_name_f8696b0f(t_34);
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(" has no empty value")));
t_37 = __nm_cat(&*(Arc::<str>::from(": a required ")), &*(t_36));
t_38 = __nm_cat(&*(t_32), &*(t_37));
t_39 = __nm_cat(&*(Arc::<str>::from(" of record ")), &*(t_38));
t_40 = __nm_cat(&*(t_28), &*(t_39));
t_41 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_40));
t_42 = __nm_cat(&*(t_26), &*(t_41));
t_43 = __nm_cat(&*(Arc::<str>::from("held ")), &*(t_42));
t_44 = { let mut __t = t_24; let __v = t_43; __nm_push("strata.kernel.erasure.erase_record", &mut __t, __v); __t };
t_45 = t_5.f_4.clone();
t_46 = t_6.f_1.clone();
t_47 = t_46.f_7.clone();
{ let __nm_s = t_47;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_52 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_48 = __f0.clone();
t_49 = v_48.f_1.clone();
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_51 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_50 = __f0.clone();
r_51 = 0u8;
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
t_53 = ((t_45) | (r_52));
r_67 = Tstd_Tuple5_3a1b7eb0 { f_0: t_21, f_1: t_22, f_2: t_23, f_3: t_44, f_4: t_53 };
} else {
t_54 = t_5.f_0.clone();
t_55 = t_5.f_1.clone();
t_56 = t_5.f_2.clone();
t_57 = t_5.f_3.clone();
t_58 = t_5.f_4.clone();
t_59 = t_6.f_1.clone();
t_60 = t_59.f_7.clone();
{ let __nm_s = t_60;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_65 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_61 = __f0.clone();
t_62 = v_61.f_1.clone();
{ let __nm_s = t_62;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_64 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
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
t_66 = ((t_58) | (r_65));
r_67 = Tstd_Tuple5_3a1b7eb0 { f_0: t_54, f_1: t_55, f_2: t_56, f_3: t_57, f_4: t_66 };
}
r_112 = r_67;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_68 = __f0.clone();
t_69 = t_6.f_0.clone();
t_70 = k_strata_kernel_state_Record_get_4ef205d7_u(a1.clone(), t_69);
t_71 = k_strata_types_Value_eq_f48447d0_u(t_70, v_68.clone());
t_72 = ((t_71) ^ (1u8));
if (t_72) != 0 {
t_73 = t_5.f_0.clone();
t_74 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_75 = t_73.f_6.clone();
t_76 = t_6.f_0.clone();
t_77 = k_std_map_insert_a112722b_u(t_74, t_75, t_76, v_68);
t_78 = Tstrata_types_Record { f_6: t_77, ..t_73 };
t_79 = t_5.f_1.clone();
t_80 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_81 = t_79.f_6.clone();
t_82 = t_6.f_0.clone();
t_83 = k_std_map_remove_2e3a8cee_u(t_80, t_81, t_82);
t_84 = Tstrata_types_Record { f_6: t_83, ..t_79 };
t_85 = t_5.f_2.clone();
t_86 = t_6.f_0.clone();
t_87 = { let mut __t = t_85; let __v = t_86; __nm_push("strata.kernel.erasure.erase_record", &mut __t, __v); __t };
t_88 = t_5.f_3.clone();
t_89 = t_5.f_4.clone();
t_90 = t_6.f_1.clone();
t_91 = t_90.f_7.clone();
{ let __nm_s = t_91;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_96 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_92 = __f0.clone();
t_93 = v_92.f_1.clone();
{ let __nm_s = t_93;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_95 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_94 = __f0.clone();
r_95 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_96 = r_95;
}
_ => {
__nm_trap();
}
}
}
t_97 = ((t_89) | (r_96));
r_111 = Tstd_Tuple5_3a1b7eb0 { f_0: t_78, f_1: t_84, f_2: t_87, f_3: t_88, f_4: t_97 };
} else {
t_98 = t_5.f_0.clone();
t_99 = t_5.f_1.clone();
t_100 = t_5.f_2.clone();
t_101 = t_5.f_3.clone();
t_102 = t_5.f_4.clone();
t_103 = t_6.f_1.clone();
t_104 = t_103.f_7.clone();
{ let __nm_s = t_104;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_109 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_105 = __f0.clone();
t_106 = v_105.f_1.clone();
{ let __nm_s = t_106;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_108 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_107 = __f0.clone();
r_108 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_109 = r_108;
}
_ => {
__nm_trap();
}
}
}
t_110 = ((t_102) | (r_109));
r_111 = Tstd_Tuple5_3a1b7eb0 { f_0: t_98, f_1: t_99, f_2: t_100, f_3: t_101, f_4: t_110 };
}
r_112 = r_111;
}
_ => {
__nm_trap();
}
}
}
r_157 = r_112;
} else {
t_113 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_114 = t_5.f_0.clone();
t_115 = t_114.f_6.clone();
t_116 = t_6.f_0.clone();
t_117 = k_std_map_has_2134c802_u(t_113, t_115, t_116);
if (t_117) != 0 {
t_118 = t_5.f_0.clone();
t_119 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_120 = t_118.f_6.clone();
t_121 = t_6.f_0.clone();
t_122 = k_std_map_remove_2e3a8cee_u(t_119, t_120, t_121);
t_123 = Tstrata_types_Record { f_6: t_122, ..t_118 };
t_124 = t_5.f_1.clone();
t_125 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_126 = t_124.f_6.clone();
t_127 = t_6.f_0.clone();
t_128 = k_std_map_remove_2e3a8cee_u(t_125, t_126, t_127);
t_129 = Tstrata_types_Record { f_6: t_128, ..t_124 };
t_130 = t_5.f_2.clone();
t_131 = t_6.f_0.clone();
t_132 = { let mut __t = t_130; let __v = t_131; __nm_push("strata.kernel.erasure.erase_record", &mut __t, __v); __t };
t_133 = t_5.f_3.clone();
t_134 = t_5.f_4.clone();
t_135 = t_6.f_1.clone();
t_136 = t_135.f_7.clone();
{ let __nm_s = t_136;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_141 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_137 = __f0.clone();
t_138 = v_137.f_1.clone();
{ let __nm_s = t_138;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_140 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_139 = __f0.clone();
r_140 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_141 = r_140;
}
_ => {
__nm_trap();
}
}
}
t_142 = ((t_134) | (r_141));
r_156 = Tstd_Tuple5_3a1b7eb0 { f_0: t_123, f_1: t_129, f_2: t_132, f_3: t_133, f_4: t_142 };
} else {
t_143 = t_5.f_0.clone();
t_144 = t_5.f_1.clone();
t_145 = t_5.f_2.clone();
t_146 = t_5.f_3.clone();
t_147 = t_5.f_4.clone();
t_148 = t_6.f_1.clone();
t_149 = t_148.f_7.clone();
{ let __nm_s = t_149;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_154 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_150 = __f0.clone();
t_151 = v_150.f_1.clone();
{ let __nm_s = t_151;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_153 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_152 = __f0.clone();
r_153 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_154 = r_153;
}
_ => {
__nm_trap();
}
}
}
t_155 = ((t_147) | (r_154));
r_156 = Tstd_Tuple5_3a1b7eb0 { f_0: t_143, f_1: t_144, f_2: t_145, f_3: t_146, f_4: t_155 };
}
r_157 = r_156;
}
r_158 = r_157;
} else {
r_158 = t_5;
}
t_5 = r_158;
t_7 = (t_7).wrapping_add(1u64);
}
t_159 = t_5.f_4.clone();
t_160 = t_5.f_3.clone();
t_161 = __nm_bofu((((t_160.len() as u64)) as u128));
t_162 = Big::S(0i64);
t_163 = __nm_beq(t_161, t_162);
t_164 = a1.f_3.clone();
{ let __nm_s = t_164;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_166 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_165 = __f0.clone();
r_166 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_167 = ((t_163) & (r_166));
x_168 = ((t_159) & (t_167));
if (x_168) != 0 {
t_169 = t_5.f_0.clone();
t_170 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
r_171 = Tstrata_types_Record { f_3: t_170, ..t_169 };
} else {
r_171 = t_5.f_0.clone();
}
x_172 = r_171;
if (x_168) != 0 {
t_173 = t_5.f_1.clone();
t_174 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
r_175 = Tstrata_types_Record { f_3: t_174, ..t_173 };
} else {
r_175 = t_5.f_1.clone();
}
x_176 = r_175;
t_177 = t_5.f_2.clone();
t_178 = __nm_bofu((((t_177.len() as u64)) as u128));
t_179 = Big::S(0i64);
t_180 = __nm_beq(t_178, t_179);
t_181 = ((x_168) ^ (1u8));
x_182 = ((t_180) & (t_181));
if (x_182) != 0 {
t_183 = Tstd_Option_1f42cbea { v: Arc::new(__nm_Tstd_Option_1f42cbea::C0) };
t_184 = t_5.f_3.clone();
r_195 = Tstd_Tuple2_0b3ecc69 { f_0: t_183, f_1: t_184 };
} else {
t_185 = x_172.f_2.clone();
t_186 = Big::S(1i64);
if (((__nm_blt(t_186.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_186.clone())))) != 0 {
__nm_fail("strata.kernel.erasure.erase_record", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_187 = ((__nm_btos(t_186)) as u64);
t_188 = (t_185).wrapping_add(t_187);
t_189 = Tstrata_types_Record { f_2: t_188, ..x_172 };
t_190 = Tstrata_types_Record { f_5: a3, ..t_189 };
t_191 = t_5.f_2.clone();
t_192 = Tstrata_kernel_erasure_Erased { f_0: t_190, f_1: x_176, f_2: t_191 };
t_193 = Tstd_Option_1f42cbea { v: Arc::new(__nm_Tstd_Option_1f42cbea::C1(t_192)) };
t_194 = t_5.f_3.clone();
r_195 = Tstd_Tuple2_0b3ecc69 { f_0: t_193, f_1: t_194 };
}
return r_195;
}

pub fn k_strata_kernel_erasure_holds_d279b662_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_PrincipalId) -> u8 {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: i64 = 0i64;
let mut v_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut r_10: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_10 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_10 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_10 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
t_3 = a1.f_0.clone();
r_10 = __nm_seq(&*(v_2), &*(t_3));
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_4 = __f0.clone();
r_10 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_5 = __f0.clone();
r_10 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_6 = __f0.clone();
t_9 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_erasure_holds_d279b662_u_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
r_10 = k_std_array_any_8ead2542_u(t_9, v_6);
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

pub fn k_strata_kernel_erasure_holds_d279b662_u_l_7(mut cp_8: Tstrata_types_PrincipalId, mut a0: Tstrata_types_Value) -> u8 {
return k_strata_kernel_erasure_holds_d279b662_u(a0, cp_8);
}

pub fn k_strata_kernel_erasure_holds_text_e9830d6b(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_5: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_7: u64 = 0u64;
let mut v_8: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_9: u8 = 0u8;
let mut v_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_11: u64 = 0u64;
let mut v_12: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0.clone();
{ let __nm_s = v_2;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_9 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_5 = __f0.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_9 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_13 = r_9;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_13 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

pub fn k_strata_kernel_erasure_is_subject_of_b461e7b8_u(mut a0: Tstrata_types_FieldDef, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_PrincipalId) -> u8 {
let mut t_0: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_1: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_2: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut t_3: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_5: u8 = 0u8;
let mut v_6: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_7: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_8: u8 = 0u8;
let mut r_9: u8 = 0u8;
t_0 = a0.f_7.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_1.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
t_3 = a1.f_3.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_4 = __f0.clone();
r_5 = k_strata_types_PrincipalId_eq_f32e258b_u(v_4, a2);
}
_ => {
__nm_trap();
}
}
}
r_8 = r_5;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_6 = __f0.clone();
t_7 = k_strata_kernel_state_Record_get_4ef205d7_u(a1, v_6);
r_8 = k_strata_kernel_erasure_holds_d279b662_u(t_7, a2);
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

pub fn k_strata_kernel_erasure_needs_89af55e5_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_2: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_3: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_4: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_13: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_26: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_27: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_32: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_33: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_36: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_37: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_38: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_39: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_40: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_41: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_43: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_44: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_45: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_46: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_47: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_48: u64 = 0u64;
let mut t_49: u64 = 0u64;
let mut t_51: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_52: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_53: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_54: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_55: u64 = 0u64;
let mut t_56: u64 = 0u64;
let mut t_58: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_59: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_63: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_64: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_65: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_66: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_67: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_68: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_69: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_70: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_71: u64 = 0u64;
let mut t_72: u64 = 0u64;
let mut t_74: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_75: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_76: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_78: u64 = 0u64;
let mut t_79: u64 = 0u64;
let mut t_81: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_82: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_86: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_87: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_90: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_92: u8 = 0u8;
let mut r_93: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_94: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_95: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_96: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_97: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_98: u64 = 0u64;
let mut t_99: u64 = 0u64;
let mut t_101: u8 = 0u8;
let mut t_102: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_104: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_105: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_106: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_107: u8 = 0u8;
let mut t_108: u8 = 0u8;
let mut t_109: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_110: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_111: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_112: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_113: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_114: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_115: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_116: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_117: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_118: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_119: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_120: u64 = 0u64;
let mut v_121: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_122: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_123: Arc<str> = Arc::<str>::from("");
let mut v_124: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_125: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_126: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_127: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_128: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_129: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_130: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_131: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_132: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_133: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_134: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_135: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_136: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_137: u64 = 0u64;
let mut v_138: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_139: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_140: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_141: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_142: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
v_4 = __f2.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
v_10 = __f3.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
v_25 = __f2.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_26 = __f0.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_27 = __f0.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
v_32 = __f2.clone();
v_33 = __f3.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
v_36 = __f2.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
v_39 = __f2.clone();
v_40 = __f3.clone();
v_41 = __f4.clone();
t_42 = k_strata_kernel_erasure_declared_c3d6dc98(a0.clone());
t_43 = k_strata_kernel_erasure_scan_from_40f6aad5_u(t_42, v_38.clone());
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
t_44 = k_strata_kernel_erasure_declared_c3d6dc98(a0);
t_45 = k_std_set_empty_e303dcfe();
t_46 = t_45;
t_48 = 0u64;
t_49 = (t_44.len() as u64);
'l_L_50: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_48) >= (t_49)) as u8)) != 0 {
break 'l_L_50;
} else {
}
t_47 = t_44[__nm_ix(t_48)].clone();
t_51 = t_47.f_1.clone();
t_52 = k_std_set_elements_78e553b6(t_51);
t_53 = t_46;
t_55 = 0u64;
t_56 = (t_52.len() as u64);
'l_L_57: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_55) >= (t_56)) as u8)) != 0 {
break 'l_L_57;
} else {
}
t_54 = t_52[__nm_ix(t_55)].clone();
t_58 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_59 = t_47.f_0.clone();
t_60 = t_59.f_0.clone();
t_61 = v_37.f_0.clone();
t_62 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_61)) };
t_63 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_60, t_54, t_62)) };
t_53 = k_std_set_insert_cc1161f9_u(t_58, t_53, t_63);
t_55 = (t_55).wrapping_add(1u64);
}
t_46 = t_53;
t_48 = (t_48).wrapping_add(1u64);
}
r_115 = t_46;
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_64 = __f0.clone();
t_65 = k_strata_kernel_erasure_declared_c3d6dc98(a0.clone());
t_66 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_67 = k_strata_kernel_erasure_declared_c3d6dc98(a0);
t_68 = k_std_set_empty_e303dcfe();
t_69 = t_68;
t_71 = 0u64;
t_72 = (t_67.len() as u64);
'l_L_73: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_71) >= (t_72)) as u8)) != 0 {
break 'l_L_73;
} else {
}
t_70 = t_67[__nm_ix(t_71)].clone();
t_74 = t_70.f_1.clone();
t_75 = k_std_set_elements_78e553b6(t_74);
t_76 = t_69;
t_78 = 0u64;
t_79 = (t_75.len() as u64);
'l_L_80: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_78) >= (t_79)) as u8)) != 0 {
break 'l_L_80;
} else {
}
t_77 = t_75[__nm_ix(t_78)].clone();
t_81 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_82 = t_70.f_0.clone();
t_83 = t_82.f_0.clone();
t_84 = v_37.f_0.clone();
t_85 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_84)) };
t_86 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_83, t_77, t_85)) };
t_76 = k_std_set_insert_cc1161f9_u(t_81, t_76, t_86);
t_78 = (t_78).wrapping_add(1u64);
}
t_69 = t_76;
t_71 = (t_71).wrapping_add(1u64);
}
t_87 = v_64.f_0.clone();
t_88 = t_87.f_0.clone();
{ let __nm_s = v_38;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_92 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_89 = __f0.clone();
t_90 = v_64.f_0.clone();
t_91 = t_90.f_0.clone();
r_92 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_89, t_91);
}
_ => {
__nm_trap();
}
}
}
if (r_92) != 0 {
r_93 = v_39;
} else {
r_93 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
t_94 = k_strata_kernel_erasure_page_need_035fb04c_u(t_88, r_93);
t_95 = k_std_set_insert_cc1161f9_u(t_66, t_69, t_94);
t_96 = t_95;
t_98 = 0u64;
t_99 = (t_65.len() as u64);
'l_L_100: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_98) >= (t_99)) as u8)) != 0 {
break 'l_L_100;
} else {
}
t_97 = t_65[__nm_ix(t_98)].clone();
t_101 = t_97.f_3.clone();
t_102 = t_97.f_0.clone();
t_103 = t_102.f_0.clone();
t_104 = v_64.f_0.clone();
t_105 = t_104.f_0.clone();
t_106 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_103, t_105);
{ let __nm_s = t_106;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_107 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_107 = 0u8;
}
__nm_Tstd_Ordering::C2 => {
r_107 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_108 = ((t_101) & (r_107));
if (t_108) != 0 {
t_109 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_110 = t_97.f_0.clone();
t_111 = t_110.f_0.clone();
t_112 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_113 = k_strata_kernel_erasure_page_need_035fb04c_u(t_111, t_112);
r_114 = k_std_set_insert_cc1161f9_u(t_109, t_96, t_113);
} else {
r_114 = t_96;
}
t_96 = r_114;
t_98 = (t_98).wrapping_add(1u64);
}
r_115 = t_96;
}
_ => {
__nm_trap();
}
}
}
r_142 = k_std_set_elements_51b64cf8(r_115);
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_116 = __f0.clone();
v_117 = __f1.clone();
v_118 = __f2.clone();
v_119 = __f3.clone();
v_120 = __f4.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_121 = __f0.clone();
v_122 = __f1.clone();
v_123 = __f2.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_124 = __f0.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_125 = __f0.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_126 = __f0.clone();
v_127 = __f1.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_128 = __f0.clone();
v_129 = __f1.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_130 = __f0.clone();
v_131 = __f1.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_132 = __f0.clone();
v_133 = __f1.clone();
v_134 = __f2.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_135 = __f0.clone();
v_136 = __f1.clone();
v_137 = __f2.clone();
v_138 = __f3.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_139 = __f0.clone();
v_140 = __f1.clone();
v_141 = __f2.clone();
r_142 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
_ => {
__nm_trap();
}
}
}
return r_142;
}

pub fn k_strata_kernel_erasure_page_need_035fb04c_u(mut a0: Tstrata_types_ObjectTypeId, mut a1: Tstd_Option_9c2dd50d) -> Tstrata_types_StateNeed {
let mut t_0: Big = Big::default();
let mut t_1: u32 = 0u32;
t_0 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_0.clone())))) != 0 {
__nm_fail("strata.kernel.erasure.page_need", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_1 = ((__nm_btos(t_0)) as u32);
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(a0, a1, t_1)) };
}

pub fn k_strata_kernel_erasure_scan_from_40f6aad5_u(mut a0: Arc<Vec<Tstrata_kernel_erasure_Declared>>, mut a1: Tstd_Option_e247e6e2) -> Tstd_Option_98a2e51a {
let mut t_0: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_1: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_2: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_8: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut r_14: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_15: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut r_16: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
t_0 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C0) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.erasure.scan_from");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
t_6 = t_2.f_3.clone();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_12 = 1u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_7 = __f0.clone();
t_8 = t_2.f_0.clone();
t_9 = t_8.f_0.clone();
t_10 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_9, v_7);
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_11 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_11 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_11 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
}
_ => {
__nm_trap();
}
}
}
t_13 = ((t_6) & (r_12));
if (t_13) != 0 {
r_14 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C1(t_2)) };
} else {
r_14 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C0) };
}
r_16 = r_14;
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_15 = __f0.clone();
r_16 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_16;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

