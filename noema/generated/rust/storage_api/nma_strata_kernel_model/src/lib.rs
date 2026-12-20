#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
use nma_std::*;
use nma_strata_types::*;

#[derive(Clone)]
pub struct Tstrata_kernel_model_TypeConstraintViolation {
pub f_0: Arc<String>,
pub f_1: Arc<String>,
}

impl Tstrata_kernel_model_TypeConstraintViolation {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_model_TypeConstraintViolation { f_0: Arc::new(String::new()), f_1: Arc::new(String::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_7a93bc8b {
C0(Tstrata_types_ObjectTypeId),
C1(Tstrata_kernel_model_TypeConstraintViolation),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_7a93bc8b { pub v: Arc<__nm_Tstrata_types_Result_7a93bc8b> }

impl Tstrata_types_Result_7a93bc8b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_7a93bc8b { v: Arc::new(__nm_Tstrata_types_Result_7a93bc8b::C0(Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_b389dc1d {
C0(Tstrata_types_FieldId),
C1(Tstrata_kernel_model_TypeConstraintViolation),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_b389dc1d { pub v: Arc<__nm_Tstrata_types_Result_b389dc1d> }

impl Tstrata_types_Result_b389dc1d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_b389dc1d { v: Arc::new(__nm_Tstrata_types_Result_b389dc1d::C0(Tstrata_types_FieldId { f_0: Arc::new(String::new()) })) } }
}

pub fn k_strata_kernel_model_FieldId_matches_a33749c4(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u32 = 0u32;
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut r_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: Big = Big::default();
let mut r_32: Big = Big::default();
let mut r_33: Big = Big::default();
let mut r_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: Big = Big::default();
let mut t_40: u8 = 0u8;
let mut t_41: u8 = 0u8;
let mut t_42: Big = Big::default();
let mut t_43: u8 = 0u8;
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: Big = Big::default();
let mut t_47: u8 = 0u8;
let mut t_48: u8 = 0u8;
let mut t_49: Big = Big::default();
let mut r_50: Big = Big::default();
let mut r_51: Big = Big::default();
let mut r_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut r_54: Big = Big::default();
let mut r_55: Big = Big::default();
let mut r_56: Big = Big::default();
let mut x_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut t_59: u8 = 0u8;
let mut t_60: Big = Big::default();
let mut t_61: u8 = 0u8;
let mut r_62: u8 = 0u8;
let mut r_63: u8 = 0u8;
t_0 = k_std_str_chars_34ebed42(a0);
t_1 = Big::S(0i64);
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.model.FieldId.matches");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
x_7 = k_std_char_code_b1b749bb(t_3);
t_8 = Big::S(0i64);
t_9 = __nm_beq(t_2.clone(), t_8);
if (t_9) != 0 {
t_10 = Big::S(97i64);
t_11 = __nm_ble(t_10, x_7.clone());
t_12 = Big::S(122i64);
t_13 = __nm_ble(x_7, t_12);
t_14 = ((t_11) & (t_13));
if (t_14) != 0 {
r_16 = Big::S(1i64);
} else {
t_15 = Big::S(1i64);
r_16 = __nm_bneg(t_15);
}
r_56 = r_16;
} else {
t_17 = Big::S(1i64);
t_18 = __nm_beq(t_2.clone(), t_17);
if (t_18) != 0 {
t_19 = Big::S(48i64);
t_20 = __nm_ble(t_19, x_7.clone());
t_21 = Big::S(57i64);
t_22 = __nm_ble(x_7.clone(), t_21);
t_23 = ((t_20) & (t_22));
if (t_23) != 0 {
r_34 = Big::S(2i64);
} else {
t_24 = Big::S(95i64);
t_25 = __nm_beq(x_7.clone(), t_24);
if (t_25) != 0 {
r_33 = Big::S(2i64);
} else {
t_26 = Big::S(97i64);
t_27 = __nm_ble(t_26, x_7.clone());
t_28 = Big::S(122i64);
t_29 = __nm_ble(x_7, t_28);
t_30 = ((t_27) & (t_29));
if (t_30) != 0 {
r_32 = Big::S(2i64);
} else {
t_31 = Big::S(1i64);
r_32 = __nm_bneg(t_31);
}
r_33 = r_32;
}
r_34 = r_33;
}
r_55 = r_34;
} else {
t_35 = Big::S(2i64);
t_36 = __nm_beq(t_2, t_35);
if (t_36) != 0 {
t_37 = Big::S(48i64);
t_38 = __nm_ble(t_37, x_7.clone());
t_39 = Big::S(57i64);
t_40 = __nm_ble(x_7.clone(), t_39);
t_41 = ((t_38) & (t_40));
if (t_41) != 0 {
r_52 = Big::S(2i64);
} else {
t_42 = Big::S(95i64);
t_43 = __nm_beq(x_7.clone(), t_42);
if (t_43) != 0 {
r_51 = Big::S(2i64);
} else {
t_44 = Big::S(97i64);
t_45 = __nm_ble(t_44, x_7.clone());
t_46 = Big::S(122i64);
t_47 = __nm_ble(x_7, t_46);
t_48 = ((t_45) & (t_47));
if (t_48) != 0 {
r_50 = Big::S(2i64);
} else {
t_49 = Big::S(1i64);
r_50 = __nm_bneg(t_49);
}
r_51 = r_50;
}
r_52 = r_51;
}
r_54 = r_52;
} else {
t_53 = Big::S(1i64);
r_54 = __nm_bneg(t_53);
}
r_55 = r_54;
}
r_56 = r_55;
}
t_2 = r_56;
t_4 = (t_4).wrapping_add(1u64);
}
x_57 = t_2;
t_58 = Big::S(1i64);
t_59 = __nm_beq(x_57.clone(), t_58);
if (t_59) != 0 {
r_63 = 1u8;
} else {
t_60 = Big::S(2i64);
t_61 = __nm_beq(x_57, t_60);
if (t_61) != 0 {
r_62 = 1u8;
} else {
r_62 = 0u8;
}
r_63 = r_62;
}
return r_63;
}

pub fn k_strata_kernel_model_FieldId_new_e8fb91f0(mut a0: Arc<String>) -> Tstrata_types_Result_b389dc1d {
let mut t_0: Big = Big::default();
let mut t_1: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_6: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut r_7: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
t_0 = Big::S(64i64);
t_1 = k_std_str_chars_34ebed42(a0.clone());
t_2 = __nm_bofu(((({t_1}.len() as u64)) as u128));
t_3 = __nm_blt(t_0, t_2);
if (t_3) != 0 {
r_7 = k_strata_kernel_model_FieldId_new_e8fb91f0_k3c999128();
} else {
t_4 = k_strata_kernel_model_FieldId_matches_a33749c4(a0.clone());
if (t_4) != 0 {
t_5 = Tstrata_types_FieldId { f_0: a0 };
r_6 = Tstrata_types_Result_b389dc1d { v: Arc::new(__nm_Tstrata_types_Result_b389dc1d::C0(t_5)) };
} else {
r_6 = k_strata_kernel_model_FieldId_new_e8fb91f0_kfe0f5d58();
}
r_7 = r_6;
}
return r_7;
}

fn k_strata_kernel_model_FieldId_new_e8fb91f0_k3c999128__nm_init() -> Tstrata_types_Result_b389dc1d {
let mut t_0: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
t_0 = Tstrata_kernel_model_TypeConstraintViolation { f_0: Arc::new(String::from("field-id")), f_1: Arc::new(String::from("maxLength")) };
return Tstrata_types_Result_b389dc1d { v: Arc::new(__nm_Tstrata_types_Result_b389dc1d::C1(t_0)) };
}

pub fn k_strata_kernel_model_FieldId_new_e8fb91f0_k3c999128() -> Tstrata_types_Result_b389dc1d { __nm_konst(1469336610282436673u64, "k_strata_kernel_model_FieldId_new_e8fb91f0_k3c999128", k_strata_kernel_model_FieldId_new_e8fb91f0_k3c999128__nm_init) }

fn k_strata_kernel_model_FieldId_new_e8fb91f0_kfe0f5d58__nm_init() -> Tstrata_types_Result_b389dc1d {
let mut t_0: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
t_0 = Tstrata_kernel_model_TypeConstraintViolation { f_0: Arc::new(String::from("field-id")), f_1: Arc::new(String::from("pattern")) };
return Tstrata_types_Result_b389dc1d { v: Arc::new(__nm_Tstrata_types_Result_b389dc1d::C1(t_0)) };
}

pub fn k_strata_kernel_model_FieldId_new_e8fb91f0_kfe0f5d58() -> Tstrata_types_Result_b389dc1d { __nm_konst(10166104870295580343u64, "k_strata_kernel_model_FieldId_new_e8fb91f0_kfe0f5d58", k_strata_kernel_model_FieldId_new_e8fb91f0_kfe0f5d58__nm_init) }

pub fn k_strata_kernel_model_ObjectTypeId_matches_aac73693(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u32 = 0u32;
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut r_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: Big = Big::default();
let mut r_32: Big = Big::default();
let mut r_33: Big = Big::default();
let mut r_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: Big = Big::default();
let mut t_40: u8 = 0u8;
let mut t_41: u8 = 0u8;
let mut t_42: Big = Big::default();
let mut t_43: u8 = 0u8;
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: Big = Big::default();
let mut t_47: u8 = 0u8;
let mut t_48: u8 = 0u8;
let mut t_49: Big = Big::default();
let mut r_50: Big = Big::default();
let mut r_51: Big = Big::default();
let mut r_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut r_54: Big = Big::default();
let mut r_55: Big = Big::default();
let mut r_56: Big = Big::default();
let mut x_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut t_59: u8 = 0u8;
let mut t_60: Big = Big::default();
let mut t_61: u8 = 0u8;
let mut r_62: u8 = 0u8;
let mut r_63: u8 = 0u8;
t_0 = k_std_str_chars_34ebed42(a0);
t_1 = Big::S(0i64);
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.model.ObjectTypeId.matches");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
x_7 = k_std_char_code_b1b749bb(t_3);
t_8 = Big::S(0i64);
t_9 = __nm_beq(t_2.clone(), t_8);
if (t_9) != 0 {
t_10 = Big::S(97i64);
t_11 = __nm_ble(t_10, x_7.clone());
t_12 = Big::S(122i64);
t_13 = __nm_ble(x_7, t_12);
t_14 = ((t_11) & (t_13));
if (t_14) != 0 {
r_16 = Big::S(1i64);
} else {
t_15 = Big::S(1i64);
r_16 = __nm_bneg(t_15);
}
r_56 = r_16;
} else {
t_17 = Big::S(1i64);
t_18 = __nm_beq(t_2.clone(), t_17);
if (t_18) != 0 {
t_19 = Big::S(48i64);
t_20 = __nm_ble(t_19, x_7.clone());
t_21 = Big::S(57i64);
t_22 = __nm_ble(x_7.clone(), t_21);
t_23 = ((t_20) & (t_22));
if (t_23) != 0 {
r_34 = Big::S(2i64);
} else {
t_24 = Big::S(95i64);
t_25 = __nm_beq(x_7.clone(), t_24);
if (t_25) != 0 {
r_33 = Big::S(2i64);
} else {
t_26 = Big::S(97i64);
t_27 = __nm_ble(t_26, x_7.clone());
t_28 = Big::S(122i64);
t_29 = __nm_ble(x_7, t_28);
t_30 = ((t_27) & (t_29));
if (t_30) != 0 {
r_32 = Big::S(2i64);
} else {
t_31 = Big::S(1i64);
r_32 = __nm_bneg(t_31);
}
r_33 = r_32;
}
r_34 = r_33;
}
r_55 = r_34;
} else {
t_35 = Big::S(2i64);
t_36 = __nm_beq(t_2, t_35);
if (t_36) != 0 {
t_37 = Big::S(48i64);
t_38 = __nm_ble(t_37, x_7.clone());
t_39 = Big::S(57i64);
t_40 = __nm_ble(x_7.clone(), t_39);
t_41 = ((t_38) & (t_40));
if (t_41) != 0 {
r_52 = Big::S(2i64);
} else {
t_42 = Big::S(95i64);
t_43 = __nm_beq(x_7.clone(), t_42);
if (t_43) != 0 {
r_51 = Big::S(2i64);
} else {
t_44 = Big::S(97i64);
t_45 = __nm_ble(t_44, x_7.clone());
t_46 = Big::S(122i64);
t_47 = __nm_ble(x_7, t_46);
t_48 = ((t_45) & (t_47));
if (t_48) != 0 {
r_50 = Big::S(2i64);
} else {
t_49 = Big::S(1i64);
r_50 = __nm_bneg(t_49);
}
r_51 = r_50;
}
r_52 = r_51;
}
r_54 = r_52;
} else {
t_53 = Big::S(1i64);
r_54 = __nm_bneg(t_53);
}
r_55 = r_54;
}
r_56 = r_55;
}
t_2 = r_56;
t_4 = (t_4).wrapping_add(1u64);
}
x_57 = t_2;
t_58 = Big::S(1i64);
t_59 = __nm_beq(x_57.clone(), t_58);
if (t_59) != 0 {
r_63 = 1u8;
} else {
t_60 = Big::S(2i64);
t_61 = __nm_beq(x_57, t_60);
if (t_61) != 0 {
r_62 = 1u8;
} else {
r_62 = 0u8;
}
r_63 = r_62;
}
return r_63;
}

pub fn k_strata_kernel_model_ObjectTypeId_new_a0bd6147(mut a0: Arc<String>) -> Tstrata_types_Result_7a93bc8b {
let mut t_0: Big = Big::default();
let mut t_1: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_6: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut r_7: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
t_0 = Big::S(64i64);
t_1 = k_std_str_chars_34ebed42(a0.clone());
t_2 = __nm_bofu(((({t_1}.len() as u64)) as u128));
t_3 = __nm_blt(t_0, t_2);
if (t_3) != 0 {
r_7 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k9ebb5a4e();
} else {
t_4 = k_strata_kernel_model_ObjectTypeId_matches_aac73693(a0.clone());
if (t_4) != 0 {
t_5 = Tstrata_types_ObjectTypeId { f_0: a0 };
r_6 = Tstrata_types_Result_7a93bc8b { v: Arc::new(__nm_Tstrata_types_Result_7a93bc8b::C0(t_5)) };
} else {
r_6 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k7e049a41();
}
r_7 = r_6;
}
return r_7;
}

fn k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k7e049a41__nm_init() -> Tstrata_types_Result_7a93bc8b {
let mut t_0: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
t_0 = Tstrata_kernel_model_TypeConstraintViolation { f_0: Arc::new(String::from("object-type-id")), f_1: Arc::new(String::from("pattern")) };
return Tstrata_types_Result_7a93bc8b { v: Arc::new(__nm_Tstrata_types_Result_7a93bc8b::C1(t_0)) };
}

pub fn k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k7e049a41() -> Tstrata_types_Result_7a93bc8b { __nm_konst(8275174604617442259u64, "k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k7e049a41", k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k7e049a41__nm_init) }

fn k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k9ebb5a4e__nm_init() -> Tstrata_types_Result_7a93bc8b {
let mut t_0: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
t_0 = Tstrata_kernel_model_TypeConstraintViolation { f_0: Arc::new(String::from("object-type-id")), f_1: Arc::new(String::from("maxLength")) };
return Tstrata_types_Result_7a93bc8b { v: Arc::new(__nm_Tstrata_types_Result_7a93bc8b::C1(t_0)) };
}

pub fn k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k9ebb5a4e() -> Tstrata_types_Result_7a93bc8b { __nm_konst(14447494921994943354u64, "k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k9ebb5a4e", k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k9ebb5a4e__nm_init) }

pub fn k_strata_kernel_model_TypeConstraintViolat_02f7051a(mut a0: Tstrata_kernel_model_TypeConstraintViolation) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_model_TypeConstraintViolat_02f7051a_k10bbef68();
t_1 = __nm_cat(t_0, &*{a0.f_0});
t_2 = k_strata_kernel_model_TypeConstraintViolat_02f7051a_kae4ca8e6();
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = __nm_cat(t_3, &*{a0.f_1});
t_5 = k_strata_kernel_model_TypeConstraintViolat_02f7051a_kc210e28c();
return __nm_cat(t_4, &*{t_5});
}

fn k_strata_kernel_model_TypeConstraintViolat_02f7051a_k10bbef68__nm_init() -> Arc<String> {
return Arc::new(String::from("a value of type "));
}

pub fn k_strata_kernel_model_TypeConstraintViolat_02f7051a_k10bbef68() -> Arc<String> { __nm_konst(901912099630112301u64, "k_strata_kernel_model_TypeConstraintViolat_02f7051a_k10bbef68", k_strata_kernel_model_TypeConstraintViolat_02f7051a_k10bbef68__nm_init) }

fn k_strata_kernel_model_TypeConstraintViolat_02f7051a_kae4ca8e6__nm_init() -> Arc<String> {
return Arc::new(String::from(" breaks its "));
}

pub fn k_strata_kernel_model_TypeConstraintViolat_02f7051a_kae4ca8e6() -> Arc<String> { __nm_konst(8679283049451068617u64, "k_strata_kernel_model_TypeConstraintViolat_02f7051a_kae4ca8e6", k_strata_kernel_model_TypeConstraintViolat_02f7051a_kae4ca8e6__nm_init) }

fn k_strata_kernel_model_TypeConstraintViolat_02f7051a_kc210e28c__nm_init() -> Arc<String> {
return Arc::new(String::from(" constraint"));
}

pub fn k_strata_kernel_model_TypeConstraintViolat_02f7051a_kc210e28c() -> Arc<String> { __nm_konst(18441759170549966552u64, "k_strata_kernel_model_TypeConstraintViolat_02f7051a_kc210e28c", k_strata_kernel_model_TypeConstraintViolat_02f7051a_kc210e28c__nm_init) }

