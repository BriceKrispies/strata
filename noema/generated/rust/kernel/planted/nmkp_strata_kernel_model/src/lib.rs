#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_set::*;
use nmkp_std_str_cyc_1::*;
use nmkp_std_utf8::*;
use nmkp_strata_types::*;

#[derive(Clone)]
pub struct Tstrata_kernel_model_TypeConstraintViolation {
pub f_0: Arc<str>,
pub f_1: Arc<str>,
}

impl Tstrata_kernel_model_TypeConstraintViolation {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_model_TypeConstraintViolation { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from("") } }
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
pub fn __nm_zero() -> Self { Tstrata_types_Result_7a93bc8b { v: Arc::new(__nm_Tstrata_types_Result_7a93bc8b::C0(Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") })) } }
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
pub fn __nm_zero() -> Self { Tstrata_types_Result_b389dc1d { v: Arc::new(__nm_Tstrata_types_Result_b389dc1d::C0(Tstrata_types_FieldId { f_0: Arc::<str>::from("") })) } }
}

pub fn k_strata_kernel_model_FieldId_matches_a33749c4(mut a0: Arc<str>) -> u8 {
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

pub fn k_strata_kernel_model_FieldId_new_e8fb91f0(mut a0: Arc<str>) -> Tstrata_types_Result_b389dc1d {
let mut t_0: Big = Big::default();
let mut t_1: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_7: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_8: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut r_9: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
t_0 = Big::S(64i64);
t_1 = k_std_str_chars_34ebed42(a0.clone());
t_2 = __nm_bofu((((t_1.len() as u64)) as u128));
t_3 = __nm_blt(t_0, t_2);
if (t_3) != 0 {
t_4 = Tstrata_kernel_model_TypeConstraintViolation { f_0: Arc::<str>::from("field-id"), f_1: Arc::<str>::from("maxLength") };
r_9 = Tstrata_types_Result_b389dc1d { v: Arc::new(__nm_Tstrata_types_Result_b389dc1d::C1(t_4)) };
} else {
t_5 = k_strata_kernel_model_FieldId_matches_a33749c4(a0.clone());
if (t_5) != 0 {
t_6 = Tstrata_types_FieldId { f_0: a0 };
r_8 = Tstrata_types_Result_b389dc1d { v: Arc::new(__nm_Tstrata_types_Result_b389dc1d::C0(t_6)) };
} else {
t_7 = Tstrata_kernel_model_TypeConstraintViolation { f_0: Arc::<str>::from("field-id"), f_1: Arc::<str>::from("pattern") };
r_8 = Tstrata_types_Result_b389dc1d { v: Arc::new(__nm_Tstrata_types_Result_b389dc1d::C1(t_7)) };
}
r_9 = r_8;
}
return r_9;
}

pub fn k_strata_kernel_model_ObjectTypeId_matches_aac73693(mut a0: Arc<str>) -> u8 {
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

pub fn k_strata_kernel_model_ObjectTypeId_new_a0bd6147(mut a0: Arc<str>) -> Tstrata_types_Result_7a93bc8b {
let mut t_0: Big = Big::default();
let mut t_1: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_7: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_8: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut r_9: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
t_0 = Big::S(64i64);
t_1 = k_std_str_chars_34ebed42(a0.clone());
t_2 = __nm_bofu((((t_1.len() as u64)) as u128));
t_3 = __nm_blt(t_0, t_2);
if (t_3) != 0 {
t_4 = Tstrata_kernel_model_TypeConstraintViolation { f_0: Arc::<str>::from("object-type-id"), f_1: Arc::<str>::from("maxLength") };
r_9 = Tstrata_types_Result_7a93bc8b { v: Arc::new(__nm_Tstrata_types_Result_7a93bc8b::C1(t_4)) };
} else {
t_5 = k_strata_kernel_model_ObjectTypeId_matches_aac73693(a0.clone());
if (t_5) != 0 {
t_6 = Tstrata_types_ObjectTypeId { f_0: a0 };
r_8 = Tstrata_types_Result_7a93bc8b { v: Arc::new(__nm_Tstrata_types_Result_7a93bc8b::C0(t_6)) };
} else {
t_7 = Tstrata_kernel_model_TypeConstraintViolation { f_0: Arc::<str>::from("object-type-id"), f_1: Arc::<str>::from("pattern") };
r_8 = Tstrata_types_Result_7a93bc8b { v: Arc::new(__nm_Tstrata_types_Result_7a93bc8b::C1(t_7)) };
}
r_9 = r_8;
}
return r_9;
}

pub fn k_strata_kernel_model_TypeConstraintViolat_02f7051a(mut a0: Tstrata_kernel_model_TypeConstraintViolation) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = __nm_cat(&*(Arc::<str>::from("a value of type ")), &*(t_0));
t_2 = __nm_cat(&*(t_1), &*(Arc::<str>::from(" breaks its ")));
t_3 = a0.f_1.clone();
t_4 = __nm_cat(&*(t_2), &*(t_3));
return __nm_cat(&*(t_4), &*(Arc::<str>::from(" constraint")));
}

