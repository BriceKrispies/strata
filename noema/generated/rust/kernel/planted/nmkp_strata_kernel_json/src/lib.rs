#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc_1::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_f64::*;
use nmkp_std_int::*;
use nmkp_std_json::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;
use nmkp_strata_types_3::*;

pub fn k_strata_kernel_json_bool_34b91b0e(mut a0: u8) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(a0)) };
}

pub fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a(mut a0: Arc<str>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
let mut r_9: u8 = 0u8;
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("top"));
if (t_0) != 0 {
r_11 = 1u8;
} else {
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("maximum"));
if (t_1) != 0 {
r_10 = 1u8;
} else {
t_2 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("minimum"));
if (t_2) != 0 {
r_9 = 1u8;
} else {
t_3 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("average"));
if (t_3) != 0 {
r_8 = 1u8;
} else {
t_4 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("sum"));
if (t_4) != 0 {
r_7 = 1u8;
} else {
t_5 = k_std_eq_str_3d2bf7a2_u(a0, Arc::<str>::from("count"));
if (t_5) != 0 {
r_6 = 1u8;
} else {
r_6 = 0u8;
}
r_7 = r_6;
}
r_8 = r_7;
}
r_9 = r_8;
}
r_10 = r_9;
}
r_11 = r_10;
}
return r_11;
}

pub fn k_strata_kernel_json_decodes_types_Capabil_1aa9cebe(mut a0: Arc<str>) -> u8 {
return 1u8;
}

pub fn k_strata_kernel_json_decodes_types_DigestP_acf69dd7(mut a0: Arc<str>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut r_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("weekly"));
if (t_0) != 0 {
r_3 = 1u8;
} else {
t_1 = k_std_eq_str_3d2bf7a2_u(a0, Arc::<str>::from("daily"));
if (t_1) != 0 {
r_2 = 1u8;
} else {
r_2 = 0u8;
}
r_3 = r_2;
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Display_5635d1f5(mut a0: Arc<str>) -> u8 {
return 1u8;
}

pub fn k_strata_kernel_json_decodes_types_Domain_45012ef4(mut a0: Arc<str>) -> u8 {
return 1u8;
}

pub fn k_strata_kernel_json_decodes_types_EmailAd_55101658(mut a0: Arc<str>) -> u8 {
return 1u8;
}

pub fn k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b(mut a0: Arc<str>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut r_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("least-first"));
if (t_0) != 0 {
r_3 = 1u8;
} else {
t_1 = k_std_eq_str_3d2bf7a2_u(a0, Arc::<str>::from("greatest-first"));
if (t_1) != 0 {
r_2 = 1u8;
} else {
r_2 = 0u8;
}
r_3 = r_2;
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_LedgerP_cb93af77(mut a0: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_Result_6fd7a52f = Tstrata_types_Result_6fd7a52f::__nm_zero();
let mut v_1: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_LedgerPoolName_new_6ca8aa04(a0);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6fd7a52f::C0(__f0) => {
v_1 = __f0.clone();
r_3 = 1u8;
}
__nm_Tstrata_types_Result_6fd7a52f::C1(__f0) => {
v_2 = __f0.clone();
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_LedgerP_d4142bc4(mut a0: Arc<str>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut r_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("month"));
if (t_0) != 0 {
r_7 = 1u8;
} else {
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("week"));
if (t_1) != 0 {
r_6 = 1u8;
} else {
t_2 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("day"));
if (t_2) != 0 {
r_5 = 1u8;
} else {
t_3 = k_std_eq_str_3d2bf7a2_u(a0, Arc::<str>::from("hour"));
if (t_3) != 0 {
r_4 = 1u8;
} else {
r_4 = 0u8;
}
r_5 = r_4;
}
r_6 = r_5;
}
r_7 = r_6;
}
return r_7;
}

pub fn k_strata_kernel_json_decodes_types_LedgerU_b7cfc1ad(mut a0: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_Result_46ef12a2 = Tstrata_types_Result_46ef12a2::__nm_zero();
let mut v_1: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_LedgerUnit_new_c8a82c08(a0);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_46ef12a2::C0(__f0) => {
v_1 = __f0.clone();
r_3 = 1u8;
}
__nm_Tstrata_types_Result_46ef12a2::C1(__f0) => {
v_2 = __f0.clone();
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Message_b9d39e28(mut a0: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_Result_16813634 = Tstrata_types_Result_16813634::__nm_zero();
let mut v_1: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_MessageCategoryId_ne_9cf1ded2(a0);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_16813634::C0(__f0) => {
v_1 = __f0.clone();
r_3 = 1u8;
}
__nm_Tstrata_types_Result_16813634::C1(__f0) => {
v_2 = __f0.clone();
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Message_f6a1393d(mut a0: Arc<str>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
let mut r_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("promotional"));
if (t_0) != 0 {
r_5 = 1u8;
} else {
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("transactional"));
if (t_1) != 0 {
r_4 = 1u8;
} else {
t_2 = k_std_eq_str_3d2bf7a2_u(a0, Arc::<str>::from("required"));
if (t_2) != 0 {
r_3 = 1u8;
} else {
r_3 = 0u8;
}
r_4 = r_3;
}
r_5 = r_4;
}
return r_5;
}

pub fn k_strata_kernel_json_decodes_types_Notific_8c60218f(mut a0: Arc<str>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut r_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("inbox"));
if (t_0) != 0 {
r_3 = 1u8;
} else {
t_1 = k_std_eq_str_3d2bf7a2_u(a0, Arc::<str>::from("mail"));
if (t_1) != 0 {
r_2 = 1u8;
} else {
r_2 = 0u8;
}
r_3 = r_2;
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Notific_c1e6d674(mut a0: Arc<str>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
let mut r_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("digest"));
if (t_0) != 0 {
r_5 = 1u8;
} else {
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("off"));
if (t_1) != 0 {
r_4 = 1u8;
} else {
t_2 = k_std_eq_str_3d2bf7a2_u(a0, Arc::<str>::from("on"));
if (t_2) != 0 {
r_3 = 1u8;
} else {
r_3 = 0u8;
}
r_4 = r_3;
}
r_5 = r_4;
}
return r_5;
}

pub fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69(mut a0: Arc<str>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut r_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("delete"));
if (t_0) != 0 {
r_7 = 1u8;
} else {
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("update"));
if (t_1) != 0 {
r_6 = 1u8;
} else {
t_2 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("create"));
if (t_2) != 0 {
r_5 = 1u8;
} else {
t_3 = k_std_eq_str_3d2bf7a2_u(a0, Arc::<str>::from("read"));
if (t_3) != 0 {
r_4 = 1u8;
} else {
r_4 = 0u8;
}
r_5 = r_4;
}
r_6 = r_5;
}
r_7 = r_6;
}
return r_7;
}

pub fn k_strata_kernel_json_decodes_types_ObjectT_f3e1f430(mut a0: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(a0);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_1 = __f0.clone();
r_3 = 1u8;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_2 = __f0.clone();
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf(mut a0: Arc<str>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
let mut r_13: u8 = 0u8;
let mut r_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
let mut r_16: u8 = 0u8;
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
let mut r_23: u8 = 0u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("other"));
if (t_0) != 0 {
r_23 = 1u8;
} else {
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("file"));
if (t_1) != 0 {
r_22 = 1u8;
} else {
t_2 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("free-text"));
if (t_2) != 0 {
r_21 = 1u8;
} else {
t_3 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("special-category"));
if (t_3) != 0 {
r_20 = 1u8;
} else {
t_4 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("financial"));
if (t_4) != 0 {
r_19 = 1u8;
} else {
t_5 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("location"));
if (t_5) != 0 {
r_18 = 1u8;
} else {
t_6 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("date-of-birth"));
if (t_6) != 0 {
r_17 = 1u8;
} else {
t_7 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("identifier"));
if (t_7) != 0 {
r_16 = 1u8;
} else {
t_8 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("postal-address"));
if (t_8) != 0 {
r_15 = 1u8;
} else {
t_9 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("phone-number"));
if (t_9) != 0 {
r_14 = 1u8;
} else {
t_10 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("email-address"));
if (t_10) != 0 {
r_13 = 1u8;
} else {
t_11 = k_std_eq_str_3d2bf7a2_u(a0, Arc::<str>::from("name"));
if (t_11) != 0 {
r_12 = 1u8;
} else {
r_12 = 0u8;
}
r_13 = r_12;
}
r_14 = r_13;
}
r_15 = r_14;
}
r_16 = r_15;
}
r_17 = r_16;
}
r_18 = r_17;
}
r_19 = r_18;
}
r_20 = r_19;
}
r_21 = r_20;
}
r_22 = r_21;
}
r_23 = r_22;
}
return r_23;
}

pub fn k_strata_kernel_json_decodes_types_Princip_703f2730(mut a0: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_Result_a974e693 = Tstrata_types_Result_a974e693::__nm_zero();
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_PrincipalId_new_005520f9(a0);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a974e693::C0(__f0) => {
v_1 = __f0.clone();
r_3 = 1u8;
}
__nm_Tstrata_types_Result_a974e693::C1(__f0) => {
v_2 = __f0.clone();
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Product_5ebed97a(mut a0: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_Result_5f6c40d2 = Tstrata_types_Result_5f6c40d2::__nm_zero();
let mut v_1: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_ProductId_new_fad5771e(a0);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5f6c40d2::C0(__f0) => {
v_1 = __f0.clone();
r_3 = 1u8;
}
__nm_Tstrata_types_Result_5f6c40d2::C1(__f0) => {
v_2 = __f0.clone();
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Registr_e15be195(mut a0: Arc<str>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut r_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("closed"));
if (t_0) != 0 {
r_3 = 1u8;
} else {
t_1 = k_std_eq_str_3d2bf7a2_u(a0, Arc::<str>::from("open"));
if (t_1) != 0 {
r_2 = 1u8;
} else {
r_2 = 0u8;
}
r_3 = r_2;
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_RoleId_5a48a42b(mut a0: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_Result_6609bc17 = Tstrata_types_Result_6609bc17::__nm_zero();
let mut v_1: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_RoleId_new_e9c8ab63(a0);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6609bc17::C0(__f0) => {
v_1 = __f0.clone();
r_3 = 1u8;
}
__nm_Tstrata_types_Result_6609bc17::C1(__f0) => {
v_2 = __f0.clone();
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_SendCha_dc60b219(mut a0: Arc<str>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
let mut r_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("both"));
if (t_0) != 0 {
r_5 = 1u8;
} else {
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), Arc::<str>::from("inbox"));
if (t_1) != 0 {
r_4 = 1u8;
} else {
t_2 = k_std_eq_str_3d2bf7a2_u(a0, Arc::<str>::from("mail"));
if (t_2) != 0 {
r_3 = 1u8;
} else {
r_3 = 0u8;
}
r_4 = r_3;
}
r_5 = r_4;
}
return r_5;
}

pub fn k_strata_kernel_json_decodes_types_Setting_e79e50ce(mut a0: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_Result_05a957b3 = Tstrata_types_Result_05a957b3::__nm_zero();
let mut v_1: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_SettingId_new_27e44e8a(a0);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_05a957b3::C0(__f0) => {
v_1 = __f0.clone();
r_3 = 1u8;
}
__nm_Tstrata_types_Result_05a957b3::C1(__f0) => {
v_2 = __f0.clone();
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_TeamId_39487081(mut a0: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_Result_a3385c0e = Tstrata_types_Result_a3385c0e::__nm_zero();
let mut v_1: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_TeamId_new_a5683375(a0);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3385c0e::C0(__f0) => {
v_1 = __f0.clone();
r_3 = 1u8;
}
__nm_Tstrata_types_Result_a3385c0e::C1(__f0) => {
v_2 = __f0.clone();
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Templat_0ce7b77b(mut a0: Arc<str>) -> u8 {
return 1u8;
}

pub fn k_strata_kernel_json_decodes_types_Url_4a415b4e(mut a0: Arc<str>) -> u8 {
return 1u8;
}

pub fn k_strata_kernel_json_decodes_types_Workflo_a8c3d99c(mut a0: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_Result_0b321b9f = Tstrata_types_Result_0b321b9f::__nm_zero();
let mut v_1: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_WorkflowId_new_3c628c64(a0);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0b321b9f::C0(__f0) => {
v_1 = __f0.clone();
r_3 = 1u8;
}
__nm_Tstrata_types_Result_0b321b9f::C1(__f0) => {
v_2 = __f0.clone();
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_escape_to_a41e4b36_u(mut a0: Arc<Vec<u8>>, mut a1: Arc<str>) -> Arc<Vec<u8>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Big = Big::default();
let mut x_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_12: u8 = 0u8;
let mut t_13: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_14: u8 = 0u8;
let mut t_15: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_16: u8 = 0u8;
let mut t_17: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_18: u8 = 0u8;
let mut t_19: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_20: u8 = 0u8;
let mut t_21: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_22: u8 = 0u8;
let mut t_23: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_24: u8 = 0u8;
let mut t_25: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut r_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut r_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut r_40: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut r_41: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut r_42: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut r_43: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut r_44: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut r_45: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut r_46: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut r_47: Arc<Vec<u8>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu(((__nm_sblen(&*(a1.clone()))) as u128));
t_2 = k_std_array_range_b5e8a0dd_u(t_0, t_1);
t_3 = a0;
t_5 = 0u64;
t_6 = (t_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.json.escape_to");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_2[__nm_ix(t_5)].clone();
t_8 = __nm_bofu(((__nm_sblen(&*(a1.clone()))) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_4.clone())))) != 0 {
__nm_fail("strata.kernel.json.escape_to", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
x_9 = __nm_sbat(&*(a1.clone()), ((__nm_btos(t_4)) as u64));
t_10 = (((x_9) == (34u8)) as u8);
if (t_10) != 0 {
t_11 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_47 = { let mut __t = t_11; let __v = 34u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
t_12 = (((x_9) == (92u8)) as u8);
if (t_12) != 0 {
t_13 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_46 = { let mut __t = t_13; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
t_14 = (((x_9) == (8u8)) as u8);
if (t_14) != 0 {
t_15 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_45 = { let mut __t = t_15; let __v = 98u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
t_16 = (((x_9) == (12u8)) as u8);
if (t_16) != 0 {
t_17 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_44 = { let mut __t = t_17; let __v = 102u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
t_18 = (((x_9) == (10u8)) as u8);
if (t_18) != 0 {
t_19 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_43 = { let mut __t = t_19; let __v = 110u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
t_20 = (((x_9) == (13u8)) as u8);
if (t_20) != 0 {
t_21 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_42 = { let mut __t = t_21; let __v = 114u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
t_22 = (((x_9) == (9u8)) as u8);
if (t_22) != 0 {
t_23 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_41 = { let mut __t = t_23; let __v = 116u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
t_24 = (((x_9) < (32u8)) as u8);
if (t_24) != 0 {
t_25 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
t_26 = { let mut __t = t_25; let __v = 117u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
t_27 = { let mut __t = t_26; let __v = 48u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
t_28 = { let mut __t = t_27; let __v = 48u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
if ((((4u8) >= (8u8)) as u8)) != 0 {
__nm_fail("strata.kernel.json.escape_to", &*(Arc::<str>::from("shift amount out of range")));
} else {
}
t_29 = (x_9).wrapping_shr((4u8) as u32);
if ((((4u8) >= (8u8)) as u8)) != 0 {
__nm_fail("strata.kernel.json.escape_to", &*(Arc::<str>::from("shift amount out of range")));
} else {
}
t_30 = (x_9).wrapping_shr((4u8) as u32);
t_31 = (((t_30) < (10u8)) as u8);
if (t_31) != 0 {
r_32 = 48u8;
} else {
r_32 = 87u8;
}
t_33 = (t_29).wrapping_add(r_32);
t_34 = { let mut __t = t_28; let __v = t_33; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
t_35 = ((x_9) & (15u8));
t_36 = ((x_9) & (15u8));
t_37 = (((t_36) < (10u8)) as u8);
if (t_37) != 0 {
r_38 = 48u8;
} else {
r_38 = 87u8;
}
t_39 = (t_35).wrapping_add(r_38);
r_40 = { let mut __t = t_34; let __v = t_39; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
r_40 = { let mut __t = t_3; let __v = x_9; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
}
r_41 = r_40;
}
r_42 = r_41;
}
r_43 = r_42;
}
r_44 = r_43;
}
r_45 = r_44;
}
r_46 = r_45;
}
r_47 = r_46;
}
t_3 = r_47;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_json_from_str_23ac16b2(mut a0: Arc<str>) -> Tstrata_types_Result_9fb7268b {
let mut t_0: Tstd_Result_84f52bec = Tstd_Result_84f52bec::__nm_zero();
let mut v_1: Tstd_json_Value = Tstd_json_Value::__nm_zero();
let mut t_2: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_3: Tstd_json_Error = Tstd_json_Error::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut r_5: Tstrata_types_Result_9fb7268b = Tstrata_types_Result_9fb7268b::__nm_zero();
t_0 = k_std_json_parse_885eab89(a0);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Result_84f52bec::C0(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_json_of_std_287cb633(v_1);
r_5 = Tstrata_types_Result_9fb7268b { v: Arc::new(__nm_Tstrata_types_Result_9fb7268b::C0(t_2)) };
}
__nm_Tstd_Result_84f52bec::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_std_json_error_text_30cf8c79(v_3);
r_5 = Tstrata_types_Result_9fb7268b { v: Arc::new(__nm_Tstrata_types_Result_9fb7268b::C1(t_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_json_i64_7274323c(mut a0: i64) -> Tstrata_types_Json {
let mut t_0: Big = Big::default();
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = __nm_bofs(((a0) as i128));
t_1 = __nm_bdec(t_0);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_1)) };
}

pub fn k_strata_kernel_json_key_6b191010(mut a0: Tstrata_types_Json) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
let mut v_1: u8 = 0u8;
let mut r_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut r_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_8: Arc<str> = Arc::<str>::from("");
let mut r_9: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
__nm_fail("strata.kernel.json.key", &*(Arc::<str>::from("key must be a string")));
r_9 = r_0;
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_1 = __f0.clone();
__nm_fail("strata.kernel.json.key", &*(Arc::<str>::from("key must be a string")));
r_9 = r_2;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_3 = __f0.clone();
r_9 = v_3;
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_4 = __f0.clone();
r_9 = v_4;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_5 = __f0.clone();
__nm_fail("strata.kernel.json.key", &*(Arc::<str>::from("key must be a string")));
r_9 = r_6;
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_7 = __f0.clone();
__nm_fail("strata.kernel.json.key", &*(Arc::<str>::from("key must be a string")));
r_9 = r_8;
}
_ => {
__nm_trap();
}
}
}
return r_9;
}

pub fn k_strata_kernel_json_map_089c358e_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>, mut a2: Tstd_Map_7ba94ddd) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_a322c2ae(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_4ec21cea_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>, mut a2: Tstd_Map_43abfc77) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_72a575c4(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_of_std_287cb633(mut a0: Tstd_json_Value) -> Tstrata_types_Json {
let mut v_0: u8 = 0u8;
let mut v_1: Tstd_json_Number = Tstd_json_Number::__nm_zero();
let mut v_2: u64 = 0u64;
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Big = Big::default();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut v_6: i64 = 0i64;
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Big = Big::default();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut v_10: f64 = 0.0f64;
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut r_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Arc<Vec<Tstd_json_Value>> = Arc::new(Vec::new());
let mut t_16: Arc<dyn Fn(Tstd_json_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_json_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_json_Value) -> Tstrata_types_Json>);
let mut t_17: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut v_21: Tstd_Map_17adf611 = Tstd_Map_17adf611::__nm_zero();
let mut t_22: Arc<Vec<Tstd_Tuple2_1fa7a4d5>> = Arc::new(Vec::new());
let mut t_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Tstd_Tuple2_1fa7a4d5 = Tstd_Tuple2_1fa7a4d5::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Tstd_json_Value = Tstd_json_Value::__nm_zero();
let mut t_32: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_33: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_json_Value::C0 => {
r_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_json_Value::C1(__f0) => {
v_0 = __f0.clone();
r_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(v_0)) };
}
__nm_Tstd_json_Value::C2(__f0) => {
v_1 = __f0.clone();
{ let __nm_s = v_1;
match &*__nm_s.v {
__nm_Tstd_json_Number::C0(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
t_4 = __nm_bofu(((v_2) as u128));
t_5 = __nm_bdec(t_4);
r_13 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_5)) };
}
__nm_Tstd_json_Number::C1(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
t_8 = __nm_bofs(((v_6) as i128));
t_9 = __nm_bdec(t_8);
r_13 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_9)) };
}
__nm_Tstd_json_Number::C2(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
t_12 = k_std_json_f64_text_d68158e4(v_10);
r_13 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_12)) };
}
_ => {
__nm_trap();
}
}
}
r_33 = r_13;
}
__nm_Tstd_json_Value::C3(__f0) => {
v_14 = __f0.clone();
r_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_14)) };
}
__nm_Tstd_json_Value::C4(__f0) => {
v_15 = __f0.clone();
t_16 = { (Arc::new(move |_a0: Tstd_json_Value| -> Tstrata_types_Json { k_strata_kernel_json_of_std_287cb633(_a0) }) as Arc<dyn Fn(Tstd_json_Value) -> Tstrata_types_Json>) };
t_17 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_18 = 0u64;
t_19 = (v_15.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.json.of_std");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
{ let __v = (&*(t_16.clone()))(v_15[__nm_ix(t_18)].clone()); __nm_push("strata.kernel.json.of_std", &mut t_17, __v); }
t_18 = (t_18).wrapping_add(1u64);
}
r_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_17)) };
}
__nm_Tstd_json_Value::C5(__f0) => {
v_21 = __f0.clone();
t_22 = k_std_map_entries_aac2429e(v_21);
t_23 = k_std_map_empty_0cbb3f3c();
t_24 = t_23;
t_26 = 0u64;
t_27 = (t_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.json.of_std");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_22[__nm_ix(t_26)].clone();
t_29 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_30 = t_25.f_0.clone();
t_31 = t_25.f_1.clone();
t_32 = k_strata_kernel_json_of_std_287cb633(t_31);
t_24 = k_std_map_insert_a965dc39_u(t_29, t_24, t_30, t_32);
t_26 = (t_26).wrapping_add(1u64);
}
r_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_24)) };
}
_ => {
__nm_trap();
}
}
}
return r_33;
}

pub fn k_strata_kernel_json_str_a5e0b490(mut a0: Arc<str>) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a0)) };
}

pub fn k_strata_kernel_json_str_array_aed2592a_u(mut a0: Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>, mut a1: Arc<Vec<Tstrata_types_Value>>) -> Arc<str> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
t_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.str.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.str.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return k_strata_kernel_json_str_join_b483ab00_u(t_0, Arc::<str>::from("["), Arc::<str>::from("]"));
}

pub fn k_strata_kernel_json_str_join_b483ab00_u(mut a0: Arc<Vec<Arc<str>>>, mut a1: Arc<str>, mut a2: Arc<str>) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut t_5: u8 = 0u8;
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut r_7: Arc<str> = Arc::<str>::from("");
let mut x_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
t_0 = Arc::<str>::from("");
t_2 = 0u64;
t_3 = (a0.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.json.str.join");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a0[__nm_ix(t_2)].clone();
t_5 = __nm_seq(&*(t_0.clone()), &*(Arc::<str>::from("")));
if (t_5) != 0 {
r_7 = t_1;
} else {
t_6 = __nm_cat(&*(t_0), &*(Arc::<str>::from(",")));
r_7 = __nm_cat(&*(t_6), &*(t_1));
}
t_0 = r_7;
t_2 = (t_2).wrapping_add(1u64);
}
x_8 = t_0;
t_9 = __nm_cat(&*(a1), &*(x_8));
return __nm_cat(&*(t_9), &*(a2));
}

pub fn k_strata_kernel_json_str_map_96923a8a_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>, mut a2: Tstd_Map_53439446) -> Arc<str> {
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_12: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> Arc<str>>);
let mut t_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
t_0 = k_std_map_entries_53c3aff2(a2);
t_12 = { let __c0 = a0; let __c1 = a1; (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> Arc<str> { k_strata_kernel_json_str_map_96923a8a_u_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> Arc<str>>) };
t_13 = Arc::new(Vec::<Arc<str>>::new());
t_14 = 0u64;
t_15 = (t_0.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.str.map");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
{ let __v = (&*(t_12.clone()))(t_0[__nm_ix(t_14)].clone()); __nm_push("strata.kernel.json.str.map", &mut t_13, __v); }
t_14 = (t_14).wrapping_add(1u64);
}
return k_strata_kernel_json_str_join_b483ab00_u(t_13, Arc::<str>::from("{"), Arc::<str>::from("}"));
}

pub fn k_strata_kernel_json_str_map_96923a8a_u_l_1(mut cp_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut cp_9: Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>, mut a0: Tstd_Tuple2_dbd99d95) -> Arc<str> {
let mut t_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
t_3 = a0.f_0.clone();
t_4 = (&*(cp_2))(t_3);
t_5 = k_strata_kernel_json_key_6b191010(t_4);
t_6 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_5)) };
t_7 = k_strata_kernel_json_text_9f83c7e0(t_6);
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(":")));
t_10 = a0.f_1.clone();
t_11 = (&*(cp_9))(t_10);
return __nm_cat(&*(t_8), &*(t_11));
}

pub fn k_strata_kernel_json_str_types_ObjectTypeI_9c4fc3ab(mut a0: Tstrata_types_ObjectTypeId) -> Arc<str> {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_1 = a0.f_0.clone();
return k_strata_kernel_json_str_via_633b9aef_u(t_0, t_1);
}

pub fn k_strata_kernel_json_str_types_PrincipalId_464e2c8e(mut a0: Tstrata_types_PrincipalId) -> Arc<str> {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_1 = a0.f_0.clone();
return k_strata_kernel_json_str_via_633b9aef_u(t_0, t_1);
}

pub fn k_strata_kernel_json_str_types_RecordId_d5579923(mut a0: Tstrata_types_RecordId) -> Arc<str> {
let mut t_0: Arc<dyn Fn(u64) -> Tstrata_types_Json> = (Arc::new(|_p0: u64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>);
let mut t_1: u64 = 0u64;
t_0 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
t_1 = a0.f_0.clone();
return k_strata_kernel_json_str_via_557ae7ec_u(t_0, t_1);
}

pub fn k_strata_kernel_json_str_types_Record_07f4e56f(mut a0: Tstrata_types_Record) -> Arc<str> {
let mut x_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut x_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut x_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(u64) -> Tstrata_types_Json> = (Arc::new(|_p0: u64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>);
let mut t_10: u64 = 0u64;
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut x_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<str>>);
let mut t_15: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut x_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_19: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut x_22: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_23: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut x_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_28: Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>);
let mut t_29: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut x_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
x_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_json_str_types_RecordId_d5579923(t_1);
t_3 = __nm_cat(&*(Arc::<str>::from("\"id\":")), &*(t_2));
x_4 = { let mut __t = x_0; let __v = t_3; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_json_str_types_ObjectTypeI_9c4fc3ab(t_5);
t_7 = __nm_cat(&*(Arc::<str>::from("\"object\":")), &*(t_6));
x_8 = { let mut __t = x_4; let __v = t_7; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_9 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_via_557ae7ec_u(t_9, t_10);
t_12 = __nm_cat(&*(Arc::<str>::from("\"version\":")), &*(t_11));
x_13 = { let mut __t = x_8; let __v = t_12; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_14 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<str> { k_strata_kernel_json_str_types_PrincipalId_464e2c8e(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<str>>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_json_str_option_d6342559_u(t_14, t_15);
t_17 = __nm_cat(&*(Arc::<str>::from("\"created_by\":")), &*(t_16));
x_18 = { let mut __t = x_13; let __v = t_17; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_19 = a0.f_4.clone();
t_20 = k_strata_kernel_json_str_types_Timestamp_321239bf(t_19);
t_21 = __nm_cat(&*(Arc::<str>::from("\"created_at\":")), &*(t_20));
x_22 = { let mut __t = x_18; let __v = t_21; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_23 = a0.f_5.clone();
t_24 = k_strata_kernel_json_str_types_Timestamp_321239bf(t_23);
t_25 = __nm_cat(&*(Arc::<str>::from("\"updated_at\":")), &*(t_24));
x_26 = { let mut __t = x_22; let __v = t_25; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_27 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_28 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<str> { k_strata_kernel_json_str_types_Value_7f808bc4(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>) };
t_29 = a0.f_6.clone();
t_30 = k_strata_kernel_json_str_map_96923a8a_u(t_27, t_28, t_29);
t_31 = __nm_cat(&*(Arc::<str>::from("\"fields\":")), &*(t_30));
x_32 = { let mut __t = x_26; let __v = t_31; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
return k_strata_kernel_json_str_join_b483ab00_u(x_32, Arc::<str>::from("{"), Arc::<str>::from("}"));
}

pub fn k_strata_kernel_json_str_types_Timestamp_321239bf(mut a0: Tstrata_types_Timestamp) -> Arc<str> {
let mut t_0: Arc<dyn Fn(i64) -> Tstrata_types_Json> = (Arc::new(|_p0: i64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>);
let mut t_1: i64 = 0i64;
t_0 = { (Arc::new(move |_a0: i64| -> Tstrata_types_Json { k_strata_kernel_json_i64_7274323c(_a0) }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>) };
t_1 = a0.f_0.clone();
return k_strata_kernel_json_str_via_a1ced0dd_u(t_0, t_1);
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4(mut a0: Tstrata_types_Value) -> Arc<str> {
let mut v_0: u8 = 0u8;
let mut t_1: Arc<dyn Fn(u8) -> Tstrata_types_Json> = (Arc::new(|_p0: u8| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u8) -> Tstrata_types_Json>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: i64 = 0i64;
let mut t_5: Arc<dyn Fn(i64) -> Tstrata_types_Json> = (Arc::new(|_p0: i64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut v_12: i64 = 0i64;
let mut t_13: Arc<dyn Fn(i64) -> Tstrata_types_Json> = (Arc::new(|_p0: i64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>);
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut v_16: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_20: Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>);
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut r_23: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_23 = Arc::<str>::from("\"Null\"");
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: u8| -> Tstrata_types_Json { k_strata_kernel_json_bool_34b91b0e(_a0) }) as Arc<dyn Fn(u8) -> Tstrata_types_Json>) };
t_2 = k_strata_kernel_json_str_via_eee8bc13_u(t_1, v_0);
t_3 = __nm_cat(&*(Arc::<str>::from("{\"Bool\":")), &*(t_2));
r_23 = __nm_cat(&*(t_3), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_4 = __f0.clone();
t_5 = { (Arc::new(move |_a0: i64| -> Tstrata_types_Json { k_strata_kernel_json_i64_7274323c(_a0) }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>) };
t_6 = k_strata_kernel_json_str_via_a1ced0dd_u(t_5, v_4);
t_7 = __nm_cat(&*(Arc::<str>::from("{\"Int\":")), &*(t_6));
r_23 = __nm_cat(&*(t_7), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_8 = __f0.clone();
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_10 = k_strata_kernel_json_str_via_633b9aef_u(t_9, v_8);
t_11 = __nm_cat(&*(Arc::<str>::from("{\"Str\":")), &*(t_10));
r_23 = __nm_cat(&*(t_11), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: i64| -> Tstrata_types_Json { k_strata_kernel_json_i64_7274323c(_a0) }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>) };
t_14 = k_strata_kernel_json_str_via_a1ced0dd_u(t_13, v_12);
t_15 = __nm_cat(&*(Arc::<str>::from("{\"Time\":")), &*(t_14));
r_23 = __nm_cat(&*(t_15), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_16 = __f0.clone();
t_17 = k_strata_kernel_json_str_types_RecordId_d5579923(v_16);
t_18 = __nm_cat(&*(Arc::<str>::from("{\"Ref\":")), &*(t_17));
r_23 = __nm_cat(&*(t_18), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_19 = __f0.clone();
t_20 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<str> { k_strata_kernel_json_str_types_Value_7f808bc4(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>) };
t_21 = k_strata_kernel_json_str_array_aed2592a_u(t_20, v_19);
t_22 = __nm_cat(&*(Arc::<str>::from("{\"List\":")), &*(t_21));
r_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from("}")));
}
_ => {
__nm_trap();
}
}
}
return r_23;
}

pub fn k_strata_kernel_json_str_via_557ae7ec_u(mut a0: Arc<dyn Fn(u64) -> Tstrata_types_Json>, mut a1: u64) -> Arc<str> {
let mut t_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_json_str_via_633b9aef_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<str>) -> Arc<str> {
let mut t_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_json_str_via_a1ced0dd_u(mut a0: Arc<dyn Fn(i64) -> Tstrata_types_Json>, mut a1: i64) -> Arc<str> {
let mut t_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_json_str_via_eee8bc13_u(mut a0: Arc<dyn Fn(u8) -> Tstrata_types_Json>, mut a1: u8) -> Arc<str> {
let mut t_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_json_text_9f83c7e0(mut a0: Tstrata_types_Json) -> Arc<str> {
let mut t_0: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<u8>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<u8>::new());
t_1 = k_strata_kernel_json_text_to_21d367a0_u(a0, t_0);
t_2 = k_std_unicode_bytes_of_93048f3a(t_1);
if (((((std::str::from_utf8(&*(t_2.clone())).is_ok() as u8)) == (0u8)) as u8)) != 0 {
__nm_fail("strata.kernel.json.text", &*(Arc::<str>::from("str.ofBytes: not valid UTF-8")));
} else {
}
return (match std::str::from_utf8(&*(t_2)) { Ok(__nm_s) => { __nm_alloc(__nm_s.len()); Arc::<str>::from(__nm_s) }, Err(_) => __nm_trap() });
}

pub fn k_strata_kernel_json_text_to_21d367a0_u(mut a0: Tstrata_types_Json, mut a1: Arc<Vec<u8>>) -> Arc<Vec<u8>> {
let mut t_0: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut v_1: u8 = 0u8;
let mut t_2: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut r_4: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut v_10: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut r_23: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut x_24: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut v_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_26: Arc<Vec<Tstd_Tuple2_10f8778a>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_29: Tstd_Tuple2_10f8778a = Tstd_Tuple2_10f8778a::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut r_39: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut x_40: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_41: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_42: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut r_47: Arc<Vec<u8>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
t_0 = k_std_str_bytes_33c0a508(Arc::<str>::from("null"));
r_47 = k_std_array_concat_83910b24_u(a1, t_0);
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_1 = __f0.clone();
if (v_1) != 0 {
t_2 = k_std_str_bytes_33c0a508(Arc::<str>::from("true"));
r_4 = k_std_array_concat_83910b24_u(a1, t_2);
} else {
t_3 = k_std_str_bytes_33c0a508(Arc::<str>::from("false"));
r_4 = k_std_array_concat_83910b24_u(a1, t_3);
}
r_47 = r_4;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_5 = __f0.clone();
t_6 = k_std_str_bytes_33c0a508(v_5);
r_47 = k_std_array_concat_83910b24_u(a1, t_6);
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_7 = __f0.clone();
t_8 = { let mut __t = a1; let __v = 34u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_9 = k_strata_kernel_json_escape_to_a41e4b36_u(t_8, v_7);
r_47 = { let mut __t = t_9; let __v = 34u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_10 = __f0.clone();
t_11 = { let mut __t = a1; let __v = 91u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_12 = t_11;
t_14 = 0u64;
t_15 = (v_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.text_to");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = v_10[__nm_ix(t_14)].clone();
t_17 = __nm_bofu((((t_12.len() as u64)) as u128));
t_18 = Big::S(1i64);
t_19 = __nm_bsub(t_17, t_18);
t_20 = __nm_bofu((((t_12.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.text_to", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_21 = t_12[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
t_22 = (((t_21) == (91u8)) as u8);
if (t_22) != 0 {
r_23 = t_12;
} else {
r_23 = { let mut __t = t_12; let __v = 44u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
}
x_24 = r_23;
t_12 = k_strata_kernel_json_text_to_21d367a0_u(t_13, x_24);
t_14 = (t_14).wrapping_add(1u64);
}
r_47 = { let mut __t = t_12; let __v = 93u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_25 = __f0.clone();
t_26 = k_std_map_entries_cdcfb600(v_25);
t_27 = { let mut __t = a1; let __v = 123u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.json.text_to");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_26[__nm_ix(t_30)].clone();
t_33 = __nm_bofu((((t_28.len() as u64)) as u128));
t_34 = Big::S(1i64);
t_35 = __nm_bsub(t_33, t_34);
t_36 = __nm_bofu((((t_28.len() as u64)) as u128));
if (((__nm_blt(t_35.clone(), Big::S(0i64))) | (__nm_ble(t_36, t_35.clone())))) != 0 {
__nm_fail("strata.kernel.json.text_to", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_37 = t_28[__nm_ix(((__nm_btos(t_35)) as u64))].clone();
t_38 = (((t_37) == (123u8)) as u8);
if (t_38) != 0 {
r_39 = t_28;
} else {
r_39 = { let mut __t = t_28; let __v = 44u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
}
x_40 = r_39;
t_41 = t_29.f_1.clone();
t_42 = { let mut __t = x_40; let __v = 34u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_43 = t_29.f_0.clone();
t_44 = k_strata_kernel_json_escape_to_a41e4b36_u(t_42, t_43);
t_45 = { let mut __t = t_44; let __v = 34u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_46 = { let mut __t = t_45; let __v = 58u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_28 = k_strata_kernel_json_text_to_21d367a0_u(t_41, t_46);
t_30 = (t_30).wrapping_add(1u64);
}
r_47 = { let mut __t = t_28; let __v = 125u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_47;
}

pub fn k_strata_kernel_json_types_AgentPolicy_768f4c28(mut a0: Tstrata_types_AgentPolicy) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_AgentPolicy::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("direct"))) };
}
__nm_Tstrata_types_AgentPolicy::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("preview"))) };
}
__nm_Tstrata_types_AgentPolicy::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("approval"))) };
}
__nm_Tstrata_types_AgentPolicy::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("deny"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_AggregateDef_b87d28b2(mut a0: Tstrata_types_AggregateDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_10: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_16: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_22: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_23: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_27: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_28: u32 = 0u32;
let mut t_29: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_34: u8 = 0u8;
let mut t_35: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_38: u32 = 0u32;
let mut t_39: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_41: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut v_42: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut t_43: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_44: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_45: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_46: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_47: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut v_48: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_49: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_50: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_51: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_52: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_AggregateId_664294fe(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_AggregateKind_7a90d894(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("kind"), t_7);
t_9 = a0.f_2.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_13 = x_8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_10);
r_13 = k_std_map_insert_a965dc39_u(t_11, x_8, Arc::<str>::from("field"), t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
t_15 = a0.f_3.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_19 = x_14;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_16 = __f0.clone();
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_16);
r_19 = k_std_map_insert_a965dc39_u(t_17, x_14, Arc::<str>::from("group_by"), t_18);
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
t_21 = a0.f_4.clone();
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_25 = x_20;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_22 = __f0.clone();
t_23 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_24 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_22);
r_25 = k_std_map_insert_a965dc39_u(t_23, x_20, Arc::<str>::from("group_by_second"), t_24);
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
t_27 = a0.f_5.clone();
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_31 = x_26;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_28 = __f0.clone();
t_29 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_30 = k_strata_kernel_json_u32_b573195b(v_28);
r_31 = k_std_map_insert_a965dc39_u(t_29, x_26, Arc::<str>::from("n"), t_30);
}
_ => {
__nm_trap();
}
}
}
x_32 = r_31;
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_34 = a0.f_6.clone();
t_35 = k_strata_kernel_json_bool_34b91b0e(t_34);
x_36 = k_std_map_insert_a965dc39_u(t_33, x_32, Arc::<str>::from("descending"), t_35);
t_37 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_38 = a0.f_7.clone();
t_39 = k_strata_kernel_json_u32_b573195b(t_38);
x_40 = k_std_map_insert_a965dc39_u(t_37, x_36, Arc::<str>::from("scan_bound"), t_39);
t_41 = a0.f_8.clone();
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
r_45 = x_40;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_44 = k_strata_kernel_json_types_TimeBucket_add7b2ff(v_42);
r_45 = k_std_map_insert_a965dc39_u(t_43, x_40, Arc::<str>::from("bucket"), t_44);
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
t_47 = a0.f_9.clone();
{ let __nm_s = t_47;
match &*__nm_s.v {
__nm_Tstd_Option_2ff8609c::C0 => {
r_51 = x_46;
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_48 = __f0.clone();
t_49 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_50 = k_strata_kernel_json_types_SummaryDecl_98a3dcd7(v_48);
r_51 = k_std_map_insert_a965dc39_u(t_49, x_46, Arc::<str>::from("maintained"), t_50);
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_52)) };
}

pub fn k_strata_kernel_json_types_AggregateId_664294fe(mut a0: Tstrata_types_AggregateId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_AggregateKind_7a90d894(mut a0: Tstrata_types_AggregateKind) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("count"))) };
}
__nm_Tstrata_types_AggregateKind::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("sum"))) };
}
__nm_Tstrata_types_AggregateKind::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("average"))) };
}
__nm_Tstrata_types_AggregateKind::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("minimum"))) };
}
__nm_Tstrata_types_AggregateKind::C4 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("maximum"))) };
}
__nm_Tstrata_types_AggregateKind::C5 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("top"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_ArithOp_14a2a37e(mut a0: Tstrata_types_ArithOp) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_ArithOp::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Add"))) };
}
__nm_Tstrata_types_ArithOp::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Sub"))) };
}
__nm_Tstrata_types_ArithOp::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Mul"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_BranchTest_f5c6328b(mut a0: Tstrata_types_BranchTest) -> Tstrata_types_Json {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_3: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_BranchTest::C0(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
x_3 = k_std_map_empty_0cbb3f3c();
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_str_a5e0b490(v_0);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, Arc::<str>::from("binding"), t_5);
t_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_6)) };
t_8 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("Found"), t_7);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_8)) };
}
__nm_Tstrata_types_BranchTest::C1(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = k_std_map_empty_0cbb3f3c();
x_12 = k_std_map_empty_0cbb3f3c();
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_Expr_91450e05(v_9);
x_15 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("expr"), t_14);
t_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_15)) };
t_17 = k_std_map_insert_a965dc39_u(t_10, t_11, Arc::<str>::from("Condition"), t_16);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_17)) };
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_json_types_CmpOp_88f73682(mut a0: Tstrata_types_CmpOp) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Eq"))) };
}
__nm_Tstrata_types_CmpOp::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Ne"))) };
}
__nm_Tstrata_types_CmpOp::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Lt"))) };
}
__nm_Tstrata_types_CmpOp::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Le"))) };
}
__nm_Tstrata_types_CmpOp::C4 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Gt"))) };
}
__nm_Tstrata_types_CmpOp::C5 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Ge"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_DurationUnit_59f13873(mut a0: Tstrata_types_DurationUnit) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_DurationUnit::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Days"))) };
}
__nm_Tstrata_types_DurationUnit::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Hours"))) };
}
__nm_Tstrata_types_DurationUnit::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Minutes"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_Expr_91450e05(mut a0: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_5: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_16: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_25: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_26: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_27: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_28: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_29: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_33: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_34: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_35: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_36: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_37: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_38: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_39: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_41: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_42: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_43: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_45: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_46: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_47: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_48: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_49: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_50: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_51: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_52: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_53: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_54: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_55: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_56: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_57: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_59: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_60: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_61: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_62: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_63: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_64: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_65: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_66: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_67: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_68: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_69: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_70: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_72: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_73: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_74: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_75: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_76: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_77: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_78: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_79: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_80: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_81: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_82: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_83: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_84: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_85: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_86: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_87: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_88: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_89: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_90: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_91: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_92: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_93: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_94: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_95: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_96: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_98: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_99: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_100: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_101: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_102: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_103: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_104: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_105: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_106: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_107: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_108: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_110: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_111: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_112: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_113: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_114: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_115: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_116: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_117: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_118: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_119: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_120: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_121: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_122: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_123: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_124: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_125: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_126: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_127: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_128: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_129: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_130: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_131: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_132: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_133: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_134: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_135: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_136: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_137: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_138: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_139: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_140: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_141: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_142: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_143: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_144: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_145: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_146: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_147: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_148: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_149: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_150: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_151: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_152: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_153: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_154: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_155: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_156: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_157: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_158: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_159: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_160: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_161: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_162: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_163: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_164: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_165: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_166: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_167: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_168: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_169: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_170: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_171: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_172: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_173: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_174: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_175: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_176: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_177: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_178: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_179: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_180: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_181: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_182: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_183: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_184: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_185: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_186: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_187: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_188: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_189: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_190: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_191: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_192: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_193: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_194: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_195: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_196: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_197: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_198: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_199: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_200: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_201: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_202: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_203: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_204: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_205: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_206: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_207: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_208: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_209: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_210: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_211: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_212: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_213: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_214: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_215: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_216: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_217: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
t_3 = k_strata_kernel_json_types_Value_9f8198f0(v_0);
t_4 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("Lit"), t_3);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_4)) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_std_map_empty_0cbb3f3c();
t_9 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_10 = k_strata_kernel_json_types_Scope_465ae664(v_5);
t_11 = { let mut __t = t_9; let __v = t_10; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_12 = k_strata_kernel_json_str_a5e0b490(v_6);
t_13 = { let mut __t = t_11; let __v = t_12; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_14 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_13)) };
t_15 = k_std_map_insert_a965dc39_u(t_7, t_8, Arc::<str>::from("Var"), t_14);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_15)) };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
v_18 = __f2.clone();
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = k_std_map_empty_0cbb3f3c();
t_21 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_22 = k_strata_kernel_json_types_Scope_465ae664(v_16);
t_23 = { let mut __t = t_21; let __v = t_22; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_24 = k_strata_kernel_json_str_a5e0b490(v_17);
t_25 = { let mut __t = t_23; let __v = t_24; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_26 = k_strata_kernel_json_str_a5e0b490(v_18);
t_27 = { let mut __t = t_25; let __v = t_26; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_28 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_27)) };
t_29 = k_std_map_insert_a965dc39_u(t_19, t_20, Arc::<str>::from("Through"), t_28);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_29)) };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_30 = __f0.clone();
t_31 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_32 = k_std_map_empty_0cbb3f3c();
t_33 = k_strata_kernel_json_str_a5e0b490(v_30);
t_34 = k_std_map_insert_a965dc39_u(t_31, t_32, Arc::<str>::from("Param"), t_33);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_34)) };
}
__nm_Tstrata_types_Expr::C4 => {
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Now"))) };
}
__nm_Tstrata_types_Expr::C5 => {
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Principal"))) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_35 = __f0.clone();
t_36 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_37 = k_std_map_empty_0cbb3f3c();
t_38 = k_strata_kernel_json_types_RoleId_1a2b3752(v_35);
t_39 = k_std_map_insert_a965dc39_u(t_36, t_37, Arc::<str>::from("HasRole"), t_38);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_39)) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_40 = __f0.clone();
t_41 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_42 = k_std_map_empty_0cbb3f3c();
t_43 = k_strata_kernel_json_types_Expr_91450e05(v_40);
t_44 = k_std_map_insert_a965dc39_u(t_41, t_42, Arc::<str>::from("Not"), t_43);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_44)) };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_45 = __f0.clone();
t_46 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_47 = k_std_map_empty_0cbb3f3c();
t_48 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_49 = k_strata_kernel_json_array_98bedeb1_u(t_48, v_45);
t_50 = k_std_map_insert_a965dc39_u(t_46, t_47, Arc::<str>::from("And"), t_49);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_50)) };
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_51 = __f0.clone();
t_52 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_53 = k_std_map_empty_0cbb3f3c();
t_54 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_55 = k_strata_kernel_json_array_98bedeb1_u(t_54, v_51);
t_56 = k_std_map_insert_a965dc39_u(t_52, t_53, Arc::<str>::from("Or"), t_55);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_56)) };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
v_59 = __f2.clone();
t_60 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_61 = k_std_map_empty_0cbb3f3c();
t_62 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_63 = k_strata_kernel_json_types_CmpOp_88f73682(v_57);
t_64 = { let mut __t = t_62; let __v = t_63; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_65 = k_strata_kernel_json_types_Expr_91450e05(v_58);
t_66 = { let mut __t = t_64; let __v = t_65; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_67 = k_strata_kernel_json_types_Expr_91450e05(v_59);
t_68 = { let mut __t = t_66; let __v = t_67; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_69 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_68)) };
t_70 = k_std_map_insert_a965dc39_u(t_60, t_61, Arc::<str>::from("Cmp"), t_69);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_70)) };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_71 = __f0.clone();
v_72 = __f1.clone();
t_73 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_74 = k_std_map_empty_0cbb3f3c();
t_75 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_76 = k_strata_kernel_json_types_Expr_91450e05(v_71);
t_77 = { let mut __t = t_75; let __v = t_76; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_78 = k_strata_kernel_json_types_Expr_91450e05(v_72);
t_79 = { let mut __t = t_77; let __v = t_78; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_80 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_79)) };
t_81 = k_std_map_insert_a965dc39_u(t_73, t_74, Arc::<str>::from("In"), t_80);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_81)) };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_82 = __f0.clone();
t_83 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_84 = k_std_map_empty_0cbb3f3c();
t_85 = k_strata_kernel_json_types_Expr_91450e05(v_82);
t_86 = k_std_map_insert_a965dc39_u(t_83, t_84, Arc::<str>::from("IsNull"), t_85);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_86)) };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_87 = __f0.clone();
t_88 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_89 = k_std_map_empty_0cbb3f3c();
t_90 = k_strata_kernel_json_types_Expr_91450e05(v_87);
t_91 = k_std_map_insert_a965dc39_u(t_88, t_89, Arc::<str>::from("Len"), t_90);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_91)) };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_92 = __f0.clone();
t_93 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_94 = k_std_map_empty_0cbb3f3c();
t_95 = k_strata_kernel_json_types_Expr_91450e05(v_92);
t_96 = k_std_map_insert_a965dc39_u(t_93, t_94, Arc::<str>::from("Lower"), t_95);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_96)) };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
t_99 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_100 = k_std_map_empty_0cbb3f3c();
t_101 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_102 = k_strata_kernel_json_types_Expr_91450e05(v_97);
t_103 = { let mut __t = t_101; let __v = t_102; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_104 = k_strata_kernel_json_types_Expr_91450e05(v_98);
t_105 = { let mut __t = t_103; let __v = t_104; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_106 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_105)) };
t_107 = k_std_map_insert_a965dc39_u(t_99, t_100, Arc::<str>::from("Contains"), t_106);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_107)) };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_108 = __f0.clone();
v_109 = __f1.clone();
t_110 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_111 = k_std_map_empty_0cbb3f3c();
t_112 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_113 = k_strata_kernel_json_types_Expr_91450e05(v_108);
t_114 = { let mut __t = t_112; let __v = t_113; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_115 = k_strata_kernel_json_types_Expr_91450e05(v_109);
t_116 = { let mut __t = t_114; let __v = t_115; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_117 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_116)) };
t_118 = k_std_map_insert_a965dc39_u(t_110, t_111, Arc::<str>::from("StartsWith"), t_117);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_118)) };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_119 = __f0.clone();
t_120 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_121 = k_std_map_empty_0cbb3f3c();
t_122 = k_strata_kernel_json_types_Expr_91450e05(v_119);
t_123 = k_std_map_insert_a965dc39_u(t_120, t_121, Arc::<str>::from("IsSlug"), t_122);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_123)) };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_124 = __f0.clone();
t_125 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_126 = k_std_map_empty_0cbb3f3c();
t_127 = k_strata_kernel_json_types_Expr_91450e05(v_124);
t_128 = k_std_map_insert_a965dc39_u(t_125, t_126, Arc::<str>::from("Graphemes"), t_127);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_128)) };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_129 = __f0.clone();
t_130 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_131 = k_std_map_empty_0cbb3f3c();
t_132 = k_strata_kernel_json_types_Expr_91450e05(v_129);
t_133 = k_std_map_insert_a965dc39_u(t_130, t_131, Arc::<str>::from("IsEmoji"), t_132);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_133)) };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
v_136 = __f2.clone();
v_137 = __f3.clone();
t_138 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_139 = k_std_map_empty_0cbb3f3c();
t_140 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_141 = k_strata_kernel_json_types_Expr_91450e05(v_134);
t_142 = { let mut __t = t_140; let __v = t_141; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_143 = k_strata_kernel_json_types_Expr_91450e05(v_135);
t_144 = { let mut __t = t_142; let __v = t_143; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_145 = k_strata_kernel_json_types_Expr_91450e05(v_136);
t_146 = { let mut __t = t_144; let __v = t_145; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_147 = k_strata_kernel_json_types_Expr_91450e05(v_137);
t_148 = { let mut __t = t_146; let __v = t_147; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_149 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_148)) };
t_150 = k_std_map_insert_a965dc39_u(t_138, t_139, Arc::<str>::from("AncestorOf"), t_149);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_150)) };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_151 = __f0.clone();
v_152 = __f1.clone();
v_153 = __f2.clone();
t_154 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_155 = k_std_map_empty_0cbb3f3c();
t_156 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_157 = k_strata_kernel_json_types_Expr_91450e05(v_151);
t_158 = { let mut __t = t_156; let __v = t_157; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_159 = k_strata_kernel_json_types_Expr_91450e05(v_152);
t_160 = { let mut __t = t_158; let __v = t_159; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_161 = k_strata_kernel_json_types_Expr_91450e05(v_153);
t_162 = { let mut __t = t_160; let __v = t_161; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_163 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_162)) };
t_164 = k_std_map_insert_a965dc39_u(t_154, t_155, Arc::<str>::from("If"), t_163);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_164)) };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_165 = __f0.clone();
v_166 = __f1.clone();
v_167 = __f2.clone();
t_168 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_169 = k_std_map_empty_0cbb3f3c();
t_170 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_171 = k_strata_kernel_json_types_ArithOp_14a2a37e(v_165);
t_172 = { let mut __t = t_170; let __v = t_171; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_173 = k_strata_kernel_json_types_Expr_91450e05(v_166);
t_174 = { let mut __t = t_172; let __v = t_173; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_175 = k_strata_kernel_json_types_Expr_91450e05(v_167);
t_176 = { let mut __t = t_174; let __v = t_175; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_177 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_176)) };
t_178 = k_std_map_insert_a965dc39_u(t_168, t_169, Arc::<str>::from("Arith"), t_177);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_178)) };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_179 = __f0.clone();
v_180 = __f1.clone();
t_181 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_182 = k_std_map_empty_0cbb3f3c();
t_183 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_184 = k_strata_kernel_json_types_Expr_91450e05(v_179);
t_185 = { let mut __t = t_183; let __v = t_184; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_186 = k_strata_kernel_json_types_Expr_91450e05(v_180);
t_187 = { let mut __t = t_185; let __v = t_186; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_188 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_187)) };
t_189 = k_std_map_insert_a965dc39_u(t_181, t_182, Arc::<str>::from("MsBetween"), t_188);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_189)) };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_190 = __f0.clone();
v_191 = __f1.clone();
t_192 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_193 = k_std_map_empty_0cbb3f3c();
t_194 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_195 = k_strata_kernel_json_types_DurationUnit_59f13873(v_190);
t_196 = { let mut __t = t_194; let __v = t_195; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_197 = k_strata_kernel_json_types_Expr_91450e05(v_191);
t_198 = { let mut __t = t_196; let __v = t_197; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_199 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_198)) };
t_200 = k_std_map_insert_a965dc39_u(t_192, t_193, Arc::<str>::from("Duration"), t_199);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_200)) };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_201 = __f0.clone();
v_202 = __f1.clone();
t_203 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_204 = k_std_map_empty_0cbb3f3c();
t_205 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_206 = k_strata_kernel_json_types_Expr_91450e05(v_201);
t_207 = { let mut __t = t_205; let __v = t_206; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_208 = k_strata_kernel_json_types_Expr_91450e05(v_202);
t_209 = { let mut __t = t_207; let __v = t_208; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_210 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_209)) };
t_211 = k_std_map_insert_a965dc39_u(t_203, t_204, Arc::<str>::from("Concat"), t_210);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_211)) };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_212 = __f0.clone();
t_213 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_214 = k_std_map_empty_0cbb3f3c();
t_215 = k_strata_kernel_json_types_Expr_91450e05(v_212);
t_216 = k_std_map_insert_a965dc39_u(t_213, t_214, Arc::<str>::from("Text"), t_215);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_216)) };
}
_ => {
__nm_trap();
}
}
}
return r_217;
}

pub fn k_strata_kernel_json_types_FieldId_83f6a6f5(mut a0: Tstrata_types_FieldId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6(mut a0: Tstrata_types_FieldType) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_8: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_13: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_19: u64 = 0u64;
let mut v_20: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_25: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_26: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_28: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_31: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_32: Arc<dyn Fn(Tstrata_types_RenditionDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RenditionDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RenditionDef) -> Tstrata_types_Json>);
let mut t_33: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_34: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_35: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_37: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Str"))) };
}
__nm_Tstrata_types_FieldType::C1 => {
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Int"))) };
}
__nm_Tstrata_types_FieldType::C2 => {
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Bool"))) };
}
__nm_Tstrata_types_FieldType::C3 => {
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Time"))) };
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_3 = k_std_map_empty_0cbb3f3c();
x_4 = k_std_map_empty_0cbb3f3c();
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_0);
x_7 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("target"), t_6);
t_8 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_9 = k_strata_kernel_json_types_OnDelete_bfabd859(v_1);
x_10 = k_std_map_insert_a965dc39_u(t_8, x_7, Arc::<str>::from("on_delete"), t_9);
t_11 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_10)) };
t_12 = k_std_map_insert_a965dc39_u(t_2, t_3, Arc::<str>::from("Ref"), t_11);
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_12)) };
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_13 = __f0.clone();
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = k_std_map_empty_0cbb3f3c();
t_16 = k_strata_kernel_json_types_FieldType_82f7fbc6(v_13);
t_17 = k_std_map_insert_a965dc39_u(t_14, t_15, Arc::<str>::from("List"), t_16);
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_17)) };
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
v_20 = __f2.clone();
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = k_std_map_empty_0cbb3f3c();
x_23 = k_std_map_empty_0cbb3f3c();
t_24 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_26 = k_strata_kernel_json_array_fdd6fec1_u(t_25, v_18);
x_27 = k_std_map_insert_a965dc39_u(t_24, x_23, Arc::<str>::from("media_types"), t_26);
t_28 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_29 = k_strata_kernel_json_u64_08c95e84(v_19);
x_30 = k_std_map_insert_a965dc39_u(t_28, x_27, Arc::<str>::from("max_bytes"), t_29);
t_31 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_32 = { (Arc::new(move |_a0: Tstrata_types_RenditionDef| -> Tstrata_types_Json { k_strata_kernel_json_types_RenditionDef_f7f4a015(_a0) }) as Arc<dyn Fn(Tstrata_types_RenditionDef) -> Tstrata_types_Json>) };
t_33 = k_strata_kernel_json_array_5146b9ca_u(t_32, v_20);
x_34 = k_std_map_insert_a965dc39_u(t_31, x_30, Arc::<str>::from("renditions"), t_33);
t_35 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_34)) };
t_36 = k_std_map_insert_a965dc39_u(t_21, t_22, Arc::<str>::from("File"), t_35);
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_36)) };
}
__nm_Tstrata_types_FieldType::C7 => {
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Language"))) };
}
_ => {
__nm_trap();
}
}
}
return r_37;
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7(mut a0: Tstrata_types_HeldChange) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_1: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_11: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>);
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_19: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_20: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_25: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_27: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_28: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_29: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_32: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_33: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_34: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_39: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_40: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_41: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_42: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_43: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_45: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_46: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_47: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_49: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_50: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_51: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_52: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_53: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_54: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_55: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_56: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_57: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_58: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_59: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_60: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_61: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_62: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_63: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_64: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_65: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_66: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_67: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_68: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_69: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_70: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_71: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_72: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_73: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_74: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_75: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_76: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_77: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_78: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_79: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_80: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_81: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_82: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_83: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_84: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_85: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_86: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_87: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_88: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_89: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_90: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_91: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_92: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_93: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_94: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_95: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_96: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_97: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_98: Arc<str> = Arc::<str>::from("");
let mut v_99: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_100: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_101: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_102: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_103: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_104: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_105: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_106: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_107: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_108: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_109: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_110: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_111: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_112: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_113: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_114: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_115: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_116: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_117: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_118: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_119: u64 = 0u64;
let mut t_120: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_121: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_122: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_123: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_124: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_125: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_126: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_127: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_128: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_129: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_130: Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json>);
let mut t_131: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_132: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_133: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_134: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>);
let mut t_135: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_136: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_137: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_138: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_139: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_140: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_141: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_142: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
v_2 = __f2.clone();
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = k_std_map_empty_0cbb3f3c();
x_5 = k_std_map_empty_0cbb3f3c();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(v_0);
x_8 = k_std_map_insert_a965dc39_u(t_6, x_5, Arc::<str>::from("operation"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_11 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_12 = k_strata_kernel_json_map_089c358e_u(t_10, t_11, v_1);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("inputs"), t_12);
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_str_a5e0b490(v_2);
x_16 = k_std_map_insert_a965dc39_u(t_14, x_13, Arc::<str>::from("idempotency_key"), t_15);
t_17 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
t_18 = k_std_map_insert_a965dc39_u(t_3, t_4, Arc::<str>::from("InvokeOperation"), t_17);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_18)) };
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = k_std_map_empty_0cbb3f3c();
x_23 = k_std_map_empty_0cbb3f3c();
t_24 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_25 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_19);
x_26 = k_std_map_insert_a965dc39_u(t_24, x_23, Arc::<str>::from("principal"), t_25);
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_json_types_RoleId_1a2b3752(v_20);
x_29 = k_std_map_insert_a965dc39_u(t_27, x_26, Arc::<str>::from("role"), t_28);
t_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_29)) };
t_31 = k_std_map_insert_a965dc39_u(t_21, t_22, Arc::<str>::from("AssignRole"), t_30);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_31)) };
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
t_34 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_35 = k_std_map_empty_0cbb3f3c();
x_36 = k_std_map_empty_0cbb3f3c();
t_37 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_32);
x_39 = k_std_map_insert_a965dc39_u(t_37, x_36, Arc::<str>::from("principal"), t_38);
t_40 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_41 = k_strata_kernel_json_types_RoleId_1a2b3752(v_33);
x_42 = k_std_map_insert_a965dc39_u(t_40, x_39, Arc::<str>::from("role"), t_41);
t_43 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_42)) };
t_44 = k_std_map_insert_a965dc39_u(t_34, t_35, Arc::<str>::from("RevokeRole"), t_43);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_44)) };
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
t_47 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_48 = k_std_map_empty_0cbb3f3c();
x_49 = k_std_map_empty_0cbb3f3c();
t_50 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_51 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_45);
x_52 = k_std_map_insert_a965dc39_u(t_50, x_49, Arc::<str>::from("team"), t_51);
t_53 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_54 = k_strata_kernel_json_types_RoleId_1a2b3752(v_46);
x_55 = k_std_map_insert_a965dc39_u(t_53, x_52, Arc::<str>::from("role"), t_54);
t_56 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_55)) };
t_57 = k_std_map_insert_a965dc39_u(t_47, t_48, Arc::<str>::from("AssignTeamRole"), t_56);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_57)) };
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
t_60 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_61 = k_std_map_empty_0cbb3f3c();
x_62 = k_std_map_empty_0cbb3f3c();
t_63 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_64 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_58);
x_65 = k_std_map_insert_a965dc39_u(t_63, x_62, Arc::<str>::from("team"), t_64);
t_66 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_67 = k_strata_kernel_json_types_RoleId_1a2b3752(v_59);
x_68 = k_std_map_insert_a965dc39_u(t_66, x_65, Arc::<str>::from("role"), t_67);
t_69 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_68)) };
t_70 = k_std_map_insert_a965dc39_u(t_60, t_61, Arc::<str>::from("RevokeTeamRole"), t_69);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_70)) };
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
v_71 = __f0.clone();
v_72 = __f1.clone();
t_73 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_74 = k_std_map_empty_0cbb3f3c();
x_75 = k_std_map_empty_0cbb3f3c();
t_76 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_77 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_71);
x_78 = k_std_map_insert_a965dc39_u(t_76, x_75, Arc::<str>::from("team"), t_77);
t_79 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_80 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_72);
x_81 = k_std_map_insert_a965dc39_u(t_79, x_78, Arc::<str>::from("principal"), t_80);
t_82 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_81)) };
t_83 = k_std_map_insert_a965dc39_u(t_73, t_74, Arc::<str>::from("AddTeamMember"), t_82);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_83)) };
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
t_86 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_87 = k_std_map_empty_0cbb3f3c();
x_88 = k_std_map_empty_0cbb3f3c();
t_89 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_90 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_84);
x_91 = k_std_map_insert_a965dc39_u(t_89, x_88, Arc::<str>::from("team"), t_90);
t_92 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_93 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_85);
x_94 = k_std_map_insert_a965dc39_u(t_92, x_91, Arc::<str>::from("principal"), t_93);
t_95 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_94)) };
t_96 = k_std_map_insert_a965dc39_u(t_86, t_87, Arc::<str>::from("RemoveTeamMember"), t_95);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_96)) };
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
v_99 = __f2.clone();
t_100 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_101 = k_std_map_empty_0cbb3f3c();
x_102 = k_std_map_empty_0cbb3f3c();
t_103 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_104 = k_strata_kernel_json_types_InvitationId_50323595(v_97);
x_105 = k_std_map_insert_a965dc39_u(t_103, x_102, Arc::<str>::from("invitation"), t_104);
t_106 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_107 = k_strata_kernel_json_str_a5e0b490(v_98);
x_108 = k_std_map_insert_a965dc39_u(t_106, x_105, Arc::<str>::from("address"), t_107);
t_109 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_110 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_111 = k_strata_kernel_json_set_31bb4736_u(t_110, v_99);
x_112 = k_std_map_insert_a965dc39_u(t_109, x_108, Arc::<str>::from("roles"), t_111);
t_113 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_112)) };
t_114 = k_std_map_insert_a965dc39_u(t_100, t_101, Arc::<str>::from("CreateInvitation"), t_113);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_114)) };
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
v_115 = __f0.clone();
v_116 = __f1.clone();
v_117 = __f2.clone();
v_118 = __f3.clone();
v_119 = __f4.clone();
t_120 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_121 = k_std_map_empty_0cbb3f3c();
x_122 = k_std_map_empty_0cbb3f3c();
t_123 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_124 = k_strata_kernel_json_types_SettingId_1233f38a(v_115);
x_125 = k_std_map_insert_a965dc39_u(t_123, x_122, Arc::<str>::from("setting"), t_124);
t_126 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_127 = k_strata_kernel_json_types_SettingLevel_3fd15606(v_116);
x_128 = k_std_map_insert_a965dc39_u(t_126, x_125, Arc::<str>::from("level"), t_127);
t_129 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_130 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Tstrata_types_Json { k_strata_kernel_json_types_TeamId_a4d4d83e(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json>) };
t_131 = k_strata_kernel_json_option_1b2c3a45_u(t_130, v_117);
x_132 = k_std_map_insert_a965dc39_u(t_129, x_128, Arc::<str>::from("team"), t_131);
t_133 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_134 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_135 = k_strata_kernel_json_option_8fb20fcc_u(t_134, v_118);
x_136 = k_std_map_insert_a965dc39_u(t_133, x_132, Arc::<str>::from("value"), t_135);
t_137 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_138 = k_strata_kernel_json_u64_08c95e84(v_119);
x_139 = k_std_map_insert_a965dc39_u(t_137, x_136, Arc::<str>::from("expected_revision"), t_138);
t_140 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_139)) };
t_141 = k_std_map_insert_a965dc39_u(t_120, t_121, Arc::<str>::from("WriteSetting"), t_140);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_141)) };
}
_ => {
__nm_trap();
}
}
}
return r_142;
}

pub fn k_strata_kernel_json_types_InvitationId_50323595(mut a0: Tstrata_types_InvitationId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_LedgerAccountId_d0f590bd(mut a0: Tstrata_types_LedgerAccountId) -> Tstrata_types_Json {
let mut t_0: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
t_0 = a0.f_0.clone();
return k_strata_kernel_json_types_Uuid_5d938ad9(t_0);
}

pub fn k_strata_kernel_json_types_LedgerAmount_1efd98bb(mut a0: Tstrata_types_LedgerAmount) -> Tstrata_types_Json {
let mut t_0: i64 = 0i64;
t_0 = a0.f_0.clone();
return k_strata_kernel_json_i64_7274323c(t_0);
}

pub fn k_strata_kernel_json_types_LedgerLeg_ef2c6e83(mut a0: Tstrata_types_LedgerLeg) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut v_14: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_LedgerOwner_9fcaea3f(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("owner"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_LedgerUnit_249374ef(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("unit"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_LedgerAmount_1efd98bb(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("amount"), t_11);
t_13 = a0.f_3.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_19a690c6::C0 => {
r_17 = x_12;
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_types_LedgerScope_03c7b463(v_14);
r_17 = k_std_map_insert_a965dc39_u(t_15, x_12, Arc::<str>::from("scope"), t_16);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_18)) };
}

pub fn k_strata_kernel_json_types_LedgerOwner_9fcaea3f(mut a0: Tstrata_types_LedgerOwner) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_3: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_9: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
x_3 = k_std_map_empty_0cbb3f3c();
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_0);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, Arc::<str>::from("principal"), t_5);
t_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_6)) };
t_8 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("principal"), t_7);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_8)) };
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = k_std_map_empty_0cbb3f3c();
x_12 = k_std_map_empty_0cbb3f3c();
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_LedgerPoolName_3dad6675(v_9);
x_15 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("pool"), t_14);
t_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_15)) };
t_17 = k_std_map_insert_a965dc39_u(t_10, t_11, Arc::<str>::from("pool"), t_16);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_17)) };
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_json_types_LedgerPoolName_3dad6675(mut a0: Tstrata_types_LedgerPoolName) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_LedgerScope_03c7b463(mut a0: Tstrata_types_LedgerScope) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_LedgerUnit_249374ef(mut a0: Tstrata_types_LedgerUnit) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(mut a0: Tstrata_types_ObjectTypeId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_OnDelete_bfabd859(mut a0: Tstrata_types_OnDelete) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_OnDelete::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Restrict"))) };
}
__nm_Tstrata_types_OnDelete::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("SetNull"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_OperationSettin_d76f5ae6(mut a0: Tstrata_types_OperationSettingLevel) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_OperationSettingLevel::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("person"))) };
}
__nm_Tstrata_types_OperationSettingLevel::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("tenant"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_PrincipalId_5e3136ca(mut a0: Tstrata_types_PrincipalId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_RecordId_5bd2d2d8(mut a0: Tstrata_types_RecordId) -> Tstrata_types_Json {
let mut t_0: u64 = 0u64;
t_0 = a0.f_0.clone();
return k_strata_kernel_json_u64_08c95e84(t_0);
}

pub fn k_strata_kernel_json_types_RenditionDef_f7f4a015(mut a0: Tstrata_types_RenditionDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: u32 = 0u32;
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: u32 = 0u32;
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("name"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_u32_b573195b(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("width"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_u32_b573195b(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("height"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_str_a5e0b490(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("format"), t_15);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
}

pub fn k_strata_kernel_json_types_RoleId_1a2b3752(mut a0: Tstrata_types_RoleId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_Scope_465ae664(mut a0: Tstrata_types_Scope) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Record"))) };
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Old"))) };
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("New"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_SettingId_1233f38a(mut a0: Tstrata_types_SettingId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_SettingLevel_3fd15606(mut a0: Tstrata_types_SettingLevel) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("platform"))) };
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("tenant"))) };
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("team"))) };
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("person"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_SummaryDecl_98a3dcd7(mut a0: Tstrata_types_SummaryDecl) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_3: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_6: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_7: u32 = 0u32;
let mut t_8: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_3 = a0.f_0.clone();
t_4 = k_strata_kernel_json_set_31bb4736_u(t_2, t_3);
x_5 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("audience"), t_4);
t_6 = a0.f_1.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_10 = x_5;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_7 = __f0.clone();
t_8 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_9 = k_strata_kernel_json_u32_b573195b(v_7);
r_10 = k_std_map_insert_a965dc39_u(t_8, x_5, Arc::<str>::from("fan_out"), t_9);
}
_ => {
__nm_trap();
}
}
}
x_11 = r_10;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_11)) };
}

pub fn k_strata_kernel_json_types_TeamDef_841579b8(mut a0: Tstrata_types_TeamDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>);
let mut t_11: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_16: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_TeamId_a4d4d83e(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("label"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstrata_types_Json { k_strata_kernel_json_types_PrincipalId_5e3136ca(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_json_set_ee4419bf_u(t_10, t_11);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("members"), t_12);
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_16 = a0.f_3.clone();
t_17 = k_strata_kernel_json_set_31bb4736_u(t_15, t_16);
x_18 = k_std_map_insert_a965dc39_u(t_14, x_13, Arc::<str>::from("roles"), t_17);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_18)) };
}

pub fn k_strata_kernel_json_types_TeamId_a4d4d83e(mut a0: Tstrata_types_TeamId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_TenantId_1c4d85bb(mut a0: Tstrata_types_TenantId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_TenantOperation_200957cc(mut a0: Tstrata_types_TenantOperationInput) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: u8 = 0u8;
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("name"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_FieldType_82f7fbc6(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("ty"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_bool_34b91b0e(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("required"), t_11);
t_13 = a0.f_3.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = x_12;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_str_a5e0b490(v_14);
r_17 = k_std_map_insert_a965dc39_u(t_15, x_12, Arc::<str>::from("label"), t_16);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_18)) };
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6(mut a0: Tstrata_types_TenantOperationStep) -> Tstrata_types_Json {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_12: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_14: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_22: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_23: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_27: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_29: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_32: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_33: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_34: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_35: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_36: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_37: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_38: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_39: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_40: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_41: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_42: Arc<str> = Arc::<str>::from("");
let mut v_43: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_45: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_46: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_47: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_48: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_49: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_50: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_51: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_52: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_53: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_54: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_55: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_56: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_57: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_58: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_59: Arc<str> = Arc::<str>::from("");
let mut v_60: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_61: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_62: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_64: Arc<str> = Arc::<str>::from("");
let mut v_65: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_66: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_67: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_68: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_69: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_70: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_71: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_72: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_73: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_74: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_75: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_76: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_77: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_78: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_79: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_80: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_81: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_82: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_83: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_84: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_85: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_86: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_87: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_88: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_89: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_90: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_91: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_92: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_93: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_94: Arc<str> = Arc::<str>::from("");
let mut v_95: Arc<str> = Arc::<str>::from("");
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_99: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_100: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_101: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_102: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_103: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_104: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_105: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_106: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_107: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_108: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_109: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_110: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_111: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_112: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_113: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_114: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_115: Arc<str> = Arc::<str>::from("");
let mut v_116: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_117: Arc<str> = Arc::<str>::from("");
let mut v_118: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_119: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_120: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_121: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_122: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_123: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_124: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_125: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_126: Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationLeg| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Tstrata_types_Json>);
let mut t_127: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_128: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_129: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_130: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_131: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_132: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_133: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_134: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_135: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_136: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_137: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_138: Arc<str> = Arc::<str>::from("");
let mut v_139: Arc<str> = Arc::<str>::from("");
let mut v_140: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_143: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_144: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_145: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_146: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_147: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_148: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_149: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_150: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_151: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_152: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_153: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_154: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_155: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_156: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_157: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_158: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_159: Arc<str> = Arc::<str>::from("");
let mut v_160: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_161: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_164: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_165: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_166: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_167: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_168: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_169: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_170: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_171: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_172: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_173: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_174: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_175: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_176: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_177: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_178: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_179: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_180: Arc<str> = Arc::<str>::from("");
let mut v_181: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_182: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_183: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_184: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_185: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_186: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_187: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_188: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_189: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_190: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_191: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_192: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_193: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_194: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>);
let mut t_195: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_196: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_197: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_198: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>);
let mut t_199: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_200: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_201: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_202: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_203: Arc<str> = Arc::<str>::from("");
let mut v_204: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_205: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_206: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_207: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_208: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_209: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_210: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_211: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_212: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_213: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_214: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_215: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_216: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_217: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_218: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_219: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_220: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_221: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_222: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_223: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_224: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
v_2 = __f2.clone();
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = k_std_map_empty_0cbb3f3c();
x_5 = k_std_map_empty_0cbb3f3c();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = k_strata_kernel_json_str_a5e0b490(v_0);
x_8 = k_std_map_insert_a965dc39_u(t_6, x_5, Arc::<str>::from("id"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_1);
x_11 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("object"), t_10);
t_12 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_13 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_14 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_15 = k_strata_kernel_json_map_4ec21cea_u(t_13, t_14, v_2);
x_16 = k_std_map_insert_a965dc39_u(t_12, x_11, Arc::<str>::from("fields"), t_15);
t_17 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
t_18 = k_std_map_insert_a965dc39_u(t_3, t_4, Arc::<str>::from("CreateRecord"), t_17);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_18)) };
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
v_21 = __f2.clone();
v_22 = __f3.clone();
t_23 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_24 = k_std_map_empty_0cbb3f3c();
x_25 = k_std_map_empty_0cbb3f3c();
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_27 = k_strata_kernel_json_str_a5e0b490(v_19);
x_28 = k_std_map_insert_a965dc39_u(t_26, x_25, Arc::<str>::from("id"), t_27);
t_29 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_30 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_20);
x_31 = k_std_map_insert_a965dc39_u(t_29, x_28, Arc::<str>::from("object"), t_30);
t_32 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_33 = k_strata_kernel_json_types_Expr_91450e05(v_21);
x_34 = k_std_map_insert_a965dc39_u(t_32, x_31, Arc::<str>::from("record"), t_33);
t_35 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_36 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_37 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_38 = k_strata_kernel_json_map_4ec21cea_u(t_36, t_37, v_22);
x_39 = k_std_map_insert_a965dc39_u(t_35, x_34, Arc::<str>::from("fields"), t_38);
t_40 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_39)) };
t_41 = k_std_map_insert_a965dc39_u(t_23, t_24, Arc::<str>::from("UpdateRecord"), t_40);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_41)) };
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
v_44 = __f2.clone();
t_45 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_46 = k_std_map_empty_0cbb3f3c();
x_47 = k_std_map_empty_0cbb3f3c();
t_48 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_49 = k_strata_kernel_json_str_a5e0b490(v_42);
x_50 = k_std_map_insert_a965dc39_u(t_48, x_47, Arc::<str>::from("id"), t_49);
t_51 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_52 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_43);
x_53 = k_std_map_insert_a965dc39_u(t_51, x_50, Arc::<str>::from("object"), t_52);
t_54 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_55 = k_strata_kernel_json_types_Expr_91450e05(v_44);
x_56 = k_std_map_insert_a965dc39_u(t_54, x_53, Arc::<str>::from("record"), t_55);
t_57 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_56)) };
t_58 = k_std_map_insert_a965dc39_u(t_45, t_46, Arc::<str>::from("DeleteRecord"), t_57);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_58)) };
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
v_61 = __f2.clone();
v_62 = __f3.clone();
v_63 = __f4.clone();
v_64 = __f5.clone();
v_65 = __f6.clone();
t_66 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_67 = k_std_map_empty_0cbb3f3c();
x_68 = k_std_map_empty_0cbb3f3c();
t_69 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_70 = k_strata_kernel_json_str_a5e0b490(v_59);
x_71 = k_std_map_insert_a965dc39_u(t_69, x_68, Arc::<str>::from("id"), t_70);
t_72 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_73 = k_strata_kernel_json_types_TenantOperation_d815211b(v_60);
x_74 = k_std_map_insert_a965dc39_u(t_72, x_71, Arc::<str>::from("owner"), t_73);
t_75 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_76 = k_strata_kernel_json_types_LedgerUnit_249374ef(v_61);
x_77 = k_std_map_insert_a965dc39_u(t_75, x_74, Arc::<str>::from("unit"), t_76);
t_78 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_79 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_80 = k_strata_kernel_json_option_267e642b_u(t_79, v_62);
x_81 = k_std_map_insert_a965dc39_u(t_78, x_77, Arc::<str>::from("scope"), t_80);
t_82 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_83 = k_strata_kernel_json_types_Expr_91450e05(v_63);
x_84 = k_std_map_insert_a965dc39_u(t_82, x_81, Arc::<str>::from("amount"), t_83);
t_85 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_86 = k_strata_kernel_json_str_a5e0b490(v_64);
x_87 = k_std_map_insert_a965dc39_u(t_85, x_84, Arc::<str>::from("reason"), t_86);
t_88 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_89 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_90 = k_strata_kernel_json_option_267e642b_u(t_89, v_65);
x_91 = k_std_map_insert_a965dc39_u(t_88, x_87, Arc::<str>::from("reference"), t_90);
t_92 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_91)) };
t_93 = k_std_map_insert_a965dc39_u(t_66, t_67, Arc::<str>::from("PostLedger"), t_92);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_93)) };
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_94 = __f0.clone();
v_95 = __f1.clone();
v_96 = __f2.clone();
v_97 = __f3.clone();
t_98 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_99 = k_std_map_empty_0cbb3f3c();
x_100 = k_std_map_empty_0cbb3f3c();
t_101 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_102 = k_strata_kernel_json_str_a5e0b490(v_94);
x_103 = k_std_map_insert_a965dc39_u(t_101, x_100, Arc::<str>::from("id"), t_102);
t_104 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_105 = k_strata_kernel_json_str_a5e0b490(v_95);
x_106 = k_std_map_insert_a965dc39_u(t_104, x_103, Arc::<str>::from("posting"), t_105);
t_107 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_108 = k_strata_kernel_json_types_Expr_91450e05(v_96);
x_109 = k_std_map_insert_a965dc39_u(t_107, x_106, Arc::<str>::from("reference"), t_108);
t_110 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_111 = k_strata_kernel_json_str_a5e0b490(v_97);
x_112 = k_std_map_insert_a965dc39_u(t_110, x_109, Arc::<str>::from("reason"), t_111);
t_113 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_112)) };
t_114 = k_std_map_insert_a965dc39_u(t_98, t_99, Arc::<str>::from("ReverseLedger"), t_113);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_114)) };
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_115 = __f0.clone();
v_116 = __f1.clone();
v_117 = __f2.clone();
v_118 = __f3.clone();
t_119 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_120 = k_std_map_empty_0cbb3f3c();
x_121 = k_std_map_empty_0cbb3f3c();
t_122 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_123 = k_strata_kernel_json_str_a5e0b490(v_115);
x_124 = k_std_map_insert_a965dc39_u(t_122, x_121, Arc::<str>::from("id"), t_123);
t_125 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_126 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationLeg| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_7b0a599d(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Tstrata_types_Json>) };
t_127 = k_strata_kernel_json_array_4687d4fb_u(t_126, v_116);
x_128 = k_std_map_insert_a965dc39_u(t_125, x_124, Arc::<str>::from("legs"), t_127);
t_129 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_130 = k_strata_kernel_json_str_a5e0b490(v_117);
x_131 = k_std_map_insert_a965dc39_u(t_129, x_128, Arc::<str>::from("reason"), t_130);
t_132 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_133 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_134 = k_strata_kernel_json_option_267e642b_u(t_133, v_118);
x_135 = k_std_map_insert_a965dc39_u(t_132, x_131, Arc::<str>::from("reference"), t_134);
t_136 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_135)) };
t_137 = k_std_map_insert_a965dc39_u(t_119, t_120, Arc::<str>::from("PostLedgerTransaction"), t_136);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_137)) };
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_138 = __f0.clone();
v_139 = __f1.clone();
v_140 = __f2.clone();
v_141 = __f3.clone();
t_142 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_143 = k_std_map_empty_0cbb3f3c();
x_144 = k_std_map_empty_0cbb3f3c();
t_145 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_146 = k_strata_kernel_json_str_a5e0b490(v_138);
x_147 = k_std_map_insert_a965dc39_u(t_145, x_144, Arc::<str>::from("id"), t_146);
t_148 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_149 = k_strata_kernel_json_str_a5e0b490(v_139);
x_150 = k_std_map_insert_a965dc39_u(t_148, x_147, Arc::<str>::from("transaction"), t_149);
t_151 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_152 = k_strata_kernel_json_types_Expr_91450e05(v_140);
x_153 = k_std_map_insert_a965dc39_u(t_151, x_150, Arc::<str>::from("reference"), t_152);
t_154 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_155 = k_strata_kernel_json_str_a5e0b490(v_141);
x_156 = k_std_map_insert_a965dc39_u(t_154, x_153, Arc::<str>::from("reason"), t_155);
t_157 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_156)) };
t_158 = k_std_map_insert_a965dc39_u(t_142, t_143, Arc::<str>::from("ReverseLedgerTransaction"), t_157);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_158)) };
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_159 = __f0.clone();
v_160 = __f1.clone();
v_161 = __f2.clone();
v_162 = __f3.clone();
t_163 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_164 = k_std_map_empty_0cbb3f3c();
x_165 = k_std_map_empty_0cbb3f3c();
t_166 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_167 = k_strata_kernel_json_str_a5e0b490(v_159);
x_168 = k_std_map_insert_a965dc39_u(t_166, x_165, Arc::<str>::from("id"), t_167);
t_169 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_170 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_160);
x_171 = k_std_map_insert_a965dc39_u(t_169, x_168, Arc::<str>::from("object"), t_170);
t_172 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_173 = k_strata_kernel_json_types_Expr_91450e05(v_161);
x_174 = k_std_map_insert_a965dc39_u(t_172, x_171, Arc::<str>::from("predicate"), t_173);
t_175 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_176 = k_strata_kernel_json_str_a5e0b490(v_162);
x_177 = k_std_map_insert_a965dc39_u(t_175, x_174, Arc::<str>::from("error"), t_176);
t_178 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_177)) };
t_179 = k_std_map_insert_a965dc39_u(t_163, t_164, Arc::<str>::from("FindRecord"), t_178);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_179)) };
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_180 = __f0.clone();
v_181 = __f1.clone();
v_182 = __f2.clone();
v_183 = __f3.clone();
t_184 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_185 = k_std_map_empty_0cbb3f3c();
x_186 = k_std_map_empty_0cbb3f3c();
t_187 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_188 = k_strata_kernel_json_str_a5e0b490(v_180);
x_189 = k_std_map_insert_a965dc39_u(t_187, x_186, Arc::<str>::from("id"), t_188);
t_190 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_191 = k_strata_kernel_json_types_BranchTest_f5c6328b(v_181);
x_192 = k_std_map_insert_a965dc39_u(t_190, x_189, Arc::<str>::from("test"), t_191);
t_193 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_194 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_40bf7fd6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>) };
t_195 = k_strata_kernel_json_array_1590090c_u(t_194, v_182);
x_196 = k_std_map_insert_a965dc39_u(t_193, x_192, Arc::<str>::from("matched"), t_195);
t_197 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_198 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_40bf7fd6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>) };
t_199 = k_strata_kernel_json_array_1590090c_u(t_198, v_183);
x_200 = k_std_map_insert_a965dc39_u(t_197, x_196, Arc::<str>::from("unmatched"), t_199);
t_201 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_200)) };
t_202 = k_std_map_insert_a965dc39_u(t_184, t_185, Arc::<str>::from("Branch"), t_201);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_202)) };
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_203 = __f0.clone();
v_204 = __f1.clone();
v_205 = __f2.clone();
v_206 = __f3.clone();
t_207 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_208 = k_std_map_empty_0cbb3f3c();
x_209 = k_std_map_empty_0cbb3f3c();
t_210 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_211 = k_strata_kernel_json_str_a5e0b490(v_203);
x_212 = k_std_map_insert_a965dc39_u(t_210, x_209, Arc::<str>::from("id"), t_211);
t_213 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_214 = k_strata_kernel_json_types_SettingId_1233f38a(v_204);
x_215 = k_std_map_insert_a965dc39_u(t_213, x_212, Arc::<str>::from("setting"), t_214);
t_216 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_217 = k_strata_kernel_json_types_OperationSettin_d76f5ae6(v_205);
x_218 = k_std_map_insert_a965dc39_u(t_216, x_215, Arc::<str>::from("level"), t_217);
t_219 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_220 = k_strata_kernel_json_types_Expr_91450e05(v_206);
x_221 = k_std_map_insert_a965dc39_u(t_219, x_218, Arc::<str>::from("value"), t_220);
t_222 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_221)) };
t_223 = k_std_map_insert_a965dc39_u(t_207, t_208, Arc::<str>::from("WriteSetting"), t_222);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_223)) };
}
_ => {
__nm_trap();
}
}
}
return r_224;
}

pub fn k_strata_kernel_json_types_TenantOperation_4aa1e3d9(mut a0: Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_10: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("object"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("input"), t_7);
t_9 = a0.f_2.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_13 = x_8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_10);
r_13 = k_std_map_insert_a965dc39_u(t_11, x_8, Arc::<str>::from("self_action"), t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_14)) };
}

pub fn k_strata_kernel_json_types_TenantOperation_7b0a599d(mut a0: Tstrata_types_TenantOperationLeg) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_TenantOperation_d815211b(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("owner"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_LedgerUnit_249374ef(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("unit"), t_7);
t_9 = a0.f_2.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_13 = x_8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_types_Expr_91450e05(v_10);
r_13 = k_std_map_insert_a965dc39_u(t_11, x_8, Arc::<str>::from("scope"), t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = a0.f_3.clone();
t_17 = k_strata_kernel_json_types_Expr_91450e05(t_16);
x_18 = k_std_map_insert_a965dc39_u(t_15, x_14, Arc::<str>::from("amount"), t_17);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_18)) };
}

pub fn k_strata_kernel_json_types_TenantOperation_7d0fdbff(mut a0: Tstrata_types_TenantOperationId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f(mut a0: Tstrata_types_TenantOperationDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationInput| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json>);
let mut t_11: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Tstrata_types_TenantOperationInvokers = Tstrata_types_TenantOperationInvokers::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationSubject| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json>);
let mut t_20: Tstd_Option_36a743c9 = Tstd_Option_36a743c9::__nm_zero();
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_24: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationCondition| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Tstrata_types_Json>);
let mut t_25: Arc<Vec<Tstrata_types_TenantOperationCondition>> = Arc::new(Vec::new());
let mut t_26: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_28: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_29: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>);
let mut t_30: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_33: Tstd_Option_f2a84d40 = Tstd_Option_f2a84d40::__nm_zero();
let mut v_34: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut t_35: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_36: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_37: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_38: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("label"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_200957cc(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_json_array_cae96dfd_u(t_10, t_11);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("inputs"), t_12);
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_json_types_TenantOperation_bc33b4e1(t_15);
x_17 = k_std_map_insert_a965dc39_u(t_14, x_13, Arc::<str>::from("invokers"), t_16);
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationSubject| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_4aa1e3d9(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json>) };
t_20 = a0.f_4.clone();
t_21 = k_strata_kernel_json_option_2f10ff15_u(t_19, t_20);
x_22 = k_std_map_insert_a965dc39_u(t_18, x_17, Arc::<str>::from("subject"), t_21);
t_23 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_24 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationCondition| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_e1958ce0(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Tstrata_types_Json>) };
t_25 = a0.f_5.clone();
t_26 = k_strata_kernel_json_array_dc70fd3b_u(t_24, t_25);
x_27 = k_std_map_insert_a965dc39_u(t_23, x_22, Arc::<str>::from("conditions"), t_26);
t_28 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_29 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_40bf7fd6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>) };
t_30 = a0.f_6.clone();
t_31 = k_strata_kernel_json_array_1590090c_u(t_29, t_30);
x_32 = k_std_map_insert_a965dc39_u(t_28, x_27, Arc::<str>::from("steps"), t_31);
t_33 = a0.f_7.clone();
{ let __nm_s = t_33;
match &*__nm_s.v {
__nm_Tstd_Option_f2a84d40::C0 => {
r_37 = x_32;
}
__nm_Tstd_Option_f2a84d40::C1(__f0) => {
v_34 = __f0.clone();
t_35 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_36 = k_strata_kernel_json_types_AgentPolicy_768f4c28(v_34);
r_37 = k_std_map_insert_a965dc39_u(t_35, x_32, Arc::<str>::from("agent_policy"), t_36);
}
_ => {
__nm_trap();
}
}
}
x_38 = r_37;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_38)) };
}

pub fn k_strata_kernel_json_types_TenantOperation_bc33b4e1(mut a0: Tstrata_types_TenantOperationInvokers) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_7: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_bool_34b91b0e(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("signed_in"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_7 = a0.f_1.clone();
t_8 = k_strata_kernel_json_set_31bb4736_u(t_6, t_7);
x_9 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("roles"), t_8);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_9)) };
}

pub fn k_strata_kernel_json_types_TenantOperation_d815211b(mut a0: Tstrata_types_TenantOperationPostingOwner) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_3: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationPostingOwner::C0 => {
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Invoker"))) };
}
__nm_Tstrata_types_TenantOperationPostingOwner::C1(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
x_3 = k_std_map_empty_0cbb3f3c();
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_types_LedgerPoolName_3dad6675(v_0);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, Arc::<str>::from("pool"), t_5);
t_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_6)) };
t_8 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("Pool"), t_7);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_8)) };
}
__nm_Tstrata_types_TenantOperationPostingOwner::C2(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = k_std_map_empty_0cbb3f3c();
x_12 = k_std_map_empty_0cbb3f3c();
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_Expr_91450e05(v_9);
x_15 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("principal"), t_14);
t_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_15)) };
t_17 = k_std_map_insert_a965dc39_u(t_10, t_11, Arc::<str>::from("Principal"), t_16);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_17)) };
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_json_types_TenantOperation_e1958ce0(mut a0: Tstrata_types_TenantOperationCondition) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_Expr_91450e05(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("expr"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("error"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_str_a5e0b490(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("message"), t_15);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
}

pub fn k_strata_kernel_json_types_TimeBucketUnit_ea1ad152(mut a0: Tstrata_types_TimeBucketUnit) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_TimeBucketUnit::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("day"))) };
}
__nm_Tstrata_types_TimeBucketUnit::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("week"))) };
}
__nm_Tstrata_types_TimeBucketUnit::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("month"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_TimeBucket_add7b2ff(mut a0: Tstrata_types_TimeBucket) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_TimeBucketUnit = Tstrata_types_TimeBucketUnit::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_6: i64 = 0i64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_11: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_12: u32 = 0u32;
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_TimeBucketUnit_ea1ad152(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("unit"), t_3);
t_5 = a0.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_9 = x_4;
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_i64_7274323c(v_6);
r_9 = k_std_map_insert_a965dc39_u(t_7, x_4, Arc::<str>::from("offset_minutes"), t_8);
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = a0.f_2.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_15 = x_10;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_u32_b573195b(v_12);
r_15 = k_std_map_insert_a965dc39_u(t_13, x_10, Arc::<str>::from("week_start"), t_14);
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
}

pub fn k_strata_kernel_json_types_Timestamp_85bf3549(mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Json {
let mut t_0: i64 = 0i64;
t_0 = a0.f_0.clone();
return k_strata_kernel_json_i64_7274323c(t_0);
}

pub fn k_strata_kernel_json_types_Uuid_5d938ad9(mut a0: Tstrata_types_Uuid) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_0)) };
}

pub fn k_strata_kernel_json_types_Value_9f8198f0(mut a0: Tstrata_types_Value) -> Tstrata_types_Json {
let mut v_0: u8 = 0u8;
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_5: i64 = 0i64;
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_15: i64 = 0i64;
let mut t_16: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_20: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_28: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>);
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Null"))) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
t_3 = k_strata_kernel_json_bool_34b91b0e(v_0);
t_4 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("Bool"), t_3);
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_4)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = k_std_map_empty_0cbb3f3c();
t_8 = k_strata_kernel_json_i64_7274323c(v_5);
t_9 = k_std_map_insert_a965dc39_u(t_6, t_7, Arc::<str>::from("Int"), t_8);
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_9)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_std_map_empty_0cbb3f3c();
t_13 = k_strata_kernel_json_str_a5e0b490(v_10);
t_14 = k_std_map_insert_a965dc39_u(t_11, t_12, Arc::<str>::from("Str"), t_13);
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_14)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_15 = __f0.clone();
t_16 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_17 = k_std_map_empty_0cbb3f3c();
t_18 = k_strata_kernel_json_i64_7274323c(v_15);
t_19 = k_std_map_insert_a965dc39_u(t_16, t_17, Arc::<str>::from("Time"), t_18);
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_19)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_20 = __f0.clone();
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = k_std_map_empty_0cbb3f3c();
t_23 = k_strata_kernel_json_types_RecordId_5bd2d2d8(v_20);
t_24 = k_std_map_insert_a965dc39_u(t_21, t_22, Arc::<str>::from("Ref"), t_23);
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_24)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_27 = k_std_map_empty_0cbb3f3c();
t_28 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_29 = k_strata_kernel_json_array_36516a42_u(t_28, v_25);
t_30 = k_std_map_insert_a965dc39_u(t_26, t_27, Arc::<str>::from("List"), t_29);
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_30)) };
}
_ => {
__nm_trap();
}
}
}
return r_31;
}

pub fn k_strata_kernel_json_u32_b573195b(mut a0: u32) -> Tstrata_types_Json {
let mut t_0: Big = Big::default();
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = __nm_bofu(((a0) as u128));
t_1 = __nm_bdec(t_0);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_1)) };
}

pub fn k_strata_kernel_json_u64_08c95e84(mut a0: u64) -> Tstrata_types_Json {
let mut t_0: Big = Big::default();
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = __nm_bofu(((a0) as u128));
t_1 = __nm_bdec(t_0);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_1)) };
}

