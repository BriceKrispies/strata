#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc_1::*;
use nmv_std_char_cyc_2::*;
use nmv_std_char_cyc_3::*;
use nmv_std_cmp::*;
use nmv_std_eq::*;
use nmv_std_f64::*;
use nmv_std_int::*;
use nmv_std_json::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_kernel_model::*;
use nmv_strata_types_1::*;

pub fn k_strata_kernel_json_bool_34b91b0e(mut a0: u8) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(a0)) };
}

pub fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a(mut a0: Arc<String>) -> u8 {
let mut t_0: u8;
let mut r_11: u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_te10431b82748102b());
if (t_0) != 0 {
r_11 = 1u8;
} else {
let mut t_1: u8;
let mut r_10: u8;
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_tb6e10fcb77c8a0dd());
if (t_1) != 0 {
r_10 = 1u8;
} else {
let mut t_2: u8;
let mut r_9: u8;
t_2 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_t37c98e74c8b04643());
if (t_2) != 0 {
r_9 = 1u8;
} else {
let mut t_3: u8;
let mut r_8: u8;
t_3 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_t25f64849792edc65());
if (t_3) != 0 {
r_8 = 1u8;
} else {
let mut t_4: u8;
let mut r_7: u8;
t_4 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_t5e8dab58c082b3c4());
if (t_4) != 0 {
r_7 = 1u8;
} else {
let mut t_5: u8;
let mut r_6: u8;
t_5 = k_std_eq_str_3d2bf7a2_u(a0, __nm_t991a18b1bd070677());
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

pub fn k_strata_kernel_json_decodes_types_Capabil_1aa9cebe(mut a0: Arc<String>) -> u8 {
return 1u8;
}

pub fn k_strata_kernel_json_decodes_types_DigestP_acf69dd7(mut a0: Arc<String>) -> u8 {
let mut t_0: u8;
let mut r_3: u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_tb50677fbd50024e7());
if (t_0) != 0 {
r_3 = 1u8;
} else {
let mut t_1: u8;
let mut r_2: u8;
t_1 = k_std_eq_str_3d2bf7a2_u(a0, __nm_tb0417792d5cd6243());
if (t_1) != 0 {
r_2 = 1u8;
} else {
r_2 = 0u8;
}
r_3 = r_2;
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Display_5635d1f5(mut a0: Arc<String>) -> u8 {
return 1u8;
}

pub fn k_strata_kernel_json_decodes_types_Domain_45012ef4(mut a0: Arc<String>) -> u8 {
return 1u8;
}

pub fn k_strata_kernel_json_decodes_types_EmailAd_55101658(mut a0: Arc<String>) -> u8 {
return 1u8;
}

pub fn k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b(mut a0: Arc<String>) -> u8 {
let mut t_0: u8;
let mut r_3: u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_tbe4726d146b7db93());
if (t_0) != 0 {
r_3 = 1u8;
} else {
let mut t_1: u8;
let mut r_2: u8;
t_1 = k_std_eq_str_3d2bf7a2_u(a0, __nm_te1529fbdf4a339db());
if (t_1) != 0 {
r_2 = 1u8;
} else {
r_2 = 0u8;
}
r_3 = r_2;
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_LedgerP_cb93af77(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_6fd7a52f;
let mut r_3: u8;
t_0 = k_strata_kernel_model_LedgerPoolName_new_6ca8aa04(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6fd7a52f::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_6fd7a52f::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_LedgerP_d4142bc4(mut a0: Arc<String>) -> u8 {
let mut t_0: u8;
let mut r_7: u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_t9057c1c0c6ded711());
if (t_0) != 0 {
r_7 = 1u8;
} else {
let mut t_1: u8;
let mut r_6: u8;
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_tac178670fcae3b59());
if (t_1) != 0 {
r_6 = 1u8;
} else {
let mut t_2: u8;
let mut r_5: u8;
t_2 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_t9d6eb6de8daf7bb7());
if (t_2) != 0 {
r_5 = 1u8;
} else {
let mut t_3: u8;
let mut r_4: u8;
t_3 = k_std_eq_str_3d2bf7a2_u(a0, __nm_tc3c9c903baa32010());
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

pub fn k_strata_kernel_json_decodes_types_LedgerU_b7cfc1ad(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_46ef12a2;
let mut r_3: u8;
t_0 = k_strata_kernel_model_LedgerUnit_new_c8a82c08(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_46ef12a2::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_46ef12a2::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Message_b9d39e28(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_16813634;
let mut r_3: u8;
t_0 = k_strata_kernel_model_MessageCategoryId_ne_9cf1ded2(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_16813634::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_16813634::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Message_f6a1393d(mut a0: Arc<String>) -> u8 {
let mut t_0: u8;
let mut r_5: u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_tcf4cbeaa8dab6a94());
if (t_0) != 0 {
r_5 = 1u8;
} else {
let mut t_1: u8;
let mut r_4: u8;
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_tf5539bf1fca7e69e());
if (t_1) != 0 {
r_4 = 1u8;
} else {
let mut t_2: u8;
let mut r_3: u8;
t_2 = k_std_eq_str_3d2bf7a2_u(a0, __nm_tbccf9675ddb4e96c());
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

pub fn k_strata_kernel_json_decodes_types_Notific_8c60218f(mut a0: Arc<String>) -> u8 {
let mut t_0: u8;
let mut r_3: u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_t7166e464bbaf83a1());
if (t_0) != 0 {
r_3 = 1u8;
} else {
let mut t_1: u8;
let mut r_2: u8;
t_1 = k_std_eq_str_3d2bf7a2_u(a0, __nm_t7f0e351f6e3c1c0c());
if (t_1) != 0 {
r_2 = 1u8;
} else {
r_2 = 0u8;
}
r_3 = r_2;
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Notific_c1e6d674(mut a0: Arc<String>) -> u8 {
let mut t_0: u8;
let mut r_5: u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_t68d049c2856df2aa());
if (t_0) != 0 {
r_5 = 1u8;
} else {
let mut t_1: u8;
let mut r_4: u8;
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_t25683201573473c5());
if (t_1) != 0 {
r_4 = 1u8;
} else {
let mut t_2: u8;
let mut r_3: u8;
t_2 = k_std_eq_str_3d2bf7a2_u(a0, __nm_t16d223885a767d6b());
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

pub fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69(mut a0: Arc<String>) -> u8 {
let mut t_0: u8;
let mut r_7: u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_tbc12133b4738341a());
if (t_0) != 0 {
r_7 = 1u8;
} else {
let mut t_1: u8;
let mut r_6: u8;
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_t01746a8fe66e4179());
if (t_1) != 0 {
r_6 = 1u8;
} else {
let mut t_2: u8;
let mut r_5: u8;
t_2 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_ta97fd0b85ba3012b());
if (t_2) != 0 {
r_5 = 1u8;
} else {
let mut t_3: u8;
let mut r_4: u8;
t_3 = k_std_eq_str_3d2bf7a2_u(a0, __nm_t2a76eab95a78aef3());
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

pub fn k_strata_kernel_json_decodes_types_ObjectT_f3e1f430(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_7a93bc8b;
let mut r_3: u8;
t_0 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf(mut a0: Arc<String>) -> u8 {
let mut t_0: u8;
let mut r_23: u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_t60d1894dc9202e65());
if (t_0) != 0 {
r_23 = 1u8;
} else {
let mut t_1: u8;
let mut r_22: u8;
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_t001af81b3a657f43());
if (t_1) != 0 {
r_22 = 1u8;
} else {
let mut t_2: u8;
let mut r_21: u8;
t_2 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_ta7ff9e33a42c83fe());
if (t_2) != 0 {
r_21 = 1u8;
} else {
let mut t_3: u8;
let mut r_20: u8;
t_3 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_tc8ddcef7cb151b76());
if (t_3) != 0 {
r_20 = 1u8;
} else {
let mut t_4: u8;
let mut r_19: u8;
t_4 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_t42b3061fa73bec6b());
if (t_4) != 0 {
r_19 = 1u8;
} else {
let mut t_5: u8;
let mut r_18: u8;
t_5 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_t59c03de15b88ceac());
if (t_5) != 0 {
r_18 = 1u8;
} else {
let mut t_6: u8;
let mut r_17: u8;
t_6 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_t40d1b3910bcdf89f());
if (t_6) != 0 {
r_17 = 1u8;
} else {
let mut t_7: u8;
let mut r_16: u8;
t_7 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_t0e1630e583b57e14());
if (t_7) != 0 {
r_16 = 1u8;
} else {
let mut t_8: u8;
let mut r_15: u8;
t_8 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_tab17506d42480957());
if (t_8) != 0 {
r_15 = 1u8;
} else {
let mut t_9: u8;
let mut r_14: u8;
t_9 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_ta7227bd9ff236664());
if (t_9) != 0 {
r_14 = 1u8;
} else {
let mut t_10: u8;
let mut r_13: u8;
t_10 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_tb9fb68997c2c8957());
if (t_10) != 0 {
r_13 = 1u8;
} else {
let mut t_11: u8;
let mut r_12: u8;
t_11 = k_std_eq_str_3d2bf7a2_u(a0, __nm_tb3567205c278791d());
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

pub fn k_strata_kernel_json_decodes_types_Princip_703f2730(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_a974e693;
let mut r_3: u8;
t_0 = k_strata_kernel_model_PrincipalId_new_005520f9(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a974e693::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_a974e693::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Product_5ebed97a(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_5f6c40d2;
let mut r_3: u8;
t_0 = k_strata_kernel_model_ProductId_new_fad5771e(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5f6c40d2::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_5f6c40d2::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Registr_e15be195(mut a0: Arc<String>) -> u8 {
let mut t_0: u8;
let mut r_3: u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_t61f4dc1201c5bf6a());
if (t_0) != 0 {
r_3 = 1u8;
} else {
let mut t_1: u8;
let mut r_2: u8;
t_1 = k_std_eq_str_3d2bf7a2_u(a0, __nm_t9ae8178eff6624b1());
if (t_1) != 0 {
r_2 = 1u8;
} else {
r_2 = 0u8;
}
r_3 = r_2;
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_RoleId_5a48a42b(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_6609bc17;
let mut r_3: u8;
t_0 = k_strata_kernel_model_RoleId_new_e9c8ab63(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6609bc17::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_6609bc17::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_SendCha_dc60b219(mut a0: Arc<String>) -> u8 {
let mut t_0: u8;
let mut r_5: u8;
t_0 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_t3a08a715c3de003a());
if (t_0) != 0 {
r_5 = 1u8;
} else {
let mut t_1: u8;
let mut r_4: u8;
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), __nm_t7166e464bbaf83a1());
if (t_1) != 0 {
r_4 = 1u8;
} else {
let mut t_2: u8;
let mut r_3: u8;
t_2 = k_std_eq_str_3d2bf7a2_u(a0, __nm_t7f0e351f6e3c1c0c());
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

pub fn k_strata_kernel_json_decodes_types_Setting_e79e50ce(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_05a957b3;
let mut r_3: u8;
t_0 = k_strata_kernel_model_SettingId_new_27e44e8a(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05a957b3::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_05a957b3::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_TeamId_39487081(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_a3385c0e;
let mut r_3: u8;
t_0 = k_strata_kernel_model_TeamId_new_a5683375(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3385c0e::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_a3385c0e::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_decodes_types_Templat_0ce7b77b(mut a0: Arc<String>) -> u8 {
return 1u8;
}

pub fn k_strata_kernel_json_decodes_types_Url_4a415b4e(mut a0: Arc<String>) -> u8 {
return 1u8;
}

pub fn k_strata_kernel_json_decodes_types_Workflo_a8c3d99c(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_0b321b9f;
let mut r_3: u8;
t_0 = k_strata_kernel_model_WorkflowId_new_3c628c64(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b321b9f::C0(__f0) => {
r_3 = 1u8;
}
__nm_Tstrata_types_Result_0b321b9f::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_json_escape_to_a41e4b36_u(mut a0: Arc<Vec<u8>>, mut a1: Arc<String>) -> Arc<Vec<u8>> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Big>>;
let mut t_3: Arc<Vec<u8>>;
let mut t_5: u64;
let mut t_6: u64;
t_0 = Big::S(0i64);
t_1 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
t_2 = k_std_array_range_b5e8a0dd_u(t_0, t_1);
t_3 = a0;
t_5 = 0u64;
t_6 = (t_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.json.escape_to");
let mut t_4: Big;
let mut t_8: Big;
let mut x_9: u8;
let mut t_10: u8;
let mut r_47: Arc<Vec<u8>>;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_2[__nm_ix(t_5)].clone();
t_8 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_4.clone())))) != 0 {
__nm_fail("strata.kernel.json.escape_to", &*{"str.byteAt: index out of range"});
} else {
}
x_9 = __nm_sbat(&*{a1.clone()}, ((__nm_btos(t_4)) as u64));
t_10 = (((x_9) == (34u8)) as u8);
if (t_10) != 0 {
let mut t_11: Arc<Vec<u8>>;
t_11 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_47 = { let mut __t = t_11; let __v = 34u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
let mut t_12: u8;
let mut r_46: Arc<Vec<u8>>;
t_12 = (((x_9) == (92u8)) as u8);
if (t_12) != 0 {
let mut t_13: Arc<Vec<u8>>;
t_13 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_46 = { let mut __t = t_13; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
let mut t_14: u8;
let mut r_45: Arc<Vec<u8>>;
t_14 = (((x_9) == (8u8)) as u8);
if (t_14) != 0 {
let mut t_15: Arc<Vec<u8>>;
t_15 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_45 = { let mut __t = t_15; let __v = 98u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
let mut t_16: u8;
let mut r_44: Arc<Vec<u8>>;
t_16 = (((x_9) == (12u8)) as u8);
if (t_16) != 0 {
let mut t_17: Arc<Vec<u8>>;
t_17 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_44 = { let mut __t = t_17; let __v = 102u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
let mut t_18: u8;
let mut r_43: Arc<Vec<u8>>;
t_18 = (((x_9) == (10u8)) as u8);
if (t_18) != 0 {
let mut t_19: Arc<Vec<u8>>;
t_19 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_43 = { let mut __t = t_19; let __v = 110u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
let mut t_20: u8;
let mut r_42: Arc<Vec<u8>>;
t_20 = (((x_9) == (13u8)) as u8);
if (t_20) != 0 {
let mut t_21: Arc<Vec<u8>>;
t_21 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_42 = { let mut __t = t_21; let __v = 114u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
let mut t_22: u8;
let mut r_41: Arc<Vec<u8>>;
t_22 = (((x_9) == (9u8)) as u8);
if (t_22) != 0 {
let mut t_23: Arc<Vec<u8>>;
t_23 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_41 = { let mut __t = t_23; let __v = 116u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
let mut t_24: u8;
let mut r_40: Arc<Vec<u8>>;
t_24 = (((x_9) < (32u8)) as u8);
if (t_24) != 0 {
let mut t_25: Arc<Vec<u8>>;
let mut t_26: Arc<Vec<u8>>;
let mut t_27: Arc<Vec<u8>>;
let mut t_28: Arc<Vec<u8>>;
let mut t_29: u8;
let mut t_30: u8;
let mut t_31: u8;
let mut r_32: u8;
let mut t_33: u8;
let mut t_34: Arc<Vec<u8>>;
let mut t_35: u8;
let mut t_36: u8;
let mut t_37: u8;
let mut r_38: u8;
let mut t_39: u8;
t_25 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
t_26 = { let mut __t = t_25; let __v = 117u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
t_27 = { let mut __t = t_26; let __v = 48u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
t_28 = { let mut __t = t_27; let __v = 48u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
if ((((4u8) >= (8u8)) as u8)) != 0 {
__nm_fail("strata.kernel.json.escape_to", &*{"shift amount out of range"});
} else {
}
t_29 = (x_9).wrapping_shr((4u8) as u32);
if ((((4u8) >= (8u8)) as u8)) != 0 {
__nm_fail("strata.kernel.json.escape_to", &*{"shift amount out of range"});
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

pub fn k_strata_kernel_json_from_str_23ac16b2(mut a0: Arc<String>) -> Tstrata_types_Result_9fb7268b {
let mut t_0: Tstd_Result_84f52bec;
let mut r_5: Tstrata_types_Result_9fb7268b;
t_0 = k_std_json_parse_885eab89(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Result_84f52bec::C0(__f0) => {
let mut v_1: Tstd_json_Value;
let mut t_2: Tstrata_types_Json;
v_1 = __f0;
t_2 = k_strata_kernel_json_of_std_287cb633(v_1);
r_5 = Tstrata_types_Result_9fb7268b { v: Arc::new(__nm_Tstrata_types_Result_9fb7268b::C0(t_2)) };
}
__nm_Tstd_Result_84f52bec::C1(__f0) => {
let mut v_3: Tstd_json_Error;
let mut t_4: Arc<String>;
v_3 = __f0;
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
let mut t_0: Big;
let mut t_1: Arc<String>;
t_0 = __nm_bofs(((a0) as i128));
t_1 = __nm_bdec(t_0);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_1)) };
}

pub fn k_strata_kernel_json_key_6b191010(mut a0: Tstrata_types_Json) -> Arc<String> {
let mut r_9: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut r_0: Arc<String>;
__nm_fail("strata.kernel.json.key", &*{"key must be a string"});
r_9 = r_0;
}
__nm_Tstrata_types_Json::C1(__f0) => {
let mut r_2: Arc<String>;
__nm_fail("strata.kernel.json.key", &*{"key must be a string"});
r_9 = r_2;
}
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_3: Arc<String>;
v_3 = __f0;
r_9 = v_3;
}
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_4: Arc<String>;
v_4 = __f0;
r_9 = v_4;
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut r_6: Arc<String>;
__nm_fail("strata.kernel.json.key", &*{"key must be a string"});
r_9 = r_6;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut r_8: Arc<String>;
__nm_fail("strata.kernel.json.key", &*{"key must be a string"});
r_9 = r_8;
}
_ => {
__nm_trap();
}
}
}
return r_9;
}

pub fn k_strata_kernel_json_map_089c358e_u(mut a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>, mut a2: Tstd_Map_7ba94ddd) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_21f6e423>>;
let mut t_1: Tstd_Map_3e2222ea;
let mut t_2: Tstd_Map_3e2222ea;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_std_map_entries_a322c2ae(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
let mut t_3: Tstd_Tuple2_21f6e423;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Tstrata_types_Json;
let mut t_9: Arc<String>;
let mut t_10: Tstrata_types_Json;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = (&*(a0.clone()))(t_3.f_0);
t_9 = k_strata_kernel_json_key_6b191010(t_8);
t_10 = (&*(a1.clone()))(t_3.f_1);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_9, t_10);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_4ec21cea_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>, mut a2: Tstd_Map_43abfc77) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_1: Tstd_Map_3e2222ea;
let mut t_2: Tstd_Map_3e2222ea;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_std_map_entries_72a575c4(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
let mut t_3: Tstd_Tuple2_a2ca5eaf;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Tstrata_types_Json;
let mut t_9: Arc<String>;
let mut t_10: Tstrata_types_Json;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = (&*(a0.clone()))(t_3.f_0);
t_9 = k_strata_kernel_json_key_6b191010(t_8);
t_10 = (&*(a1.clone()))(t_3.f_1);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_9, t_10);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_of_std_287cb633(mut a0: Tstd_json_Value) -> Tstrata_types_Json {
let mut r_31: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_json_Value::C0 => {
r_31 = __nm_c7d9f479e4b67435e();
}
__nm_Tstd_json_Value::C1(__f0) => {
let mut v_0: u8;
v_0 = __f0;
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(v_0)) };
}
__nm_Tstd_json_Value::C2(__f0) => {
let mut v_1: Tstd_json_Number;
let mut r_13: Tstrata_types_Json;
v_1 = __f0;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_json_Number::C0(__f0, __f1) => {
let mut v_2: u64;
let mut t_4: Big;
let mut t_5: Arc<String>;
v_2 = __f0;
t_4 = __nm_bofu(((v_2) as u128));
t_5 = __nm_bdec(t_4);
r_13 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_5)) };
}
__nm_Tstd_json_Number::C1(__f0, __f1) => {
let mut v_6: i64;
let mut t_8: Big;
let mut t_9: Arc<String>;
v_6 = __f0;
t_8 = __nm_bofs(((v_6) as i128));
t_9 = __nm_bdec(t_8);
r_13 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_9)) };
}
__nm_Tstd_json_Number::C2(__f0, __f1) => {
let mut v_10: f64;
let mut t_12: Arc<String>;
v_10 = __f0;
t_12 = k_std_json_f64_text_d68158e4(v_10);
r_13 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_12)) };
}
_ => {
__nm_trap();
}
}
}
r_31 = r_13;
}
__nm_Tstd_json_Value::C3(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_14)) };
}
__nm_Tstd_json_Value::C4(__f0) => {
let mut v_15: Arc<Vec<Tstd_json_Value>>;
let mut t_16: Arc<dyn Fn(Tstd_json_Value) -> Tstrata_types_Json>;
let mut t_17: Arc<Vec<Tstrata_types_Json>>;
let mut t_18: u64;
let mut t_19: u64;
v_15 = __f0;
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
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_17)) };
}
__nm_Tstd_json_Value::C5(__f0) => {
let mut v_21: Tstd_Map_17adf611;
let mut t_22: Arc<Vec<Tstd_Tuple2_1fa7a4d5>>;
let mut t_23: Tstd_Map_3e2222ea;
let mut t_24: Tstd_Map_3e2222ea;
let mut t_26: u64;
let mut t_27: u64;
v_21 = __f0;
t_22 = k_std_map_entries_aac2429e(v_21);
t_23 = k_std_map_empty_0cbb3f3c();
t_24 = t_23;
t_26 = 0u64;
t_27 = (t_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.json.of_std");
let mut t_25: Tstd_Tuple2_1fa7a4d5;
let mut t_29: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_30: Tstrata_types_Json;
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_22[__nm_ix(t_26)].clone();
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_30 = k_strata_kernel_json_of_std_287cb633(t_25.f_1);
t_24 = k_std_map_insert_a965dc39_u(t_29, t_24, t_25.f_0, t_30);
t_26 = (t_26).wrapping_add(1u64);
}
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_24)) };
}
_ => {
__nm_trap();
}
}
}
return r_31;
}

pub fn k_strata_kernel_json_str_a5e0b490(mut a0: Arc<String>) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a0)) };
}

pub fn k_strata_kernel_json_str_array_aed2592a_u(mut a0: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_Value>>) -> Arc<String> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: u64;
let mut t_2: u64;
t_0 = Arc::new(Vec::<Arc<String>>::new());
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
return k_strata_kernel_json_str_join_b483ab00_u(t_0, __nm_t1cbe2c3134e0ac8e(), __nm_tb6de26b1bbd9d889());
}

pub fn k_strata_kernel_json_str_join_b483ab00_u(mut a0: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a2: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_2: u64;
let mut t_3: u64;
let mut x_8: Arc<String>;
let mut t_9: Arc<String>;
t_0 = __nm_t3776096e9733584b();
t_2 = 0u64;
t_3 = (a0.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.json.str.join");
let mut t_1: Arc<String>;
let mut t_5: u8;
let mut r_7: Arc<String>;
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a0[__nm_ix(t_2)].clone();
t_5 = __nm_seq(&*{t_0.clone()}, &*{""});
if (t_5) != 0 {
r_7 = t_1;
} else {
let mut t_6: Arc<String>;
t_6 = __nm_cat(t_0, &*{","});
r_7 = __nm_cat(t_6, &*{t_1});
}
t_0 = r_7;
t_2 = (t_2).wrapping_add(1u64);
}
x_8 = t_0;
t_9 = __nm_cat(a1, &*{x_8});
return __nm_cat(t_9, &*{a2});
}

pub fn k_strata_kernel_json_str_map_96923a8a_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>, mut a2: Tstd_Map_53439446) -> Arc<String> {
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
let mut t_10: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> Arc<String>>;
let mut t_11: Arc<Vec<Arc<String>>>;
let mut t_12: u64;
let mut t_13: u64;
t_0 = k_std_map_entries_53c3aff2(a2);
t_10 = { let __c0 = a0; let __c1 = a1; (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> Arc<String> { k_strata_kernel_json_str_map_96923a8a_u_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> Arc<String>>) };
t_11 = Arc::new(Vec::<Arc<String>>::new());
t_12 = 0u64;
t_13 = (t_0.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.json.str.map");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
{ let __v = (&*(t_10.clone()))(t_0[__nm_ix(t_12)].clone()); __nm_push("strata.kernel.json.str.map", &mut t_11, __v); }
t_12 = (t_12).wrapping_add(1u64);
}
return k_strata_kernel_json_str_join_b483ab00_u(t_11, __nm_td7e78ef9a5a89079(), __nm_t26b4f4068c15591b());
}

pub fn k_strata_kernel_json_str_map_96923a8a_u_l_1(mut cp_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut cp_8: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>, mut a0: Tstd_Tuple2_dbd99d95) -> Arc<String> {
let mut t_3: Tstrata_types_Json;
let mut t_4: Arc<String>;
let mut t_5: Tstrata_types_Json;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_9: Arc<String>;
t_3 = (&*(cp_2))(a0.f_0);
t_4 = k_strata_kernel_json_key_6b191010(t_3);
t_5 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_4)) };
t_6 = k_strata_kernel_json_text_9f83c7e0(t_5);
t_7 = __nm_cat(t_6, &*{":"});
t_9 = (&*(cp_8))(a0.f_1);
return __nm_cat(t_7, &*{t_9});
}

pub fn k_strata_kernel_json_str_types_ObjectTypeI_9c4fc3ab(mut a0: Tstrata_types_ObjectTypeId) -> Arc<String> {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
return k_strata_kernel_json_str_via_633b9aef_u(t_0, a0.f_0);
}

pub fn k_strata_kernel_json_str_types_PrincipalId_464e2c8e(mut a0: Tstrata_types_PrincipalId) -> Arc<String> {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
return k_strata_kernel_json_str_via_633b9aef_u(t_0, a0.f_0);
}

pub fn k_strata_kernel_json_str_types_RecordId_d5579923(mut a0: Tstrata_types_RecordId) -> Arc<String> {
let mut t_0: Arc<dyn Fn(u64) -> Tstrata_types_Json>;
t_0 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
return k_strata_kernel_json_str_via_557ae7ec_u(t_0, a0.f_0);
}

pub fn k_strata_kernel_json_str_types_Record_07f4e56f(mut a0: Tstrata_types_Record) -> Arc<String> {
let mut x_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut x_6: Arc<Vec<Arc<String>>>;
let mut t_7: Arc<dyn Fn(u64) -> Tstrata_types_Json>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut x_10: Arc<Vec<Arc<String>>>;
let mut t_11: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<String>>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut x_14: Arc<Vec<Arc<String>>>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut x_17: Arc<Vec<Arc<String>>>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut x_20: Arc<Vec<Arc<String>>>;
let mut t_21: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>;
let mut t_22: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut x_25: Arc<Vec<Arc<String>>>;
x_0 = k_strata_kernel_json_str_types_Record_07f4e56f_kb3c672dc();
t_1 = k_strata_kernel_json_str_types_RecordId_d5579923(a0.f_0);
t_2 = __nm_cat(__nm_t5183519a1d341112(), &*{t_1});
x_3 = { let mut __t = x_0; let __v = t_2; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_4 = k_strata_kernel_json_str_types_ObjectTypeI_9c4fc3ab(a0.f_1);
t_5 = __nm_cat(__nm_tc55b9816a1e765fb(), &*{t_4});
x_6 = { let mut __t = x_3; let __v = t_5; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_7 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
t_8 = k_strata_kernel_json_str_via_557ae7ec_u(t_7, a0.f_2);
t_9 = __nm_cat(__nm_tb85598ec2d5aab49(), &*{t_8});
x_10 = { let mut __t = x_6; let __v = t_9; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_11 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<String> { k_strata_kernel_json_str_types_PrincipalId_464e2c8e(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<String>>) };
t_12 = k_strata_kernel_json_str_option_d6342559_u(t_11, a0.f_3);
t_13 = __nm_cat(__nm_t717fa1754842f007(), &*{t_12});
x_14 = { let mut __t = x_10; let __v = t_13; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_15 = k_strata_kernel_json_str_types_Timestamp_321239bf(a0.f_4);
t_16 = __nm_cat(__nm_t3046589f5fc2e544(), &*{t_15});
x_17 = { let mut __t = x_14; let __v = t_16; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_18 = k_strata_kernel_json_str_types_Timestamp_321239bf(a0.f_5);
t_19 = __nm_cat(__nm_tf2bdf63fb26484ef(), &*{t_18});
x_20 = { let mut __t = x_17; let __v = t_19; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_21 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_22 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<String> { k_strata_kernel_json_str_types_Value_7f808bc4(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>) };
t_23 = k_strata_kernel_json_str_map_96923a8a_u(t_21, t_22, a0.f_6);
t_24 = __nm_cat(__nm_t03e0e6dea84d9f7d(), &*{t_23});
x_25 = { let mut __t = x_20; let __v = t_24; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
return k_strata_kernel_json_str_join_b483ab00_u(x_25, __nm_td7e78ef9a5a89079(), __nm_t26b4f4068c15591b());
}

fn k_strata_kernel_json_str_types_Record_07f4e56f_kb3c672dc__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_json_str_types_Record_07f4e56f_kb3c672dc() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_str_types_Record_07f4e56f_kb3c672dc, k_strata_kernel_json_str_types_Record_07f4e56f_kb3c672dc__nm_init)) }

pub fn k_strata_kernel_json_str_types_Timestamp_321239bf(mut a0: Tstrata_types_Timestamp) -> Arc<String> {
let mut t_0: Arc<dyn Fn(i64) -> Tstrata_types_Json>;
t_0 = { (Arc::new(move |_a0: i64| -> Tstrata_types_Json { k_strata_kernel_json_i64_7274323c(_a0) }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>) };
return k_strata_kernel_json_str_via_a1ced0dd_u(t_0, a0.f_0);
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4(mut a0: Tstrata_types_Value) -> Arc<String> {
let mut r_23: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_23 = __nm_t9b6f773ca321876b();
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_0: u8;
let mut t_1: Arc<dyn Fn(u8) -> Tstrata_types_Json>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: u8| -> Tstrata_types_Json { k_strata_kernel_json_bool_34b91b0e(_a0) }) as Arc<dyn Fn(u8) -> Tstrata_types_Json>) };
t_2 = k_strata_kernel_json_str_via_eee8bc13_u(t_1, v_0);
t_3 = __nm_cat(__nm_td581b20c7077afd4(), &*{t_2});
r_23 = __nm_cat(t_3, &*{"}"});
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_4: i64;
let mut t_5: Arc<dyn Fn(i64) -> Tstrata_types_Json>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: i64| -> Tstrata_types_Json { k_strata_kernel_json_i64_7274323c(_a0) }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>) };
t_6 = k_strata_kernel_json_str_via_a1ced0dd_u(t_5, v_4);
t_7 = __nm_cat(__nm_t86c1a12869404014(), &*{t_6});
r_23 = __nm_cat(t_7, &*{"}"});
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_10 = k_strata_kernel_json_str_via_633b9aef_u(t_9, v_8);
t_11 = __nm_cat(__nm_t37e236fe44b47346(), &*{t_10});
r_23 = __nm_cat(t_11, &*{"}"});
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_12: i64;
let mut t_13: Arc<dyn Fn(i64) -> Tstrata_types_Json>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
v_12 = __f0;
t_13 = { (Arc::new(move |_a0: i64| -> Tstrata_types_Json { k_strata_kernel_json_i64_7274323c(_a0) }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>) };
t_14 = k_strata_kernel_json_str_via_a1ced0dd_u(t_13, v_12);
t_15 = __nm_cat(__nm_t5abcc2f43b5de8f2(), &*{t_14});
r_23 = __nm_cat(t_15, &*{"}"});
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_16: Tstrata_types_RecordId;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
v_16 = __f0;
t_17 = k_strata_kernel_json_str_types_RecordId_d5579923(v_16);
t_18 = __nm_cat(__nm_t19a8ac2a85bdac0e(), &*{t_17});
r_23 = __nm_cat(t_18, &*{"}"});
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_19: Arc<Vec<Tstrata_types_Value>>;
let mut t_20: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
v_19 = __f0;
t_20 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<String> { k_strata_kernel_json_str_types_Value_7f808bc4(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>) };
t_21 = k_strata_kernel_json_str_array_aed2592a_u(t_20, v_19);
t_22 = __nm_cat(__nm_tc6a75dc591a18b2d(), &*{t_21});
r_23 = __nm_cat(t_22, &*{"}"});
}
_ => {
__nm_trap();
}
}
}
return r_23;
}

pub fn k_strata_kernel_json_str_via_557ae7ec_u(mut a0: Arc<dyn Fn(u64) -> Tstrata_types_Json>, mut a1: u64) -> Arc<String> {
let mut t_0: Tstrata_types_Json;
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_json_str_via_633b9aef_u(mut a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>, mut a1: Arc<String>) -> Arc<String> {
let mut t_0: Tstrata_types_Json;
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_json_str_via_a1ced0dd_u(mut a0: Arc<dyn Fn(i64) -> Tstrata_types_Json>, mut a1: i64) -> Arc<String> {
let mut t_0: Tstrata_types_Json;
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_json_str_via_eee8bc13_u(mut a0: Arc<dyn Fn(u8) -> Tstrata_types_Json>, mut a1: u8) -> Arc<String> {
let mut t_0: Tstrata_types_Json;
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_json_text_9f83c7e0(mut a0: Tstrata_types_Json) -> Arc<String> {
let mut t_0: Arc<Vec<u8>>;
let mut t_1: Arc<Vec<u8>>;
let mut t_2: Arc<Vec<u8>>;
t_0 = k_strata_kernel_json_text_9f83c7e0_k1aca4643();
t_1 = k_strata_kernel_json_text_to_21d367a0_u(a0, t_0);
t_2 = k_std_unicode_bytes_of_93048f3a(t_1);
if (((((std::str::from_utf8(&*{t_2.clone()}).is_ok() as u8)) == (0u8)) as u8)) != 0 {
__nm_fail("strata.kernel.json.text", &*{"str.ofBytes: not valid UTF-8"});
} else {
}
return (match std::str::from_utf8(&*{t_2}) { Ok(__nm_s) => { __nm_alloc(__nm_s.len()); Arc::new(String::from(__nm_s)) }, Err(_) => __nm_trap() });
}

fn k_strata_kernel_json_text_9f83c7e0_k1aca4643__nm_init() -> Arc<Vec<u8>> {
return Arc::new(Vec::<u8>::new());
}

pub fn k_strata_kernel_json_text_9f83c7e0_k1aca4643() -> Arc<Vec<u8>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_text_9f83c7e0_k1aca4643, k_strata_kernel_json_text_9f83c7e0_k1aca4643__nm_init)) }

pub fn k_strata_kernel_json_text_to_21d367a0_u(mut a0: Tstrata_types_Json, mut a1: Arc<Vec<u8>>) -> Arc<Vec<u8>> {
let mut r_45: Arc<Vec<u8>>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_0: Arc<Vec<u8>>;
t_0 = k_std_str_bytes_33c0a508(__nm_t77413b11a83af426());
r_45 = k_std_array_concat_83910b24_u(a1, t_0);
}
__nm_Tstrata_types_Json::C1(__f0) => {
let mut v_1: u8;
let mut r_4: Arc<Vec<u8>>;
v_1 = __f0;
if (v_1) != 0 {
let mut t_2: Arc<Vec<u8>>;
t_2 = k_std_str_bytes_33c0a508(__nm_t604a7d77e9238547());
r_4 = k_std_array_concat_83910b24_u(a1, t_2);
} else {
let mut t_3: Arc<Vec<u8>>;
t_3 = k_std_str_bytes_33c0a508(__nm_tb4fa2cc3b3605c12());
r_4 = k_std_array_concat_83910b24_u(a1, t_3);
}
r_45 = r_4;
}
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_5: Arc<String>;
let mut t_6: Arc<Vec<u8>>;
v_5 = __f0;
t_6 = k_std_str_bytes_33c0a508(v_5);
r_45 = k_std_array_concat_83910b24_u(a1, t_6);
}
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_7: Arc<String>;
let mut t_8: Arc<Vec<u8>>;
let mut t_9: Arc<Vec<u8>>;
v_7 = __f0;
t_8 = { let mut __t = a1; let __v = 34u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_9 = k_strata_kernel_json_escape_to_a41e4b36_u(t_8, v_7);
r_45 = { let mut __t = t_9; let __v = 34u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_Json>>;
let mut t_11: Arc<Vec<u8>>;
let mut t_12: Arc<Vec<u8>>;
let mut t_14: u64;
let mut t_15: u64;
v_10 = __f0;
t_11 = { let mut __t = a1; let __v = 91u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_12 = t_11;
t_14 = 0u64;
t_15 = (v_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.text_to");
let mut t_13: Tstrata_types_Json;
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: u8;
let mut t_22: u8;
let mut r_23: Arc<Vec<u8>>;
let mut x_24: Arc<Vec<u8>>;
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
__nm_fail("strata.kernel.json.text_to", &*{"array: out of bounds"});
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
r_45 = { let mut __t = t_12; let __v = 93u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_25: Tstd_Map_3e2222ea;
let mut t_26: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_27: Arc<Vec<u8>>;
let mut t_28: Arc<Vec<u8>>;
let mut t_30: u64;
let mut t_31: u64;
v_25 = __f0;
t_26 = k_std_map_entries_cdcfb600(v_25);
t_27 = { let mut __t = a1; let __v = 123u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.json.text_to");
let mut t_29: Tstd_Tuple2_10f8778a;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: u8;
let mut t_38: u8;
let mut r_39: Arc<Vec<u8>>;
let mut x_40: Arc<Vec<u8>>;
let mut t_41: Arc<Vec<u8>>;
let mut t_42: Arc<Vec<u8>>;
let mut t_43: Arc<Vec<u8>>;
let mut t_44: Arc<Vec<u8>>;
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
__nm_fail("strata.kernel.json.text_to", &*{"array: out of bounds"});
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
t_41 = { let mut __t = x_40; let __v = 34u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_42 = k_strata_kernel_json_escape_to_a41e4b36_u(t_41, t_29.f_0);
t_43 = { let mut __t = t_42; let __v = 34u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_44 = { let mut __t = t_43; let __v = 58u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_28 = k_strata_kernel_json_text_to_21d367a0_u(t_29.f_1, t_44);
t_30 = (t_30).wrapping_add(1u64);
}
r_45 = { let mut __t = t_28; let __v = 125u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_45;
}

pub fn k_strata_kernel_json_types_AgentPolicy_768f4c28(mut a0: Tstrata_types_AgentPolicy) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AgentPolicy::C0 => {
r_0 = k_strata_kernel_json_types_AgentPolicy_768f4c28_kfa579ba8();
}
__nm_Tstrata_types_AgentPolicy::C1 => {
r_0 = k_strata_kernel_json_types_AgentPolicy_768f4c28_ka1df3bba();
}
__nm_Tstrata_types_AgentPolicy::C2 => {
r_0 = k_strata_kernel_json_types_AgentPolicy_768f4c28_k8ceb474a();
}
__nm_Tstrata_types_AgentPolicy::C3 => {
r_0 = k_strata_kernel_json_types_AgentPolicy_768f4c28_ke629cdb1();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_AgentPolicy_768f4c28_k8ceb474a__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_tcacc9c1d1729675f())) };
}

pub fn k_strata_kernel_json_types_AgentPolicy_768f4c28_k8ceb474a() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_AgentPolicy_768f4c28_k8ceb474a, k_strata_kernel_json_types_AgentPolicy_768f4c28_k8ceb474a__nm_init)) }

fn k_strata_kernel_json_types_AgentPolicy_768f4c28_ka1df3bba__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_tdc869f20bcff2138())) };
}

pub fn k_strata_kernel_json_types_AgentPolicy_768f4c28_ka1df3bba() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_AgentPolicy_768f4c28_ka1df3bba, k_strata_kernel_json_types_AgentPolicy_768f4c28_ka1df3bba__nm_init)) }

fn k_strata_kernel_json_types_AgentPolicy_768f4c28_ke629cdb1__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t68f90235461906e8())) };
}

pub fn k_strata_kernel_json_types_AgentPolicy_768f4c28_ke629cdb1() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_AgentPolicy_768f4c28_ke629cdb1, k_strata_kernel_json_types_AgentPolicy_768f4c28_ke629cdb1__nm_init)) }

fn k_strata_kernel_json_types_AgentPolicy_768f4c28_kfa579ba8__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_te509cecb2c0815df())) };
}

pub fn k_strata_kernel_json_types_AgentPolicy_768f4c28_kfa579ba8() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_AgentPolicy_768f4c28_kfa579ba8, k_strata_kernel_json_types_AgentPolicy_768f4c28_kfa579ba8__nm_init)) }

pub fn k_strata_kernel_json_types_AggregateDef_b87d28b2(mut a0: Tstrata_types_AggregateDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstrata_types_Json;
let mut x_3: Tstd_Map_3e2222ea;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Tstrata_types_Json;
let mut x_6: Tstd_Map_3e2222ea;
let mut r_10: Tstd_Map_3e2222ea;
let mut x_11: Tstd_Map_3e2222ea;
let mut r_15: Tstd_Map_3e2222ea;
let mut x_16: Tstd_Map_3e2222ea;
let mut r_20: Tstd_Map_3e2222ea;
let mut x_21: Tstd_Map_3e2222ea;
let mut r_25: Tstd_Map_3e2222ea;
let mut x_26: Tstd_Map_3e2222ea;
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_28: Tstrata_types_Json;
let mut x_29: Tstd_Map_3e2222ea;
let mut t_30: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_31: Tstrata_types_Json;
let mut x_32: Tstd_Map_3e2222ea;
let mut r_36: Tstd_Map_3e2222ea;
let mut x_37: Tstd_Map_3e2222ea;
let mut r_41: Tstd_Map_3e2222ea;
let mut x_42: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_AggregateId_664294fe(a0.f_0);
x_3 = k_std_map_insert_a965dc39_u(t_1, x_0, __nm_tfde4253a55b7c4de(), t_2);
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_types_AggregateKind_7a90d894(a0.f_1);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, __nm_t08f0939b59186bba(), t_5);
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_10 = x_6;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_7: Tstrata_types_FieldId;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstrata_types_Json;
v_7 = __f0;
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_7);
r_10 = k_std_map_insert_a965dc39_u(t_8, x_6, __nm_t9314295f797c7411(), t_9);
}
_ => {
__nm_trap();
}
}
}
x_11 = r_10;
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_15 = x_11;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_12: Tstrata_types_FieldId;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_14: Tstrata_types_Json;
v_12 = __f0;
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_12);
r_15 = k_std_map_insert_a965dc39_u(t_13, x_11, __nm_t4598f97d3fb2b494(), t_14);
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_20 = x_16;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_17: Tstrata_types_FieldId;
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_19: Tstrata_types_Json;
v_17 = __f0;
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_19 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_17);
r_20 = k_std_map_insert_a965dc39_u(t_18, x_16, __nm_td022ee7d29a2ba41(), t_19);
}
_ => {
__nm_trap();
}
}
}
x_21 = r_20;
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_25 = x_21;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_22: u32;
let mut t_23: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_24: Tstrata_types_Json;
v_22 = __f0;
t_23 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_24 = k_strata_kernel_json_u32_b573195b(v_22);
r_25 = k_std_map_insert_a965dc39_u(t_23, x_21, __nm_t6ddbb70841566b0d(), t_24);
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_json_bool_34b91b0e(a0.f_6);
x_29 = k_std_map_insert_a965dc39_u(t_27, x_26, __nm_t5c2699dfcb53362e(), t_28);
t_30 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_31 = k_strata_kernel_json_u32_b573195b(a0.f_7);
x_32 = k_std_map_insert_a965dc39_u(t_30, x_29, __nm_t091fd52a74634f64(), t_31);
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d2b846bf::C0 => {
r_36 = x_32;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
let mut v_33: Tstrata_types_TimeBucket;
let mut t_34: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_35: Tstrata_types_Json;
v_33 = __f0;
t_34 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_35 = k_strata_kernel_json_types_TimeBucket_add7b2ff(v_33);
r_36 = k_std_map_insert_a965dc39_u(t_34, x_32, __nm_t3aa5b753ed597178(), t_35);
}
_ => {
__nm_trap();
}
}
}
x_37 = r_36;
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ff8609c::C0 => {
r_41 = x_37;
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
let mut v_38: Tstrata_types_SummaryDecl;
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_40: Tstrata_types_Json;
v_38 = __f0;
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = k_strata_kernel_json_types_SummaryDecl_98a3dcd7(v_38);
r_41 = k_std_map_insert_a965dc39_u(t_39, x_37, __nm_t58711169396ded5c(), t_40);
}
_ => {
__nm_trap();
}
}
}
x_42 = r_41;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_42)) };
}

pub fn k_strata_kernel_json_types_AggregateId_664294fe(mut a0: Tstrata_types_AggregateId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_AggregateKind_7a90d894(mut a0: Tstrata_types_AggregateKind) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AggregateKind::C0 => {
r_0 = k_strata_kernel_json_types_AggregateKind_7a90d894_k7fc4c5b1();
}
__nm_Tstrata_types_AggregateKind::C1 => {
r_0 = k_strata_kernel_json_types_AggregateKind_7a90d894_k090a4bf0();
}
__nm_Tstrata_types_AggregateKind::C2 => {
r_0 = k_strata_kernel_json_types_AggregateKind_7a90d894_kbf73edfe();
}
__nm_Tstrata_types_AggregateKind::C3 => {
r_0 = k_strata_kernel_json_types_AggregateKind_7a90d894_k6d438007();
}
__nm_Tstrata_types_AggregateKind::C4 => {
r_0 = k_strata_kernel_json_types_AggregateKind_7a90d894_k5acb7246();
}
__nm_Tstrata_types_AggregateKind::C5 => {
r_0 = k_strata_kernel_json_types_AggregateKind_7a90d894_k614fe634();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_AggregateKind_7a90d894_k090a4bf0__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t5e8dab58c082b3c4())) };
}

pub fn k_strata_kernel_json_types_AggregateKind_7a90d894_k090a4bf0() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_AggregateKind_7a90d894_k090a4bf0, k_strata_kernel_json_types_AggregateKind_7a90d894_k090a4bf0__nm_init)) }

fn k_strata_kernel_json_types_AggregateKind_7a90d894_k5acb7246__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_tb6e10fcb77c8a0dd())) };
}

pub fn k_strata_kernel_json_types_AggregateKind_7a90d894_k5acb7246() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_AggregateKind_7a90d894_k5acb7246, k_strata_kernel_json_types_AggregateKind_7a90d894_k5acb7246__nm_init)) }

fn k_strata_kernel_json_types_AggregateKind_7a90d894_k614fe634__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_te10431b82748102b())) };
}

pub fn k_strata_kernel_json_types_AggregateKind_7a90d894_k614fe634() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_AggregateKind_7a90d894_k614fe634, k_strata_kernel_json_types_AggregateKind_7a90d894_k614fe634__nm_init)) }

fn k_strata_kernel_json_types_AggregateKind_7a90d894_k6d438007__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t37c98e74c8b04643())) };
}

pub fn k_strata_kernel_json_types_AggregateKind_7a90d894_k6d438007() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_AggregateKind_7a90d894_k6d438007, k_strata_kernel_json_types_AggregateKind_7a90d894_k6d438007__nm_init)) }

fn k_strata_kernel_json_types_AggregateKind_7a90d894_k7fc4c5b1__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t991a18b1bd070677())) };
}

pub fn k_strata_kernel_json_types_AggregateKind_7a90d894_k7fc4c5b1() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_AggregateKind_7a90d894_k7fc4c5b1, k_strata_kernel_json_types_AggregateKind_7a90d894_k7fc4c5b1__nm_init)) }

fn k_strata_kernel_json_types_AggregateKind_7a90d894_kbf73edfe__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t25f64849792edc65())) };
}

pub fn k_strata_kernel_json_types_AggregateKind_7a90d894_kbf73edfe() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_AggregateKind_7a90d894_kbf73edfe, k_strata_kernel_json_types_AggregateKind_7a90d894_kbf73edfe__nm_init)) }

pub fn k_strata_kernel_json_types_ArithOp_14a2a37e(mut a0: Tstrata_types_ArithOp) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArithOp::C0 => {
r_0 = k_strata_kernel_json_types_ArithOp_14a2a37e_k7d274f72();
}
__nm_Tstrata_types_ArithOp::C1 => {
r_0 = k_strata_kernel_json_types_ArithOp_14a2a37e_k3246b134();
}
__nm_Tstrata_types_ArithOp::C2 => {
r_0 = k_strata_kernel_json_types_ArithOp_14a2a37e_k0049d59c();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_ArithOp_14a2a37e_k0049d59c__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t801f2af787b00396())) };
}

pub fn k_strata_kernel_json_types_ArithOp_14a2a37e_k0049d59c() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_ArithOp_14a2a37e_k0049d59c, k_strata_kernel_json_types_ArithOp_14a2a37e_k0049d59c__nm_init)) }

fn k_strata_kernel_json_types_ArithOp_14a2a37e_k3246b134__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t1882befd40aa4ef6())) };
}

pub fn k_strata_kernel_json_types_ArithOp_14a2a37e_k3246b134() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_ArithOp_14a2a37e_k3246b134, k_strata_kernel_json_types_ArithOp_14a2a37e_k3246b134__nm_init)) }

fn k_strata_kernel_json_types_ArithOp_14a2a37e_k7d274f72__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t8c1c9c3abd68b438())) };
}

pub fn k_strata_kernel_json_types_ArithOp_14a2a37e_k7d274f72() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_ArithOp_14a2a37e_k7d274f72, k_strata_kernel_json_types_ArithOp_14a2a37e_k7d274f72__nm_init)) }

pub fn k_strata_kernel_json_types_BranchTest_f5c6328b(mut a0: Tstrata_types_BranchTest) -> Tstrata_types_Json {
let mut r_18: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_BranchTest::C0(__f0) => {
let mut v_0: Arc<String>;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstd_Map_3e2222ea;
let mut x_3: Tstd_Map_3e2222ea;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Tstrata_types_Json;
let mut x_6: Tstd_Map_3e2222ea;
let mut t_7: Tstrata_types_Json;
let mut t_8: Tstd_Map_3e2222ea;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
x_3 = k_std_map_empty_0cbb3f3c();
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_str_a5e0b490(v_0);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, __nm_t52e0a0cdbf660560(), t_5);
t_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_6)) };
t_8 = k_std_map_insert_a965dc39_u(t_1, t_2, __nm_tcaa1f5a310309e13(), t_7);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_8)) };
}
__nm_Tstrata_types_BranchTest::C1(__f0) => {
let mut v_9: Tstrata_types_Expr;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Map_3e2222ea;
let mut x_12: Tstd_Map_3e2222ea;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_14: Tstrata_types_Json;
let mut x_15: Tstd_Map_3e2222ea;
let mut t_16: Tstrata_types_Json;
let mut t_17: Tstd_Map_3e2222ea;
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_empty_0cbb3f3c();
x_12 = k_std_map_empty_0cbb3f3c();
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_Expr_91450e05(v_9);
x_15 = k_std_map_insert_a965dc39_u(t_13, x_12, __nm_tfb4ab9dc95bbb5e5(), t_14);
t_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_15)) };
t_17 = k_std_map_insert_a965dc39_u(t_10, t_11, __nm_t7630958b9f95a915(), t_16);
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
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
r_0 = k_strata_kernel_json_types_CmpOp_88f73682_k9cac7619();
}
__nm_Tstrata_types_CmpOp::C1 => {
r_0 = k_strata_kernel_json_types_CmpOp_88f73682_k8f134f14();
}
__nm_Tstrata_types_CmpOp::C2 => {
r_0 = k_strata_kernel_json_types_CmpOp_88f73682_kb01c8ee1();
}
__nm_Tstrata_types_CmpOp::C3 => {
r_0 = k_strata_kernel_json_types_CmpOp_88f73682_k05f42610();
}
__nm_Tstrata_types_CmpOp::C4 => {
r_0 = k_strata_kernel_json_types_CmpOp_88f73682_k603071b9();
}
__nm_Tstrata_types_CmpOp::C5 => {
r_0 = k_strata_kernel_json_types_CmpOp_88f73682_k172ad345();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_CmpOp_88f73682_k05f42610__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t6770e3b2411c4af5())) };
}

pub fn k_strata_kernel_json_types_CmpOp_88f73682_k05f42610() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_CmpOp_88f73682_k05f42610, k_strata_kernel_json_types_CmpOp_88f73682_k05f42610__nm_init)) }

fn k_strata_kernel_json_types_CmpOp_88f73682_k172ad345__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_ta77362d9babd5416())) };
}

pub fn k_strata_kernel_json_types_CmpOp_88f73682_k172ad345() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_CmpOp_88f73682_k172ad345, k_strata_kernel_json_types_CmpOp_88f73682_k172ad345__nm_init)) }

fn k_strata_kernel_json_types_CmpOp_88f73682_k603071b9__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_tf87d3f2dc54641d5())) };
}

pub fn k_strata_kernel_json_types_CmpOp_88f73682_k603071b9() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_CmpOp_88f73682_k603071b9, k_strata_kernel_json_types_CmpOp_88f73682_k603071b9__nm_init)) }

fn k_strata_kernel_json_types_CmpOp_88f73682_k8f134f14__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t7513a9f035c9289e())) };
}

pub fn k_strata_kernel_json_types_CmpOp_88f73682_k8f134f14() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_CmpOp_88f73682_k8f134f14, k_strata_kernel_json_types_CmpOp_88f73682_k8f134f14__nm_init)) }

fn k_strata_kernel_json_types_CmpOp_88f73682_k9cac7619__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t57ec61f02b1c17d0())) };
}

pub fn k_strata_kernel_json_types_CmpOp_88f73682_k9cac7619() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_CmpOp_88f73682_k9cac7619, k_strata_kernel_json_types_CmpOp_88f73682_k9cac7619__nm_init)) }

fn k_strata_kernel_json_types_CmpOp_88f73682_kb01c8ee1__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t5c077be5ffeb3b1d())) };
}

pub fn k_strata_kernel_json_types_CmpOp_88f73682_kb01c8ee1() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_CmpOp_88f73682_kb01c8ee1, k_strata_kernel_json_types_CmpOp_88f73682_kb01c8ee1__nm_init)) }

pub fn k_strata_kernel_json_types_DurationUnit_59f13873(mut a0: Tstrata_types_DurationUnit) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DurationUnit::C0 => {
r_0 = k_strata_kernel_json_types_DurationUnit_59f13873_kd5358071();
}
__nm_Tstrata_types_DurationUnit::C1 => {
r_0 = k_strata_kernel_json_types_DurationUnit_59f13873_k38d43dd9();
}
__nm_Tstrata_types_DurationUnit::C2 => {
r_0 = k_strata_kernel_json_types_DurationUnit_59f13873_k2fd02e88();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_DurationUnit_59f13873_k2fd02e88__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t28dc32f0d683527c())) };
}

pub fn k_strata_kernel_json_types_DurationUnit_59f13873_k2fd02e88() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_DurationUnit_59f13873_k2fd02e88, k_strata_kernel_json_types_DurationUnit_59f13873_k2fd02e88__nm_init)) }

fn k_strata_kernel_json_types_DurationUnit_59f13873_k38d43dd9__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t7482a9b637f8143b())) };
}

pub fn k_strata_kernel_json_types_DurationUnit_59f13873_k38d43dd9() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_DurationUnit_59f13873_k38d43dd9, k_strata_kernel_json_types_DurationUnit_59f13873_k38d43dd9__nm_init)) }

fn k_strata_kernel_json_types_DurationUnit_59f13873_kd5358071__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t87dc2d628019c203())) };
}

pub fn k_strata_kernel_json_types_DurationUnit_59f13873_kd5358071() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_DurationUnit_59f13873_kd5358071, k_strata_kernel_json_types_DurationUnit_59f13873_kd5358071__nm_init)) }

pub fn k_strata_kernel_json_types_Expr_91450e05(mut a0: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut r_217: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
v_0 = __f0;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o5(v_0);
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_5: Tstrata_types_Scope;
let mut v_6: Arc<String>;
v_5 = __f0;
v_6 = __f1;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o6(v_5, v_6);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_16: Tstrata_types_Scope;
let mut v_17: Arc<String>;
let mut v_18: Arc<String>;
v_16 = __f0;
v_17 = __f1;
v_18 = __f2;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o0(v_16, v_17, v_18);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_30: Arc<String>;
v_30 = __f0;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o7(v_30);
}
__nm_Tstrata_types_Expr::C4 => {
r_217 = k_strata_kernel_json_types_Expr_91450e05_k490051a6();
}
__nm_Tstrata_types_Expr::C5 => {
r_217 = k_strata_kernel_json_types_Expr_91450e05_ke5ed4614();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
let mut v_35: Tstrata_types_RoleId;
v_35 = __f0;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o8(v_35);
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_40: Tstrata_types_Expr;
v_40 = __f0;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o9(v_40);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_45: Arc<Vec<Tstrata_types_Expr>>;
v_45 = __f0;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o10(v_45);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_51: Arc<Vec<Tstrata_types_Expr>>;
v_51 = __f0;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o11(v_51);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_57: Tstrata_types_CmpOp;
let mut v_58: Tstrata_types_Expr;
let mut v_59: Tstrata_types_Expr;
v_57 = __f0;
v_58 = __f1;
v_59 = __f2;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o1(v_57, v_58, v_59);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_71: Tstrata_types_Expr;
let mut v_72: Tstrata_types_Expr;
v_71 = __f0;
v_72 = __f1;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o12(v_71, v_72);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_82: Tstrata_types_Expr;
v_82 = __f0;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o13(v_82);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_87: Tstrata_types_Expr;
v_87 = __f0;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o14(v_87);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_92: Tstrata_types_Expr;
v_92 = __f0;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o15(v_92);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_97: Tstrata_types_Expr;
let mut v_98: Tstrata_types_Expr;
v_97 = __f0;
v_98 = __f1;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o16(v_97, v_98);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_108: Tstrata_types_Expr;
let mut v_109: Tstrata_types_Expr;
v_108 = __f0;
v_109 = __f1;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o17(v_108, v_109);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_119: Tstrata_types_Expr;
v_119 = __f0;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o18(v_119);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_124: Tstrata_types_Expr;
v_124 = __f0;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o19(v_124);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_129: Tstrata_types_Expr;
v_129 = __f0;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o20(v_129);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_134: Tstrata_types_Expr;
let mut v_135: Tstrata_types_Expr;
let mut v_136: Tstrata_types_Expr;
let mut v_137: Tstrata_types_Expr;
v_134 = __f0;
v_135 = __f1;
v_136 = __f2;
v_137 = __f3;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o2(v_134, v_135, v_136, v_137);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_151: Tstrata_types_Expr;
let mut v_152: Tstrata_types_Expr;
let mut v_153: Tstrata_types_Expr;
v_151 = __f0;
v_152 = __f1;
v_153 = __f2;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o3(v_151, v_152, v_153);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_165: Tstrata_types_ArithOp;
let mut v_166: Tstrata_types_Expr;
let mut v_167: Tstrata_types_Expr;
v_165 = __f0;
v_166 = __f1;
v_167 = __f2;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o4(v_165, v_166, v_167);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_179: Tstrata_types_Expr;
let mut v_180: Tstrata_types_Expr;
v_179 = __f0;
v_180 = __f1;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o21(v_179, v_180);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_190: Tstrata_types_DurationUnit;
let mut v_191: Tstrata_types_Expr;
v_190 = __f0;
v_191 = __f1;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o22(v_190, v_191);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_201: Tstrata_types_Expr;
let mut v_202: Tstrata_types_Expr;
v_201 = __f0;
v_202 = __f1;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o23(v_201, v_202);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_212: Tstrata_types_Expr;
v_212 = __f0;
r_217 = k_strata_kernel_json_types_Expr_91450e05_o24(v_212);
}
_ => {
__nm_trap();
}
}
}
return r_217;
}

fn k_strata_kernel_json_types_Expr_91450e05_k490051a6__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t4e8cd1d8a0ce97a0())) };
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k490051a6() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_Expr_91450e05_k490051a6, k_strata_kernel_json_types_Expr_91450e05_k490051a6__nm_init)) }

fn k_strata_kernel_json_types_Expr_91450e05_k9a4f495c__nm_init() -> Arc<Vec<Tstrata_types_Json>> {
return Arc::new(Vec::<Tstrata_types_Json>::new());
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k9a4f495c() -> Arc<Vec<Tstrata_types_Json>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_Expr_91450e05_k9a4f495c, k_strata_kernel_json_types_Expr_91450e05_k9a4f495c__nm_init)) }

fn k_strata_kernel_json_types_Expr_91450e05_ke5ed4614__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t2251846ea946e2a7())) };
}

pub fn k_strata_kernel_json_types_Expr_91450e05_ke5ed4614() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_Expr_91450e05_ke5ed4614, k_strata_kernel_json_types_Expr_91450e05_ke5ed4614__nm_init)) }

pub fn k_strata_kernel_json_types_Expr_91450e05_o0(mut v_16: Tstrata_types_Scope, mut v_17: Arc<String>, mut v_18: Arc<String>) -> Tstrata_types_Json {
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_20: Tstd_Map_3e2222ea;
let mut t_21: Arc<Vec<Tstrata_types_Json>>;
let mut t_22: Tstrata_types_Json;
let mut t_23: Arc<Vec<Tstrata_types_Json>>;
let mut t_24: Tstrata_types_Json;
let mut t_25: Arc<Vec<Tstrata_types_Json>>;
let mut t_26: Tstrata_types_Json;
let mut t_27: Arc<Vec<Tstrata_types_Json>>;
let mut t_28: Tstrata_types_Json;
let mut t_29: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_20 = k_std_map_empty_0cbb3f3c();
t_21 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_22 = k_strata_kernel_json_types_Scope_465ae664(v_16);
t_23 = { let mut __t = t_21; let __v = t_22; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_24 = k_strata_kernel_json_str_a5e0b490(v_17);
t_25 = { let mut __t = t_23; let __v = t_24; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_26 = k_strata_kernel_json_str_a5e0b490(v_18);
t_27 = { let mut __t = t_25; let __v = t_26; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_28 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_27)) };
t_29 = k_std_map_insert_a965dc39_u(t_19, t_20, __nm_t33432f7d5c94950b(), t_28);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_29)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o1(mut v_57: Tstrata_types_CmpOp, mut v_58: Tstrata_types_Expr, mut v_59: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_60: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_61: Tstd_Map_3e2222ea;
let mut t_62: Arc<Vec<Tstrata_types_Json>>;
let mut t_63: Tstrata_types_Json;
let mut t_64: Arc<Vec<Tstrata_types_Json>>;
let mut t_65: Tstrata_types_Json;
let mut t_66: Arc<Vec<Tstrata_types_Json>>;
let mut t_67: Tstrata_types_Json;
let mut t_68: Arc<Vec<Tstrata_types_Json>>;
let mut t_69: Tstrata_types_Json;
let mut t_70: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_60 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_61 = k_std_map_empty_0cbb3f3c();
t_62 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_63 = k_strata_kernel_json_types_CmpOp_88f73682(v_57);
t_64 = { let mut __t = t_62; let __v = t_63; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_65 = k_strata_kernel_json_types_Expr_91450e05(v_58);
t_66 = { let mut __t = t_64; let __v = t_65; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_67 = k_strata_kernel_json_types_Expr_91450e05(v_59);
t_68 = { let mut __t = t_66; let __v = t_67; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_69 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_68)) };
t_70 = k_std_map_insert_a965dc39_u(t_60, t_61, __nm_tecda261f78361243(), t_69);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_70)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o10(mut v_45: Arc<Vec<Tstrata_types_Expr>>) -> Tstrata_types_Json {
let mut t_46: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_47: Tstd_Map_3e2222ea;
let mut t_48: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>;
let mut t_49: Tstrata_types_Json;
let mut t_50: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_46 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_47 = k_std_map_empty_0cbb3f3c();
t_48 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_49 = k_strata_kernel_json_array_98bedeb1_u(t_48, v_45);
t_50 = k_std_map_insert_a965dc39_u(t_46, t_47, __nm_t87d2bab0dfc35767(), t_49);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_50)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o11(mut v_51: Arc<Vec<Tstrata_types_Expr>>) -> Tstrata_types_Json {
let mut t_52: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_53: Tstd_Map_3e2222ea;
let mut t_54: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>;
let mut t_55: Tstrata_types_Json;
let mut t_56: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_52 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_53 = k_std_map_empty_0cbb3f3c();
t_54 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_55 = k_strata_kernel_json_array_98bedeb1_u(t_54, v_51);
t_56 = k_std_map_insert_a965dc39_u(t_52, t_53, __nm_te56c5b30f3a368c2(), t_55);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_56)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o12(mut v_71: Tstrata_types_Expr, mut v_72: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_73: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_74: Tstd_Map_3e2222ea;
let mut t_75: Arc<Vec<Tstrata_types_Json>>;
let mut t_76: Tstrata_types_Json;
let mut t_77: Arc<Vec<Tstrata_types_Json>>;
let mut t_78: Tstrata_types_Json;
let mut t_79: Arc<Vec<Tstrata_types_Json>>;
let mut t_80: Tstrata_types_Json;
let mut t_81: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_73 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_74 = k_std_map_empty_0cbb3f3c();
t_75 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_76 = k_strata_kernel_json_types_Expr_91450e05(v_71);
t_77 = { let mut __t = t_75; let __v = t_76; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_78 = k_strata_kernel_json_types_Expr_91450e05(v_72);
t_79 = { let mut __t = t_77; let __v = t_78; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_80 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_79)) };
t_81 = k_std_map_insert_a965dc39_u(t_73, t_74, __nm_t6c91b188a44cb443(), t_80);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_81)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o13(mut v_82: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_83: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_84: Tstd_Map_3e2222ea;
let mut t_85: Tstrata_types_Json;
let mut t_86: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_83 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_84 = k_std_map_empty_0cbb3f3c();
t_85 = k_strata_kernel_json_types_Expr_91450e05(v_82);
t_86 = k_std_map_insert_a965dc39_u(t_83, t_84, __nm_t2b35ccd7d3c3344e(), t_85);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_86)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o14(mut v_87: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_88: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_89: Tstd_Map_3e2222ea;
let mut t_90: Tstrata_types_Json;
let mut t_91: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_88 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_89 = k_std_map_empty_0cbb3f3c();
t_90 = k_strata_kernel_json_types_Expr_91450e05(v_87);
t_91 = k_std_map_insert_a965dc39_u(t_88, t_89, __nm_t9db92e3c9dbd3abf(), t_90);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_91)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o15(mut v_92: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_93: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_94: Tstd_Map_3e2222ea;
let mut t_95: Tstrata_types_Json;
let mut t_96: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_93 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_94 = k_std_map_empty_0cbb3f3c();
t_95 = k_strata_kernel_json_types_Expr_91450e05(v_92);
t_96 = k_std_map_insert_a965dc39_u(t_93, t_94, __nm_teed86dd4b021a821(), t_95);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_96)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o16(mut v_97: Tstrata_types_Expr, mut v_98: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_99: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_100: Tstd_Map_3e2222ea;
let mut t_101: Arc<Vec<Tstrata_types_Json>>;
let mut t_102: Tstrata_types_Json;
let mut t_103: Arc<Vec<Tstrata_types_Json>>;
let mut t_104: Tstrata_types_Json;
let mut t_105: Arc<Vec<Tstrata_types_Json>>;
let mut t_106: Tstrata_types_Json;
let mut t_107: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_99 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_100 = k_std_map_empty_0cbb3f3c();
t_101 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_102 = k_strata_kernel_json_types_Expr_91450e05(v_97);
t_103 = { let mut __t = t_101; let __v = t_102; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_104 = k_strata_kernel_json_types_Expr_91450e05(v_98);
t_105 = { let mut __t = t_103; let __v = t_104; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_106 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_105)) };
t_107 = k_std_map_insert_a965dc39_u(t_99, t_100, __nm_t7256a324819e89af(), t_106);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_107)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o17(mut v_108: Tstrata_types_Expr, mut v_109: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_110: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_111: Tstd_Map_3e2222ea;
let mut t_112: Arc<Vec<Tstrata_types_Json>>;
let mut t_113: Tstrata_types_Json;
let mut t_114: Arc<Vec<Tstrata_types_Json>>;
let mut t_115: Tstrata_types_Json;
let mut t_116: Arc<Vec<Tstrata_types_Json>>;
let mut t_117: Tstrata_types_Json;
let mut t_118: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_110 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_111 = k_std_map_empty_0cbb3f3c();
t_112 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_113 = k_strata_kernel_json_types_Expr_91450e05(v_108);
t_114 = { let mut __t = t_112; let __v = t_113; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_115 = k_strata_kernel_json_types_Expr_91450e05(v_109);
t_116 = { let mut __t = t_114; let __v = t_115; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_117 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_116)) };
t_118 = k_std_map_insert_a965dc39_u(t_110, t_111, __nm_tdf4e4de7584d0957(), t_117);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_118)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o18(mut v_119: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_120: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_121: Tstd_Map_3e2222ea;
let mut t_122: Tstrata_types_Json;
let mut t_123: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_120 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_121 = k_std_map_empty_0cbb3f3c();
t_122 = k_strata_kernel_json_types_Expr_91450e05(v_119);
t_123 = k_std_map_insert_a965dc39_u(t_120, t_121, __nm_tc8fd77ff6ea2d5c9(), t_122);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_123)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o19(mut v_124: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_125: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_126: Tstd_Map_3e2222ea;
let mut t_127: Tstrata_types_Json;
let mut t_128: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_125 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_126 = k_std_map_empty_0cbb3f3c();
t_127 = k_strata_kernel_json_types_Expr_91450e05(v_124);
t_128 = k_std_map_insert_a965dc39_u(t_125, t_126, __nm_t9b6ac04f29023247(), t_127);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_128)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o2(mut v_134: Tstrata_types_Expr, mut v_135: Tstrata_types_Expr, mut v_136: Tstrata_types_Expr, mut v_137: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_138: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_139: Tstd_Map_3e2222ea;
let mut t_140: Arc<Vec<Tstrata_types_Json>>;
let mut t_141: Tstrata_types_Json;
let mut t_142: Arc<Vec<Tstrata_types_Json>>;
let mut t_143: Tstrata_types_Json;
let mut t_144: Arc<Vec<Tstrata_types_Json>>;
let mut t_145: Tstrata_types_Json;
let mut t_146: Arc<Vec<Tstrata_types_Json>>;
let mut t_147: Tstrata_types_Json;
let mut t_148: Arc<Vec<Tstrata_types_Json>>;
let mut t_149: Tstrata_types_Json;
let mut t_150: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_138 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_139 = k_std_map_empty_0cbb3f3c();
t_140 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_141 = k_strata_kernel_json_types_Expr_91450e05(v_134);
t_142 = { let mut __t = t_140; let __v = t_141; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_143 = k_strata_kernel_json_types_Expr_91450e05(v_135);
t_144 = { let mut __t = t_142; let __v = t_143; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_145 = k_strata_kernel_json_types_Expr_91450e05(v_136);
t_146 = { let mut __t = t_144; let __v = t_145; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_147 = k_strata_kernel_json_types_Expr_91450e05(v_137);
t_148 = { let mut __t = t_146; let __v = t_147; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_149 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_148)) };
t_150 = k_std_map_insert_a965dc39_u(t_138, t_139, __nm_t643766b5ba88e84a(), t_149);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_150)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o20(mut v_129: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_130: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_131: Tstd_Map_3e2222ea;
let mut t_132: Tstrata_types_Json;
let mut t_133: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_130 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_131 = k_std_map_empty_0cbb3f3c();
t_132 = k_strata_kernel_json_types_Expr_91450e05(v_129);
t_133 = k_std_map_insert_a965dc39_u(t_130, t_131, __nm_t1549c834499d70a6(), t_132);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_133)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o21(mut v_179: Tstrata_types_Expr, mut v_180: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_181: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_182: Tstd_Map_3e2222ea;
let mut t_183: Arc<Vec<Tstrata_types_Json>>;
let mut t_184: Tstrata_types_Json;
let mut t_185: Arc<Vec<Tstrata_types_Json>>;
let mut t_186: Tstrata_types_Json;
let mut t_187: Arc<Vec<Tstrata_types_Json>>;
let mut t_188: Tstrata_types_Json;
let mut t_189: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_181 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_182 = k_std_map_empty_0cbb3f3c();
t_183 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_184 = k_strata_kernel_json_types_Expr_91450e05(v_179);
t_185 = { let mut __t = t_183; let __v = t_184; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_186 = k_strata_kernel_json_types_Expr_91450e05(v_180);
t_187 = { let mut __t = t_185; let __v = t_186; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_188 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_187)) };
t_189 = k_std_map_insert_a965dc39_u(t_181, t_182, __nm_t8c850ca287b1e8aa(), t_188);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_189)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o22(mut v_190: Tstrata_types_DurationUnit, mut v_191: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_192: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_193: Tstd_Map_3e2222ea;
let mut t_194: Arc<Vec<Tstrata_types_Json>>;
let mut t_195: Tstrata_types_Json;
let mut t_196: Arc<Vec<Tstrata_types_Json>>;
let mut t_197: Tstrata_types_Json;
let mut t_198: Arc<Vec<Tstrata_types_Json>>;
let mut t_199: Tstrata_types_Json;
let mut t_200: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_192 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_193 = k_std_map_empty_0cbb3f3c();
t_194 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_195 = k_strata_kernel_json_types_DurationUnit_59f13873(v_190);
t_196 = { let mut __t = t_194; let __v = t_195; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_197 = k_strata_kernel_json_types_Expr_91450e05(v_191);
t_198 = { let mut __t = t_196; let __v = t_197; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_199 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_198)) };
t_200 = k_std_map_insert_a965dc39_u(t_192, t_193, __nm_t0526086e42d4201d(), t_199);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_200)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o23(mut v_201: Tstrata_types_Expr, mut v_202: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_203: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_204: Tstd_Map_3e2222ea;
let mut t_205: Arc<Vec<Tstrata_types_Json>>;
let mut t_206: Tstrata_types_Json;
let mut t_207: Arc<Vec<Tstrata_types_Json>>;
let mut t_208: Tstrata_types_Json;
let mut t_209: Arc<Vec<Tstrata_types_Json>>;
let mut t_210: Tstrata_types_Json;
let mut t_211: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_203 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_204 = k_std_map_empty_0cbb3f3c();
t_205 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_206 = k_strata_kernel_json_types_Expr_91450e05(v_201);
t_207 = { let mut __t = t_205; let __v = t_206; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_208 = k_strata_kernel_json_types_Expr_91450e05(v_202);
t_209 = { let mut __t = t_207; let __v = t_208; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_210 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_209)) };
t_211 = k_std_map_insert_a965dc39_u(t_203, t_204, __nm_tfbca3e60162ff2b4(), t_210);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_211)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o24(mut v_212: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_213: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_214: Tstd_Map_3e2222ea;
let mut t_215: Tstrata_types_Json;
let mut t_216: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_213 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_214 = k_std_map_empty_0cbb3f3c();
t_215 = k_strata_kernel_json_types_Expr_91450e05(v_212);
t_216 = k_std_map_insert_a965dc39_u(t_213, t_214, __nm_tdd789fa5851d07e1(), t_215);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_216)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o3(mut v_151: Tstrata_types_Expr, mut v_152: Tstrata_types_Expr, mut v_153: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_154: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_155: Tstd_Map_3e2222ea;
let mut t_156: Arc<Vec<Tstrata_types_Json>>;
let mut t_157: Tstrata_types_Json;
let mut t_158: Arc<Vec<Tstrata_types_Json>>;
let mut t_159: Tstrata_types_Json;
let mut t_160: Arc<Vec<Tstrata_types_Json>>;
let mut t_161: Tstrata_types_Json;
let mut t_162: Arc<Vec<Tstrata_types_Json>>;
let mut t_163: Tstrata_types_Json;
let mut t_164: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_154 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_155 = k_std_map_empty_0cbb3f3c();
t_156 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_157 = k_strata_kernel_json_types_Expr_91450e05(v_151);
t_158 = { let mut __t = t_156; let __v = t_157; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_159 = k_strata_kernel_json_types_Expr_91450e05(v_152);
t_160 = { let mut __t = t_158; let __v = t_159; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_161 = k_strata_kernel_json_types_Expr_91450e05(v_153);
t_162 = { let mut __t = t_160; let __v = t_161; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_163 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_162)) };
t_164 = k_std_map_insert_a965dc39_u(t_154, t_155, __nm_tfe33efb0ed6c85f4(), t_163);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_164)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o4(mut v_165: Tstrata_types_ArithOp, mut v_166: Tstrata_types_Expr, mut v_167: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_168: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_169: Tstd_Map_3e2222ea;
let mut t_170: Arc<Vec<Tstrata_types_Json>>;
let mut t_171: Tstrata_types_Json;
let mut t_172: Arc<Vec<Tstrata_types_Json>>;
let mut t_173: Tstrata_types_Json;
let mut t_174: Arc<Vec<Tstrata_types_Json>>;
let mut t_175: Tstrata_types_Json;
let mut t_176: Arc<Vec<Tstrata_types_Json>>;
let mut t_177: Tstrata_types_Json;
let mut t_178: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_168 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_169 = k_std_map_empty_0cbb3f3c();
t_170 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_171 = k_strata_kernel_json_types_ArithOp_14a2a37e(v_165);
t_172 = { let mut __t = t_170; let __v = t_171; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_173 = k_strata_kernel_json_types_Expr_91450e05(v_166);
t_174 = { let mut __t = t_172; let __v = t_173; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_175 = k_strata_kernel_json_types_Expr_91450e05(v_167);
t_176 = { let mut __t = t_174; let __v = t_175; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_177 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_176)) };
t_178 = k_std_map_insert_a965dc39_u(t_168, t_169, __nm_t0338ccf2edd70de9(), t_177);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_178)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o5(mut v_0: Tstrata_types_Value) -> Tstrata_types_Json {
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstd_Map_3e2222ea;
let mut t_3: Tstrata_types_Json;
let mut t_4: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
t_3 = k_strata_kernel_json_types_Value_9f8198f0(v_0);
t_4 = k_std_map_insert_a965dc39_u(t_1, t_2, __nm_td57b2de3d6f6f72f(), t_3);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_4)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o6(mut v_5: Tstrata_types_Scope, mut v_6: Arc<String>) -> Tstrata_types_Json {
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Tstd_Map_3e2222ea;
let mut t_9: Arc<Vec<Tstrata_types_Json>>;
let mut t_10: Tstrata_types_Json;
let mut t_11: Arc<Vec<Tstrata_types_Json>>;
let mut t_12: Tstrata_types_Json;
let mut t_13: Arc<Vec<Tstrata_types_Json>>;
let mut t_14: Tstrata_types_Json;
let mut t_15: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_std_map_empty_0cbb3f3c();
t_9 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_10 = k_strata_kernel_json_types_Scope_465ae664(v_5);
t_11 = { let mut __t = t_9; let __v = t_10; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_12 = k_strata_kernel_json_str_a5e0b490(v_6);
t_13 = { let mut __t = t_11; let __v = t_12; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_14 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_13)) };
t_15 = k_std_map_insert_a965dc39_u(t_7, t_8, __nm_t0340a08852340541(), t_14);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_15)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o7(mut v_30: Arc<String>) -> Tstrata_types_Json {
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_32: Tstd_Map_3e2222ea;
let mut t_33: Tstrata_types_Json;
let mut t_34: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = k_std_map_empty_0cbb3f3c();
t_33 = k_strata_kernel_json_str_a5e0b490(v_30);
t_34 = k_std_map_insert_a965dc39_u(t_31, t_32, __nm_t03b80503b1c4afd5(), t_33);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_34)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o8(mut v_35: Tstrata_types_RoleId) -> Tstrata_types_Json {
let mut t_36: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_37: Tstd_Map_3e2222ea;
let mut t_38: Tstrata_types_Json;
let mut t_39: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_36 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_37 = k_std_map_empty_0cbb3f3c();
t_38 = k_strata_kernel_json_types_RoleId_1a2b3752(v_35);
t_39 = k_std_map_insert_a965dc39_u(t_36, t_37, __nm_t38241d00840bffb6(), t_38);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_39)) };
return r_217;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o9(mut v_40: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_41: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_42: Tstd_Map_3e2222ea;
let mut t_43: Tstrata_types_Json;
let mut t_44: Tstd_Map_3e2222ea;
let mut r_217: Tstrata_types_Json;
t_41 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_42 = k_std_map_empty_0cbb3f3c();
t_43 = k_strata_kernel_json_types_Expr_91450e05(v_40);
t_44 = k_std_map_insert_a965dc39_u(t_41, t_42, __nm_t420657732f745dff(), t_43);
r_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_44)) };
return r_217;
}

pub fn k_strata_kernel_json_types_FieldId_83f6a6f5(mut a0: Tstrata_types_FieldId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6(mut a0: Tstrata_types_FieldType) -> Tstrata_types_Json {
let mut r_37: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_37 = k_strata_kernel_json_types_FieldType_82f7fbc6_kd093d7bc();
}
__nm_Tstrata_types_FieldType::C1 => {
r_37 = k_strata_kernel_json_types_FieldType_82f7fbc6_k19a89af5();
}
__nm_Tstrata_types_FieldType::C2 => {
r_37 = k_strata_kernel_json_types_FieldType_82f7fbc6_k354e75d8();
}
__nm_Tstrata_types_FieldType::C3 => {
r_37 = k_strata_kernel_json_types_FieldType_82f7fbc6_kea87e3b9();
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
let mut v_0: Tstrata_types_ObjectTypeId;
let mut v_1: Tstrata_types_OnDelete;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_3: Tstd_Map_3e2222ea;
let mut x_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Tstrata_types_Json;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstrata_types_Json;
let mut x_10: Tstd_Map_3e2222ea;
let mut t_11: Tstrata_types_Json;
let mut t_12: Tstd_Map_3e2222ea;
v_0 = __f0;
v_1 = __f1;
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_3 = k_std_map_empty_0cbb3f3c();
x_4 = k_std_map_empty_0cbb3f3c();
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_0);
x_7 = k_std_map_insert_a965dc39_u(t_5, x_4, __nm_tefcb35c41ed01ea7(), t_6);
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_strata_kernel_json_types_OnDelete_bfabd859(v_1);
x_10 = k_std_map_insert_a965dc39_u(t_8, x_7, __nm_t7225f16dee8761bd(), t_9);
t_11 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_10)) };
t_12 = k_std_map_insert_a965dc39_u(t_2, t_3, __nm_t9fa1d5441754496e(), t_11);
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_12)) };
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_13: Tstrata_types_FieldType;
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_15: Tstd_Map_3e2222ea;
let mut t_16: Tstrata_types_Json;
let mut t_17: Tstd_Map_3e2222ea;
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_std_map_empty_0cbb3f3c();
t_16 = k_strata_kernel_json_types_FieldType_82f7fbc6(v_13);
t_17 = k_std_map_insert_a965dc39_u(t_14, t_15, __nm_t446930593e60b237(), t_16);
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_17)) };
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
let mut v_18: Arc<Vec<Arc<String>>>;
let mut v_19: u64;
let mut v_20: Arc<Vec<Tstrata_types_RenditionDef>>;
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_22: Tstd_Map_3e2222ea;
let mut x_23: Tstd_Map_3e2222ea;
let mut t_24: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_25: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_26: Tstrata_types_Json;
let mut x_27: Tstd_Map_3e2222ea;
let mut t_28: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_29: Tstrata_types_Json;
let mut x_30: Tstd_Map_3e2222ea;
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_32: Arc<dyn Fn(Tstrata_types_RenditionDef) -> Tstrata_types_Json>;
let mut t_33: Tstrata_types_Json;
let mut x_34: Tstd_Map_3e2222ea;
let mut t_35: Tstrata_types_Json;
let mut t_36: Tstd_Map_3e2222ea;
v_18 = __f0;
v_19 = __f1;
v_20 = __f2;
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_22 = k_std_map_empty_0cbb3f3c();
x_23 = k_std_map_empty_0cbb3f3c();
t_24 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_26 = k_strata_kernel_json_array_fdd6fec1_u(t_25, v_18);
x_27 = k_std_map_insert_a965dc39_u(t_24, x_23, __nm_t156360b03a87c988(), t_26);
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_29 = k_strata_kernel_json_u64_08c95e84(v_19);
x_30 = k_std_map_insert_a965dc39_u(t_28, x_27, __nm_tbb62958956466a33(), t_29);
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = { (Arc::new(move |_a0: Tstrata_types_RenditionDef| -> Tstrata_types_Json { k_strata_kernel_json_types_RenditionDef_f7f4a015(_a0) }) as Arc<dyn Fn(Tstrata_types_RenditionDef) -> Tstrata_types_Json>) };
t_33 = k_strata_kernel_json_array_5146b9ca_u(t_32, v_20);
x_34 = k_std_map_insert_a965dc39_u(t_31, x_30, __nm_t503faa506be0681e(), t_33);
t_35 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_34)) };
t_36 = k_std_map_insert_a965dc39_u(t_21, t_22, __nm_tb53111bab9468bfa(), t_35);
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_36)) };
}
__nm_Tstrata_types_FieldType::C7 => {
r_37 = k_strata_kernel_json_types_FieldType_82f7fbc6_kcb056b11();
}
_ => {
__nm_trap();
}
}
}
return r_37;
}

fn k_strata_kernel_json_types_FieldType_82f7fbc6_k19a89af5__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_tb74ae04d17863114())) };
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6_k19a89af5() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_FieldType_82f7fbc6_k19a89af5, k_strata_kernel_json_types_FieldType_82f7fbc6_k19a89af5__nm_init)) }

fn k_strata_kernel_json_types_FieldType_82f7fbc6_k354e75d8__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_tec3df30ee95e84a0())) };
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6_k354e75d8() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_FieldType_82f7fbc6_k354e75d8, k_strata_kernel_json_types_FieldType_82f7fbc6_k354e75d8__nm_init)) }

fn k_strata_kernel_json_types_FieldType_82f7fbc6_kcb056b11__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_te7194410a1a1751e())) };
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6_kcb056b11() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_FieldType_82f7fbc6_kcb056b11, k_strata_kernel_json_types_FieldType_82f7fbc6_kcb056b11__nm_init)) }

fn k_strata_kernel_json_types_FieldType_82f7fbc6_kd093d7bc__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_tee8acb5c673f209e())) };
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6_kd093d7bc() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_FieldType_82f7fbc6_kd093d7bc, k_strata_kernel_json_types_FieldType_82f7fbc6_kd093d7bc__nm_init)) }

fn k_strata_kernel_json_types_FieldType_82f7fbc6_kea87e3b9__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t57595963b7e36b7f())) };
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6_kea87e3b9() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_FieldType_82f7fbc6_kea87e3b9, k_strata_kernel_json_types_FieldType_82f7fbc6_kea87e3b9__nm_init)) }

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7(mut a0: Tstrata_types_HeldChange) -> Tstrata_types_Json {
let mut r_142: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
let mut v_0: Tstrata_types_TenantOperationId;
let mut v_1: Tstd_Map_7ba94ddd;
let mut v_2: Arc<String>;
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
r_142 = k_strata_kernel_json_types_HeldChange_dcea72e7_o0(v_0, v_1, v_2);
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
let mut v_19: Tstrata_types_PrincipalId;
let mut v_20: Tstrata_types_RoleId;
v_19 = __f0;
v_20 = __f1;
r_142 = k_strata_kernel_json_types_HeldChange_dcea72e7_o1(v_19, v_20);
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
let mut v_32: Tstrata_types_PrincipalId;
let mut v_33: Tstrata_types_RoleId;
v_32 = __f0;
v_33 = __f1;
r_142 = k_strata_kernel_json_types_HeldChange_dcea72e7_o2(v_32, v_33);
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
let mut v_45: Tstrata_types_TeamId;
let mut v_46: Tstrata_types_RoleId;
v_45 = __f0;
v_46 = __f1;
r_142 = k_strata_kernel_json_types_HeldChange_dcea72e7_o3(v_45, v_46);
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
let mut v_58: Tstrata_types_TeamId;
let mut v_59: Tstrata_types_RoleId;
v_58 = __f0;
v_59 = __f1;
r_142 = k_strata_kernel_json_types_HeldChange_dcea72e7_o4(v_58, v_59);
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
let mut v_71: Tstrata_types_TeamId;
let mut v_72: Tstrata_types_PrincipalId;
v_71 = __f0;
v_72 = __f1;
r_142 = k_strata_kernel_json_types_HeldChange_dcea72e7_o5(v_71, v_72);
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
let mut v_84: Tstrata_types_TeamId;
let mut v_85: Tstrata_types_PrincipalId;
v_84 = __f0;
v_85 = __f1;
r_142 = k_strata_kernel_json_types_HeldChange_dcea72e7_o6(v_84, v_85);
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
let mut v_97: Tstrata_types_InvitationId;
let mut v_98: Arc<String>;
let mut v_99: Tstd_Set_a4e5261e;
v_97 = __f0;
v_98 = __f1;
v_99 = __f2;
r_142 = k_strata_kernel_json_types_HeldChange_dcea72e7_o7(v_97, v_98, v_99);
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
let mut v_115: Tstrata_types_SettingId;
let mut v_116: Tstrata_types_SettingLevel;
let mut v_117: Tstd_Option_55a4d743;
let mut v_118: Tstd_Option_c822ccc5;
let mut v_119: u64;
v_115 = __f0;
v_116 = __f1;
v_117 = __f2;
v_118 = __f3;
v_119 = __f4;
r_142 = k_strata_kernel_json_types_HeldChange_dcea72e7_o8(v_115, v_116, v_117, v_118, v_119);
}
_ => {
__nm_trap();
}
}
}
return r_142;
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_o0(mut v_0: Tstrata_types_TenantOperationId, mut v_1: Tstd_Map_7ba94ddd, mut v_2: Arc<String>) -> Tstrata_types_Json {
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_4: Tstd_Map_3e2222ea;
let mut x_5: Tstd_Map_3e2222ea;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_7: Tstrata_types_Json;
let mut x_8: Tstd_Map_3e2222ea;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_11: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>;
let mut t_12: Tstrata_types_Json;
let mut x_13: Tstd_Map_3e2222ea;
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_15: Tstrata_types_Json;
let mut x_16: Tstd_Map_3e2222ea;
let mut t_17: Tstrata_types_Json;
let mut t_18: Tstd_Map_3e2222ea;
let mut r_142: Tstrata_types_Json;
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_std_map_empty_0cbb3f3c();
x_5 = k_std_map_empty_0cbb3f3c();
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(v_0);
x_8 = k_std_map_insert_a965dc39_u(t_6, x_5, __nm_t96f2c46d1f2c20ba(), t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_11 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_12 = k_strata_kernel_json_map_089c358e_u(t_10, t_11, v_1);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, __nm_t2b56ebfb59891868(), t_12);
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_str_a5e0b490(v_2);
x_16 = k_std_map_insert_a965dc39_u(t_14, x_13, __nm_td8b446177ef228c9(), t_15);
t_17 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
t_18 = k_std_map_insert_a965dc39_u(t_3, t_4, __nm_tb989f5560d5baffb(), t_17);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_18)) };
return r_142;
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_o1(mut v_19: Tstrata_types_PrincipalId, mut v_20: Tstrata_types_RoleId) -> Tstrata_types_Json {
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_22: Tstd_Map_3e2222ea;
let mut x_23: Tstd_Map_3e2222ea;
let mut t_24: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_25: Tstrata_types_Json;
let mut x_26: Tstd_Map_3e2222ea;
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_28: Tstrata_types_Json;
let mut x_29: Tstd_Map_3e2222ea;
let mut t_30: Tstrata_types_Json;
let mut t_31: Tstd_Map_3e2222ea;
let mut r_142: Tstrata_types_Json;
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_22 = k_std_map_empty_0cbb3f3c();
x_23 = k_std_map_empty_0cbb3f3c();
t_24 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_25 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_19);
x_26 = k_std_map_insert_a965dc39_u(t_24, x_23, __nm_tc53076276e0c0460(), t_25);
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_json_types_RoleId_1a2b3752(v_20);
x_29 = k_std_map_insert_a965dc39_u(t_27, x_26, __nm_t2553fbc59d76041a(), t_28);
t_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_29)) };
t_31 = k_std_map_insert_a965dc39_u(t_21, t_22, __nm_td5b8b13c8b986518(), t_30);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_31)) };
return r_142;
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_o2(mut v_32: Tstrata_types_PrincipalId, mut v_33: Tstrata_types_RoleId) -> Tstrata_types_Json {
let mut t_34: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_35: Tstd_Map_3e2222ea;
let mut x_36: Tstd_Map_3e2222ea;
let mut t_37: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_38: Tstrata_types_Json;
let mut x_39: Tstd_Map_3e2222ea;
let mut t_40: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_41: Tstrata_types_Json;
let mut x_42: Tstd_Map_3e2222ea;
let mut t_43: Tstrata_types_Json;
let mut t_44: Tstd_Map_3e2222ea;
let mut r_142: Tstrata_types_Json;
t_34 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_35 = k_std_map_empty_0cbb3f3c();
x_36 = k_std_map_empty_0cbb3f3c();
t_37 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_32);
x_39 = k_std_map_insert_a965dc39_u(t_37, x_36, __nm_tc53076276e0c0460(), t_38);
t_40 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_41 = k_strata_kernel_json_types_RoleId_1a2b3752(v_33);
x_42 = k_std_map_insert_a965dc39_u(t_40, x_39, __nm_t2553fbc59d76041a(), t_41);
t_43 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_42)) };
t_44 = k_std_map_insert_a965dc39_u(t_34, t_35, __nm_t487ebcd2262690c3(), t_43);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_44)) };
return r_142;
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_o3(mut v_45: Tstrata_types_TeamId, mut v_46: Tstrata_types_RoleId) -> Tstrata_types_Json {
let mut t_47: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_48: Tstd_Map_3e2222ea;
let mut x_49: Tstd_Map_3e2222ea;
let mut t_50: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_51: Tstrata_types_Json;
let mut x_52: Tstd_Map_3e2222ea;
let mut t_53: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_54: Tstrata_types_Json;
let mut x_55: Tstd_Map_3e2222ea;
let mut t_56: Tstrata_types_Json;
let mut t_57: Tstd_Map_3e2222ea;
let mut r_142: Tstrata_types_Json;
t_47 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_48 = k_std_map_empty_0cbb3f3c();
x_49 = k_std_map_empty_0cbb3f3c();
t_50 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_51 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_45);
x_52 = k_std_map_insert_a965dc39_u(t_50, x_49, __nm_t6430f730a91e5fe3(), t_51);
t_53 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_54 = k_strata_kernel_json_types_RoleId_1a2b3752(v_46);
x_55 = k_std_map_insert_a965dc39_u(t_53, x_52, __nm_t2553fbc59d76041a(), t_54);
t_56 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_55)) };
t_57 = k_std_map_insert_a965dc39_u(t_47, t_48, __nm_t0590ff7093d5b459(), t_56);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_57)) };
return r_142;
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_o4(mut v_58: Tstrata_types_TeamId, mut v_59: Tstrata_types_RoleId) -> Tstrata_types_Json {
let mut t_60: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_61: Tstd_Map_3e2222ea;
let mut x_62: Tstd_Map_3e2222ea;
let mut t_63: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_64: Tstrata_types_Json;
let mut x_65: Tstd_Map_3e2222ea;
let mut t_66: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_67: Tstrata_types_Json;
let mut x_68: Tstd_Map_3e2222ea;
let mut t_69: Tstrata_types_Json;
let mut t_70: Tstd_Map_3e2222ea;
let mut r_142: Tstrata_types_Json;
t_60 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_61 = k_std_map_empty_0cbb3f3c();
x_62 = k_std_map_empty_0cbb3f3c();
t_63 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_64 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_58);
x_65 = k_std_map_insert_a965dc39_u(t_63, x_62, __nm_t6430f730a91e5fe3(), t_64);
t_66 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_67 = k_strata_kernel_json_types_RoleId_1a2b3752(v_59);
x_68 = k_std_map_insert_a965dc39_u(t_66, x_65, __nm_t2553fbc59d76041a(), t_67);
t_69 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_68)) };
t_70 = k_std_map_insert_a965dc39_u(t_60, t_61, __nm_t4f10748be5a84850(), t_69);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_70)) };
return r_142;
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_o5(mut v_71: Tstrata_types_TeamId, mut v_72: Tstrata_types_PrincipalId) -> Tstrata_types_Json {
let mut t_73: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_74: Tstd_Map_3e2222ea;
let mut x_75: Tstd_Map_3e2222ea;
let mut t_76: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_77: Tstrata_types_Json;
let mut x_78: Tstd_Map_3e2222ea;
let mut t_79: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_80: Tstrata_types_Json;
let mut x_81: Tstd_Map_3e2222ea;
let mut t_82: Tstrata_types_Json;
let mut t_83: Tstd_Map_3e2222ea;
let mut r_142: Tstrata_types_Json;
t_73 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_74 = k_std_map_empty_0cbb3f3c();
x_75 = k_std_map_empty_0cbb3f3c();
t_76 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_77 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_71);
x_78 = k_std_map_insert_a965dc39_u(t_76, x_75, __nm_t6430f730a91e5fe3(), t_77);
t_79 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_80 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_72);
x_81 = k_std_map_insert_a965dc39_u(t_79, x_78, __nm_tc53076276e0c0460(), t_80);
t_82 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_81)) };
t_83 = k_std_map_insert_a965dc39_u(t_73, t_74, __nm_t080f9789a9034727(), t_82);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_83)) };
return r_142;
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_o6(mut v_84: Tstrata_types_TeamId, mut v_85: Tstrata_types_PrincipalId) -> Tstrata_types_Json {
let mut t_86: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_87: Tstd_Map_3e2222ea;
let mut x_88: Tstd_Map_3e2222ea;
let mut t_89: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_90: Tstrata_types_Json;
let mut x_91: Tstd_Map_3e2222ea;
let mut t_92: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_93: Tstrata_types_Json;
let mut x_94: Tstd_Map_3e2222ea;
let mut t_95: Tstrata_types_Json;
let mut t_96: Tstd_Map_3e2222ea;
let mut r_142: Tstrata_types_Json;
t_86 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_87 = k_std_map_empty_0cbb3f3c();
x_88 = k_std_map_empty_0cbb3f3c();
t_89 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_90 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_84);
x_91 = k_std_map_insert_a965dc39_u(t_89, x_88, __nm_t6430f730a91e5fe3(), t_90);
t_92 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_93 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_85);
x_94 = k_std_map_insert_a965dc39_u(t_92, x_91, __nm_tc53076276e0c0460(), t_93);
t_95 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_94)) };
t_96 = k_std_map_insert_a965dc39_u(t_86, t_87, __nm_t1a4952782e69c3dc(), t_95);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_96)) };
return r_142;
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_o7(mut v_97: Tstrata_types_InvitationId, mut v_98: Arc<String>, mut v_99: Tstd_Set_a4e5261e) -> Tstrata_types_Json {
let mut t_100: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_101: Tstd_Map_3e2222ea;
let mut x_102: Tstd_Map_3e2222ea;
let mut t_103: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_104: Tstrata_types_Json;
let mut x_105: Tstd_Map_3e2222ea;
let mut t_106: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_107: Tstrata_types_Json;
let mut x_108: Tstd_Map_3e2222ea;
let mut t_109: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_110: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>;
let mut t_111: Tstrata_types_Json;
let mut x_112: Tstd_Map_3e2222ea;
let mut t_113: Tstrata_types_Json;
let mut t_114: Tstd_Map_3e2222ea;
let mut r_142: Tstrata_types_Json;
t_100 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_101 = k_std_map_empty_0cbb3f3c();
x_102 = k_std_map_empty_0cbb3f3c();
t_103 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_104 = k_strata_kernel_json_types_InvitationId_50323595(v_97);
x_105 = k_std_map_insert_a965dc39_u(t_103, x_102, __nm_t8728765e0fc07613(), t_104);
t_106 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_107 = k_strata_kernel_json_str_a5e0b490(v_98);
x_108 = k_std_map_insert_a965dc39_u(t_106, x_105, __nm_t8dff35bfa74037b4(), t_107);
t_109 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_110 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_111 = k_strata_kernel_json_set_31bb4736_u(t_110, v_99);
x_112 = k_std_map_insert_a965dc39_u(t_109, x_108, __nm_tfa0d368552a7035f(), t_111);
t_113 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_112)) };
t_114 = k_std_map_insert_a965dc39_u(t_100, t_101, __nm_t88d25c60bb2e6d8a(), t_113);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_114)) };
return r_142;
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_o8(mut v_115: Tstrata_types_SettingId, mut v_116: Tstrata_types_SettingLevel, mut v_117: Tstd_Option_55a4d743, mut v_118: Tstd_Option_c822ccc5, mut v_119: u64) -> Tstrata_types_Json {
let mut t_120: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_121: Tstd_Map_3e2222ea;
let mut x_122: Tstd_Map_3e2222ea;
let mut t_123: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_124: Tstrata_types_Json;
let mut x_125: Tstd_Map_3e2222ea;
let mut t_126: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_127: Tstrata_types_Json;
let mut x_128: Tstd_Map_3e2222ea;
let mut t_129: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_130: Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json>;
let mut t_131: Tstrata_types_Json;
let mut x_132: Tstd_Map_3e2222ea;
let mut t_133: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_134: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>;
let mut t_135: Tstrata_types_Json;
let mut x_136: Tstd_Map_3e2222ea;
let mut t_137: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_138: Tstrata_types_Json;
let mut x_139: Tstd_Map_3e2222ea;
let mut t_140: Tstrata_types_Json;
let mut t_141: Tstd_Map_3e2222ea;
let mut r_142: Tstrata_types_Json;
t_120 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_121 = k_std_map_empty_0cbb3f3c();
x_122 = k_std_map_empty_0cbb3f3c();
t_123 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_124 = k_strata_kernel_json_types_SettingId_1233f38a(v_115);
x_125 = k_std_map_insert_a965dc39_u(t_123, x_122, __nm_td90bd83ef2471fff(), t_124);
t_126 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_127 = k_strata_kernel_json_types_SettingLevel_3fd15606(v_116);
x_128 = k_std_map_insert_a965dc39_u(t_126, x_125, __nm_t9c754a9078ba8bb2(), t_127);
t_129 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_130 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Tstrata_types_Json { k_strata_kernel_json_types_TeamId_a4d4d83e(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json>) };
t_131 = k_strata_kernel_json_option_1b2c3a45_u(t_130, v_117);
x_132 = k_std_map_insert_a965dc39_u(t_129, x_128, __nm_t6430f730a91e5fe3(), t_131);
t_133 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_134 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_135 = k_strata_kernel_json_option_8fb20fcc_u(t_134, v_118);
x_136 = k_std_map_insert_a965dc39_u(t_133, x_132, __nm_tb24a5876733d2e89(), t_135);
t_137 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_138 = k_strata_kernel_json_u64_08c95e84(v_119);
x_139 = k_std_map_insert_a965dc39_u(t_137, x_136, __nm_te46844dbc9d4001b(), t_138);
t_140 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_139)) };
t_141 = k_std_map_insert_a965dc39_u(t_120, t_121, __nm_ta05565158d094e21(), t_140);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_141)) };
return r_142;
}

pub fn k_strata_kernel_json_types_InvitationId_50323595(mut a0: Tstrata_types_InvitationId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_LedgerAccountId_d0f590bd(mut a0: Tstrata_types_LedgerAccountId) -> Tstrata_types_Json {
return k_strata_kernel_json_types_Uuid_5d938ad9(a0.f_0);
}

pub fn k_strata_kernel_json_types_LedgerAmount_1efd98bb(mut a0: Tstrata_types_LedgerAmount) -> Tstrata_types_Json {
return k_strata_kernel_json_i64_7274323c(a0.f_0);
}

pub fn k_strata_kernel_json_types_LedgerLeg_ef2c6e83(mut a0: Tstrata_types_LedgerLeg) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstrata_types_Json;
let mut x_3: Tstd_Map_3e2222ea;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Tstrata_types_Json;
let mut x_6: Tstd_Map_3e2222ea;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Tstrata_types_Json;
let mut x_9: Tstd_Map_3e2222ea;
let mut r_13: Tstd_Map_3e2222ea;
let mut x_14: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_LedgerOwner_9fcaea3f(a0.f_0);
x_3 = k_std_map_insert_a965dc39_u(t_1, x_0, __nm_t1040e350f8141b2e(), t_2);
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_types_LedgerUnit_249374ef(a0.f_1);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, __nm_tdf174922d38a9e92(), t_5);
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_types_LedgerAmount_1efd98bb(a0.f_2);
x_9 = k_std_map_insert_a965dc39_u(t_7, x_6, __nm_tbc88312ff8400cb2(), t_8);
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19a690c6::C0 => {
r_13 = x_9;
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
let mut v_10: Tstrata_types_LedgerScope;
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_12: Tstrata_types_Json;
v_10 = __f0;
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_types_LedgerScope_03c7b463(v_10);
r_13 = k_std_map_insert_a965dc39_u(t_11, x_9, __nm_t75419ae57e4af79c(), t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_14)) };
}

pub fn k_strata_kernel_json_types_LedgerOwner_9fcaea3f(mut a0: Tstrata_types_LedgerOwner) -> Tstrata_types_Json {
let mut r_18: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
let mut v_0: Tstrata_types_PrincipalId;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstd_Map_3e2222ea;
let mut x_3: Tstd_Map_3e2222ea;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Tstrata_types_Json;
let mut x_6: Tstd_Map_3e2222ea;
let mut t_7: Tstrata_types_Json;
let mut t_8: Tstd_Map_3e2222ea;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
x_3 = k_std_map_empty_0cbb3f3c();
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_0);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, __nm_tc53076276e0c0460(), t_5);
t_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_6)) };
t_8 = k_std_map_insert_a965dc39_u(t_1, t_2, __nm_tc53076276e0c0460(), t_7);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_8)) };
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
let mut v_9: Tstrata_types_LedgerPoolName;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Map_3e2222ea;
let mut x_12: Tstd_Map_3e2222ea;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_14: Tstrata_types_Json;
let mut x_15: Tstd_Map_3e2222ea;
let mut t_16: Tstrata_types_Json;
let mut t_17: Tstd_Map_3e2222ea;
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_empty_0cbb3f3c();
x_12 = k_std_map_empty_0cbb3f3c();
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_LedgerPoolName_3dad6675(v_9);
x_15 = k_std_map_insert_a965dc39_u(t_13, x_12, __nm_t214fb570cff5d0e6(), t_14);
t_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_15)) };
t_17 = k_std_map_insert_a965dc39_u(t_10, t_11, __nm_t214fb570cff5d0e6(), t_16);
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
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_LedgerScope_03c7b463(mut a0: Tstrata_types_LedgerScope) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_LedgerUnit_249374ef(mut a0: Tstrata_types_LedgerUnit) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(mut a0: Tstrata_types_ObjectTypeId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_OnDelete_bfabd859(mut a0: Tstrata_types_OnDelete) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_OnDelete::C0 => {
r_0 = k_strata_kernel_json_types_OnDelete_bfabd859_kedbf8dc4();
}
__nm_Tstrata_types_OnDelete::C1 => {
r_0 = k_strata_kernel_json_types_OnDelete_bfabd859_ka2af86b2();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_OnDelete_bfabd859_ka2af86b2__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t4e1222ce78131bd2())) };
}

pub fn k_strata_kernel_json_types_OnDelete_bfabd859_ka2af86b2() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_OnDelete_bfabd859_ka2af86b2, k_strata_kernel_json_types_OnDelete_bfabd859_ka2af86b2__nm_init)) }

fn k_strata_kernel_json_types_OnDelete_bfabd859_kedbf8dc4__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_tf2b2851f01e1568f())) };
}

pub fn k_strata_kernel_json_types_OnDelete_bfabd859_kedbf8dc4() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_OnDelete_bfabd859_kedbf8dc4, k_strata_kernel_json_types_OnDelete_bfabd859_kedbf8dc4__nm_init)) }

pub fn k_strata_kernel_json_types_OperationSettin_d76f5ae6(mut a0: Tstrata_types_OperationSettingLevel) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_OperationSettingLevel::C0 => {
r_0 = k_strata_kernel_json_types_OperationSettin_d76f5ae6_k92d0e3e5();
}
__nm_Tstrata_types_OperationSettingLevel::C1 => {
r_0 = k_strata_kernel_json_types_OperationSettin_d76f5ae6_k5075ca79();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_OperationSettin_d76f5ae6_k5075ca79__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_tbe051deeedb51398())) };
}

pub fn k_strata_kernel_json_types_OperationSettin_d76f5ae6_k5075ca79() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_OperationSettin_d76f5ae6_k5075ca79, k_strata_kernel_json_types_OperationSettin_d76f5ae6_k5075ca79__nm_init)) }

fn k_strata_kernel_json_types_OperationSettin_d76f5ae6_k92d0e3e5__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_tacf0b59b6e907f81())) };
}

pub fn k_strata_kernel_json_types_OperationSettin_d76f5ae6_k92d0e3e5() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_OperationSettin_d76f5ae6_k92d0e3e5, k_strata_kernel_json_types_OperationSettin_d76f5ae6_k92d0e3e5__nm_init)) }

pub fn k_strata_kernel_json_types_PrincipalId_5e3136ca(mut a0: Tstrata_types_PrincipalId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_RecordId_5bd2d2d8(mut a0: Tstrata_types_RecordId) -> Tstrata_types_Json {
return k_strata_kernel_json_u64_08c95e84(a0.f_0);
}

pub fn k_strata_kernel_json_types_RenditionDef_f7f4a015(mut a0: Tstrata_types_RenditionDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstrata_types_Json;
let mut x_3: Tstd_Map_3e2222ea;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Tstrata_types_Json;
let mut x_6: Tstd_Map_3e2222ea;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Tstrata_types_Json;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstrata_types_Json;
let mut x_12: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_3 = k_std_map_insert_a965dc39_u(t_1, x_0, __nm_tb3567205c278791d(), t_2);
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_u32_b573195b(a0.f_1);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, __nm_taf4a29d5d106353b(), t_5);
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_u32_b573195b(a0.f_2);
x_9 = k_std_map_insert_a965dc39_u(t_7, x_6, __nm_tf04320c83da6a41c(), t_8);
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_json_str_a5e0b490(a0.f_3);
x_12 = k_std_map_insert_a965dc39_u(t_10, x_9, __nm_t14c13dfbcbfa7adb(), t_11);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_RoleId_1a2b3752(mut a0: Tstrata_types_RoleId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_Scope_465ae664(mut a0: Tstrata_types_Scope) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_0 = k_strata_kernel_json_types_Scope_465ae664_k6f8dbd9a();
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = k_strata_kernel_json_types_Scope_465ae664_k27df194d();
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = k_strata_kernel_json_types_Scope_465ae664_k3464b5fe();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_Scope_465ae664_k27df194d__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_td2461949191865b0())) };
}

pub fn k_strata_kernel_json_types_Scope_465ae664_k27df194d() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_Scope_465ae664_k27df194d, k_strata_kernel_json_types_Scope_465ae664_k27df194d__nm_init)) }

fn k_strata_kernel_json_types_Scope_465ae664_k3464b5fe__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t135da9184abdfef6())) };
}

pub fn k_strata_kernel_json_types_Scope_465ae664_k3464b5fe() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_Scope_465ae664_k3464b5fe, k_strata_kernel_json_types_Scope_465ae664_k3464b5fe__nm_init)) }

fn k_strata_kernel_json_types_Scope_465ae664_k6f8dbd9a__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t2200ad70f62629a5())) };
}

pub fn k_strata_kernel_json_types_Scope_465ae664_k6f8dbd9a() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_Scope_465ae664_k6f8dbd9a, k_strata_kernel_json_types_Scope_465ae664_k6f8dbd9a__nm_init)) }

pub fn k_strata_kernel_json_types_SettingId_1233f38a(mut a0: Tstrata_types_SettingId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_SettingLevel_3fd15606(mut a0: Tstrata_types_SettingLevel) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_0 = k_strata_kernel_json_types_SettingLevel_3fd15606_k204736d4();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_0 = k_strata_kernel_json_types_SettingLevel_3fd15606_k45650b75();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_0 = k_strata_kernel_json_types_SettingLevel_3fd15606_k99ea920b();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_0 = k_strata_kernel_json_types_SettingLevel_3fd15606_k44c661c4();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_SettingLevel_3fd15606_k204736d4__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t34cf85d360ae5d95())) };
}

pub fn k_strata_kernel_json_types_SettingLevel_3fd15606_k204736d4() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_SettingLevel_3fd15606_k204736d4, k_strata_kernel_json_types_SettingLevel_3fd15606_k204736d4__nm_init)) }

fn k_strata_kernel_json_types_SettingLevel_3fd15606_k44c661c4__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_tacf0b59b6e907f81())) };
}

pub fn k_strata_kernel_json_types_SettingLevel_3fd15606_k44c661c4() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_SettingLevel_3fd15606_k44c661c4, k_strata_kernel_json_types_SettingLevel_3fd15606_k44c661c4__nm_init)) }

fn k_strata_kernel_json_types_SettingLevel_3fd15606_k45650b75__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_tbe051deeedb51398())) };
}

pub fn k_strata_kernel_json_types_SettingLevel_3fd15606_k45650b75() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_SettingLevel_3fd15606_k45650b75, k_strata_kernel_json_types_SettingLevel_3fd15606_k45650b75__nm_init)) }

fn k_strata_kernel_json_types_SettingLevel_3fd15606_k99ea920b__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t6430f730a91e5fe3())) };
}

pub fn k_strata_kernel_json_types_SettingLevel_3fd15606_k99ea920b() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_SettingLevel_3fd15606_k99ea920b, k_strata_kernel_json_types_SettingLevel_3fd15606_k99ea920b__nm_init)) }

pub fn k_strata_kernel_json_types_SummaryDecl_98a3dcd7(mut a0: Tstrata_types_SummaryDecl) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>;
let mut t_3: Tstrata_types_Json;
let mut x_4: Tstd_Map_3e2222ea;
let mut r_8: Tstd_Map_3e2222ea;
let mut x_9: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_3 = k_strata_kernel_json_set_31bb4736_u(t_2, a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, __nm_t8ad371f774f48754(), t_3);
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_8 = x_4;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_5: u32;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_7: Tstrata_types_Json;
v_5 = __f0;
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = k_strata_kernel_json_u32_b573195b(v_5);
r_8 = k_std_map_insert_a965dc39_u(t_6, x_4, __nm_t58ee0049eca94dd0(), t_7);
}
_ => {
__nm_trap();
}
}
}
x_9 = r_8;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_9)) };
}

pub fn k_strata_kernel_json_types_TeamDef_841579b8(mut a0: Tstrata_types_TeamDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstrata_types_Json;
let mut x_3: Tstd_Map_3e2222ea;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Tstrata_types_Json;
let mut x_6: Tstd_Map_3e2222ea;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>;
let mut t_9: Tstrata_types_Json;
let mut x_10: Tstd_Map_3e2222ea;
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_12: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>;
let mut t_13: Tstrata_types_Json;
let mut x_14: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TeamId_a4d4d83e(a0.f_0);
x_3 = k_std_map_insert_a965dc39_u(t_1, x_0, __nm_tfde4253a55b7c4de(), t_2);
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, __nm_t3f7e4ecaad55dada(), t_5);
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstrata_types_Json { k_strata_kernel_json_types_PrincipalId_5e3136ca(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>) };
t_9 = k_strata_kernel_json_set_ee4419bf_u(t_8, a0.f_2);
x_10 = k_std_map_insert_a965dc39_u(t_7, x_6, __nm_t8d671446ca39de9a(), t_9);
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_13 = k_strata_kernel_json_set_31bb4736_u(t_12, a0.f_3);
x_14 = k_std_map_insert_a965dc39_u(t_11, x_10, __nm_tfa0d368552a7035f(), t_13);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_14)) };
}

pub fn k_strata_kernel_json_types_TeamId_a4d4d83e(mut a0: Tstrata_types_TeamId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_TenantId_1c4d85bb(mut a0: Tstrata_types_TenantId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_TenantOperation_200957cc(mut a0: Tstrata_types_TenantOperationInput) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstrata_types_Json;
let mut x_3: Tstd_Map_3e2222ea;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Tstrata_types_Json;
let mut x_6: Tstd_Map_3e2222ea;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Tstrata_types_Json;
let mut x_9: Tstd_Map_3e2222ea;
let mut r_13: Tstd_Map_3e2222ea;
let mut x_14: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_3 = k_std_map_insert_a965dc39_u(t_1, x_0, __nm_tb3567205c278791d(), t_2);
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_types_FieldType_82f7fbc6(a0.f_1);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, __nm_ta50ddc87433ae1e0(), t_5);
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_bool_34b91b0e(a0.f_2);
x_9 = k_std_map_insert_a965dc39_u(t_7, x_6, __nm_tbccf9675ddb4e96c(), t_8);
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_13 = x_9;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_10: Arc<String>;
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_12: Tstrata_types_Json;
v_10 = __f0;
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_str_a5e0b490(v_10);
r_13 = k_std_map_insert_a965dc39_u(t_11, x_9, __nm_t3f7e4ecaad55dada(), t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_14)) };
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6(mut a0: Tstrata_types_TenantOperationStep) -> Tstrata_types_Json {
let mut r_224: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
let mut v_0: Arc<String>;
let mut v_1: Tstrata_types_ObjectTypeId;
let mut v_2: Tstd_Map_43abfc77;
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
r_224 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o0(v_0, v_1, v_2);
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
let mut v_19: Arc<String>;
let mut v_20: Tstrata_types_ObjectTypeId;
let mut v_21: Tstrata_types_Expr;
let mut v_22: Tstd_Map_43abfc77;
v_19 = __f0;
v_20 = __f1;
v_21 = __f2;
v_22 = __f3;
r_224 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o1(v_19, v_20, v_21, v_22);
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
let mut v_42: Arc<String>;
let mut v_43: Tstrata_types_ObjectTypeId;
let mut v_44: Tstrata_types_Expr;
v_42 = __f0;
v_43 = __f1;
v_44 = __f2;
r_224 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o2(v_42, v_43, v_44);
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_59: Arc<String>;
let mut v_60: Tstrata_types_TenantOperationPostingOwner;
let mut v_61: Tstrata_types_LedgerUnit;
let mut v_62: Tstd_Option_28e54c83;
let mut v_63: Tstrata_types_Expr;
let mut v_64: Arc<String>;
let mut v_65: Tstd_Option_28e54c83;
v_59 = __f0;
v_60 = __f1;
v_61 = __f2;
v_62 = __f3;
v_63 = __f4;
v_64 = __f5;
v_65 = __f6;
r_224 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o3(v_59, v_60, v_61, v_62, v_63, v_64, v_65);
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
let mut v_94: Arc<String>;
let mut v_95: Arc<String>;
let mut v_96: Tstrata_types_Expr;
let mut v_97: Arc<String>;
v_94 = __f0;
v_95 = __f1;
v_96 = __f2;
v_97 = __f3;
r_224 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o4(v_94, v_95, v_96, v_97);
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
let mut v_115: Arc<String>;
let mut v_116: Arc<Vec<Tstrata_types_TenantOperationLeg>>;
let mut v_117: Arc<String>;
let mut v_118: Tstd_Option_28e54c83;
v_115 = __f0;
v_116 = __f1;
v_117 = __f2;
v_118 = __f3;
r_224 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o5(v_115, v_116, v_117, v_118);
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
let mut v_138: Arc<String>;
let mut v_139: Arc<String>;
let mut v_140: Tstrata_types_Expr;
let mut v_141: Arc<String>;
v_138 = __f0;
v_139 = __f1;
v_140 = __f2;
v_141 = __f3;
r_224 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o6(v_138, v_139, v_140, v_141);
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
let mut v_159: Arc<String>;
let mut v_160: Tstrata_types_ObjectTypeId;
let mut v_161: Tstrata_types_Expr;
let mut v_162: Arc<String>;
v_159 = __f0;
v_160 = __f1;
v_161 = __f2;
v_162 = __f3;
r_224 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o7(v_159, v_160, v_161, v_162);
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
let mut v_180: Arc<String>;
let mut v_181: Tstrata_types_BranchTest;
let mut v_182: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut v_183: Arc<Vec<Tstrata_types_TenantOperationStep>>;
v_180 = __f0;
v_181 = __f1;
v_182 = __f2;
v_183 = __f3;
r_224 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o8(v_180, v_181, v_182, v_183);
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
let mut v_203: Arc<String>;
let mut v_204: Tstrata_types_SettingId;
let mut v_205: Tstrata_types_OperationSettingLevel;
let mut v_206: Tstrata_types_Expr;
v_203 = __f0;
v_204 = __f1;
v_205 = __f2;
v_206 = __f3;
r_224 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o9(v_203, v_204, v_205, v_206);
}
_ => {
__nm_trap();
}
}
}
return r_224;
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o0(mut v_0: Arc<String>, mut v_1: Tstrata_types_ObjectTypeId, mut v_2: Tstd_Map_43abfc77) -> Tstrata_types_Json {
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_4: Tstd_Map_3e2222ea;
let mut x_5: Tstd_Map_3e2222ea;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_7: Tstrata_types_Json;
let mut x_8: Tstd_Map_3e2222ea;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Tstrata_types_Json;
let mut x_11: Tstd_Map_3e2222ea;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>;
let mut t_14: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>;
let mut t_15: Tstrata_types_Json;
let mut x_16: Tstd_Map_3e2222ea;
let mut t_17: Tstrata_types_Json;
let mut t_18: Tstd_Map_3e2222ea;
let mut r_224: Tstrata_types_Json;
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_std_map_empty_0cbb3f3c();
x_5 = k_std_map_empty_0cbb3f3c();
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = k_strata_kernel_json_str_a5e0b490(v_0);
x_8 = k_std_map_insert_a965dc39_u(t_6, x_5, __nm_tfde4253a55b7c4de(), t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_1);
x_11 = k_std_map_insert_a965dc39_u(t_9, x_8, __nm_t4fedd35a5b9918c4(), t_10);
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_14 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_15 = k_strata_kernel_json_map_4ec21cea_u(t_13, t_14, v_2);
x_16 = k_std_map_insert_a965dc39_u(t_12, x_11, __nm_tfb57c70901b14bad(), t_15);
t_17 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
t_18 = k_std_map_insert_a965dc39_u(t_3, t_4, __nm_tf9171c0d869b49b4(), t_17);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_18)) };
return r_224;
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o1(mut v_19: Arc<String>, mut v_20: Tstrata_types_ObjectTypeId, mut v_21: Tstrata_types_Expr, mut v_22: Tstd_Map_43abfc77) -> Tstrata_types_Json {
let mut t_23: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_24: Tstd_Map_3e2222ea;
let mut x_25: Tstd_Map_3e2222ea;
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_27: Tstrata_types_Json;
let mut x_28: Tstd_Map_3e2222ea;
let mut t_29: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_30: Tstrata_types_Json;
let mut x_31: Tstd_Map_3e2222ea;
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_33: Tstrata_types_Json;
let mut x_34: Tstd_Map_3e2222ea;
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_36: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>;
let mut t_37: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>;
let mut t_38: Tstrata_types_Json;
let mut x_39: Tstd_Map_3e2222ea;
let mut t_40: Tstrata_types_Json;
let mut t_41: Tstd_Map_3e2222ea;
let mut r_224: Tstrata_types_Json;
t_23 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_24 = k_std_map_empty_0cbb3f3c();
x_25 = k_std_map_empty_0cbb3f3c();
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_27 = k_strata_kernel_json_str_a5e0b490(v_19);
x_28 = k_std_map_insert_a965dc39_u(t_26, x_25, __nm_tfde4253a55b7c4de(), t_27);
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_30 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_20);
x_31 = k_std_map_insert_a965dc39_u(t_29, x_28, __nm_t4fedd35a5b9918c4(), t_30);
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_33 = k_strata_kernel_json_types_Expr_91450e05(v_21);
x_34 = k_std_map_insert_a965dc39_u(t_32, x_31, __nm_ta79dc0c08fc9336b(), t_33);
t_35 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_36 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_37 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_38 = k_strata_kernel_json_map_4ec21cea_u(t_36, t_37, v_22);
x_39 = k_std_map_insert_a965dc39_u(t_35, x_34, __nm_tfb57c70901b14bad(), t_38);
t_40 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_39)) };
t_41 = k_std_map_insert_a965dc39_u(t_23, t_24, __nm_t169484e7e3ea799a(), t_40);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_41)) };
return r_224;
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o2(mut v_42: Arc<String>, mut v_43: Tstrata_types_ObjectTypeId, mut v_44: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Tstd_Map_3e2222ea;
let mut x_47: Tstd_Map_3e2222ea;
let mut t_48: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_49: Tstrata_types_Json;
let mut x_50: Tstd_Map_3e2222ea;
let mut t_51: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_52: Tstrata_types_Json;
let mut x_53: Tstd_Map_3e2222ea;
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_55: Tstrata_types_Json;
let mut x_56: Tstd_Map_3e2222ea;
let mut t_57: Tstrata_types_Json;
let mut t_58: Tstd_Map_3e2222ea;
let mut r_224: Tstrata_types_Json;
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_std_map_empty_0cbb3f3c();
x_47 = k_std_map_empty_0cbb3f3c();
t_48 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_49 = k_strata_kernel_json_str_a5e0b490(v_42);
x_50 = k_std_map_insert_a965dc39_u(t_48, x_47, __nm_tfde4253a55b7c4de(), t_49);
t_51 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_52 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_43);
x_53 = k_std_map_insert_a965dc39_u(t_51, x_50, __nm_t4fedd35a5b9918c4(), t_52);
t_54 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_55 = k_strata_kernel_json_types_Expr_91450e05(v_44);
x_56 = k_std_map_insert_a965dc39_u(t_54, x_53, __nm_ta79dc0c08fc9336b(), t_55);
t_57 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_56)) };
t_58 = k_std_map_insert_a965dc39_u(t_45, t_46, __nm_te94c873738cdcd94(), t_57);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_58)) };
return r_224;
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o3(mut v_59: Arc<String>, mut v_60: Tstrata_types_TenantOperationPostingOwner, mut v_61: Tstrata_types_LedgerUnit, mut v_62: Tstd_Option_28e54c83, mut v_63: Tstrata_types_Expr, mut v_64: Arc<String>, mut v_65: Tstd_Option_28e54c83) -> Tstrata_types_Json {
let mut t_66: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_67: Tstd_Map_3e2222ea;
let mut x_68: Tstd_Map_3e2222ea;
let mut t_69: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_70: Tstrata_types_Json;
let mut x_71: Tstd_Map_3e2222ea;
let mut t_72: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_73: Tstrata_types_Json;
let mut x_74: Tstd_Map_3e2222ea;
let mut t_75: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_76: Tstrata_types_Json;
let mut x_77: Tstd_Map_3e2222ea;
let mut t_78: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_79: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>;
let mut t_80: Tstrata_types_Json;
let mut x_81: Tstd_Map_3e2222ea;
let mut t_82: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_83: Tstrata_types_Json;
let mut x_84: Tstd_Map_3e2222ea;
let mut t_85: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_86: Tstrata_types_Json;
let mut x_87: Tstd_Map_3e2222ea;
let mut t_88: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_89: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>;
let mut t_90: Tstrata_types_Json;
let mut x_91: Tstd_Map_3e2222ea;
let mut t_92: Tstrata_types_Json;
let mut t_93: Tstd_Map_3e2222ea;
let mut r_224: Tstrata_types_Json;
t_66 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_67 = k_std_map_empty_0cbb3f3c();
x_68 = k_std_map_empty_0cbb3f3c();
t_69 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_70 = k_strata_kernel_json_str_a5e0b490(v_59);
x_71 = k_std_map_insert_a965dc39_u(t_69, x_68, __nm_tfde4253a55b7c4de(), t_70);
t_72 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_73 = k_strata_kernel_json_types_TenantOperation_d815211b(v_60);
x_74 = k_std_map_insert_a965dc39_u(t_72, x_71, __nm_t1040e350f8141b2e(), t_73);
t_75 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_76 = k_strata_kernel_json_types_LedgerUnit_249374ef(v_61);
x_77 = k_std_map_insert_a965dc39_u(t_75, x_74, __nm_tdf174922d38a9e92(), t_76);
t_78 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_79 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_80 = k_strata_kernel_json_option_267e642b_u(t_79, v_62);
x_81 = k_std_map_insert_a965dc39_u(t_78, x_77, __nm_t75419ae57e4af79c(), t_80);
t_82 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_83 = k_strata_kernel_json_types_Expr_91450e05(v_63);
x_84 = k_std_map_insert_a965dc39_u(t_82, x_81, __nm_tbc88312ff8400cb2(), t_83);
t_85 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_86 = k_strata_kernel_json_str_a5e0b490(v_64);
x_87 = k_std_map_insert_a965dc39_u(t_85, x_84, __nm_t646173217113f18f(), t_86);
t_88 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_89 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_90 = k_strata_kernel_json_option_267e642b_u(t_89, v_65);
x_91 = k_std_map_insert_a965dc39_u(t_88, x_87, __nm_tc4522a444aceff5b(), t_90);
t_92 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_91)) };
t_93 = k_std_map_insert_a965dc39_u(t_66, t_67, __nm_t2925b20db680e334(), t_92);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_93)) };
return r_224;
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o4(mut v_94: Arc<String>, mut v_95: Arc<String>, mut v_96: Tstrata_types_Expr, mut v_97: Arc<String>) -> Tstrata_types_Json {
let mut t_98: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_99: Tstd_Map_3e2222ea;
let mut x_100: Tstd_Map_3e2222ea;
let mut t_101: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_102: Tstrata_types_Json;
let mut x_103: Tstd_Map_3e2222ea;
let mut t_104: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_105: Tstrata_types_Json;
let mut x_106: Tstd_Map_3e2222ea;
let mut t_107: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_108: Tstrata_types_Json;
let mut x_109: Tstd_Map_3e2222ea;
let mut t_110: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_111: Tstrata_types_Json;
let mut x_112: Tstd_Map_3e2222ea;
let mut t_113: Tstrata_types_Json;
let mut t_114: Tstd_Map_3e2222ea;
let mut r_224: Tstrata_types_Json;
t_98 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_99 = k_std_map_empty_0cbb3f3c();
x_100 = k_std_map_empty_0cbb3f3c();
t_101 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_102 = k_strata_kernel_json_str_a5e0b490(v_94);
x_103 = k_std_map_insert_a965dc39_u(t_101, x_100, __nm_tfde4253a55b7c4de(), t_102);
t_104 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_105 = k_strata_kernel_json_str_a5e0b490(v_95);
x_106 = k_std_map_insert_a965dc39_u(t_104, x_103, __nm_t0d01a1b4cbbdecdd(), t_105);
t_107 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_108 = k_strata_kernel_json_types_Expr_91450e05(v_96);
x_109 = k_std_map_insert_a965dc39_u(t_107, x_106, __nm_tc4522a444aceff5b(), t_108);
t_110 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_111 = k_strata_kernel_json_str_a5e0b490(v_97);
x_112 = k_std_map_insert_a965dc39_u(t_110, x_109, __nm_t646173217113f18f(), t_111);
t_113 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_112)) };
t_114 = k_std_map_insert_a965dc39_u(t_98, t_99, __nm_tbdce5aac0ea2fb71(), t_113);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_114)) };
return r_224;
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o5(mut v_115: Arc<String>, mut v_116: Arc<Vec<Tstrata_types_TenantOperationLeg>>, mut v_117: Arc<String>, mut v_118: Tstd_Option_28e54c83) -> Tstrata_types_Json {
let mut t_119: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_120: Tstd_Map_3e2222ea;
let mut x_121: Tstd_Map_3e2222ea;
let mut t_122: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_123: Tstrata_types_Json;
let mut x_124: Tstd_Map_3e2222ea;
let mut t_125: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_126: Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Tstrata_types_Json>;
let mut t_127: Tstrata_types_Json;
let mut x_128: Tstd_Map_3e2222ea;
let mut t_129: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_130: Tstrata_types_Json;
let mut x_131: Tstd_Map_3e2222ea;
let mut t_132: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_133: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>;
let mut t_134: Tstrata_types_Json;
let mut x_135: Tstd_Map_3e2222ea;
let mut t_136: Tstrata_types_Json;
let mut t_137: Tstd_Map_3e2222ea;
let mut r_224: Tstrata_types_Json;
t_119 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_120 = k_std_map_empty_0cbb3f3c();
x_121 = k_std_map_empty_0cbb3f3c();
t_122 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_123 = k_strata_kernel_json_str_a5e0b490(v_115);
x_124 = k_std_map_insert_a965dc39_u(t_122, x_121, __nm_tfde4253a55b7c4de(), t_123);
t_125 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_126 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationLeg| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_7b0a599d(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Tstrata_types_Json>) };
t_127 = k_strata_kernel_json_array_4687d4fb_u(t_126, v_116);
x_128 = k_std_map_insert_a965dc39_u(t_125, x_124, __nm_te6d9a4ef52f0dc59(), t_127);
t_129 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_130 = k_strata_kernel_json_str_a5e0b490(v_117);
x_131 = k_std_map_insert_a965dc39_u(t_129, x_128, __nm_t646173217113f18f(), t_130);
t_132 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_133 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_134 = k_strata_kernel_json_option_267e642b_u(t_133, v_118);
x_135 = k_std_map_insert_a965dc39_u(t_132, x_131, __nm_tc4522a444aceff5b(), t_134);
t_136 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_135)) };
t_137 = k_std_map_insert_a965dc39_u(t_119, t_120, __nm_t10f289352a1878f2(), t_136);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_137)) };
return r_224;
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o6(mut v_138: Arc<String>, mut v_139: Arc<String>, mut v_140: Tstrata_types_Expr, mut v_141: Arc<String>) -> Tstrata_types_Json {
let mut t_142: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_143: Tstd_Map_3e2222ea;
let mut x_144: Tstd_Map_3e2222ea;
let mut t_145: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_146: Tstrata_types_Json;
let mut x_147: Tstd_Map_3e2222ea;
let mut t_148: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_149: Tstrata_types_Json;
let mut x_150: Tstd_Map_3e2222ea;
let mut t_151: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_152: Tstrata_types_Json;
let mut x_153: Tstd_Map_3e2222ea;
let mut t_154: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_155: Tstrata_types_Json;
let mut x_156: Tstd_Map_3e2222ea;
let mut t_157: Tstrata_types_Json;
let mut t_158: Tstd_Map_3e2222ea;
let mut r_224: Tstrata_types_Json;
t_142 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_143 = k_std_map_empty_0cbb3f3c();
x_144 = k_std_map_empty_0cbb3f3c();
t_145 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_146 = k_strata_kernel_json_str_a5e0b490(v_138);
x_147 = k_std_map_insert_a965dc39_u(t_145, x_144, __nm_tfde4253a55b7c4de(), t_146);
t_148 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_149 = k_strata_kernel_json_str_a5e0b490(v_139);
x_150 = k_std_map_insert_a965dc39_u(t_148, x_147, __nm_te2ae2233ee82a215(), t_149);
t_151 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_152 = k_strata_kernel_json_types_Expr_91450e05(v_140);
x_153 = k_std_map_insert_a965dc39_u(t_151, x_150, __nm_tc4522a444aceff5b(), t_152);
t_154 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_155 = k_strata_kernel_json_str_a5e0b490(v_141);
x_156 = k_std_map_insert_a965dc39_u(t_154, x_153, __nm_t646173217113f18f(), t_155);
t_157 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_156)) };
t_158 = k_std_map_insert_a965dc39_u(t_142, t_143, __nm_t50ec56d6ec69ddbb(), t_157);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_158)) };
return r_224;
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o7(mut v_159: Arc<String>, mut v_160: Tstrata_types_ObjectTypeId, mut v_161: Tstrata_types_Expr, mut v_162: Arc<String>) -> Tstrata_types_Json {
let mut t_163: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_164: Tstd_Map_3e2222ea;
let mut x_165: Tstd_Map_3e2222ea;
let mut t_166: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_167: Tstrata_types_Json;
let mut x_168: Tstd_Map_3e2222ea;
let mut t_169: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_170: Tstrata_types_Json;
let mut x_171: Tstd_Map_3e2222ea;
let mut t_172: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_173: Tstrata_types_Json;
let mut x_174: Tstd_Map_3e2222ea;
let mut t_175: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_176: Tstrata_types_Json;
let mut x_177: Tstd_Map_3e2222ea;
let mut t_178: Tstrata_types_Json;
let mut t_179: Tstd_Map_3e2222ea;
let mut r_224: Tstrata_types_Json;
t_163 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_164 = k_std_map_empty_0cbb3f3c();
x_165 = k_std_map_empty_0cbb3f3c();
t_166 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_167 = k_strata_kernel_json_str_a5e0b490(v_159);
x_168 = k_std_map_insert_a965dc39_u(t_166, x_165, __nm_tfde4253a55b7c4de(), t_167);
t_169 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_170 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_160);
x_171 = k_std_map_insert_a965dc39_u(t_169, x_168, __nm_t4fedd35a5b9918c4(), t_170);
t_172 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_173 = k_strata_kernel_json_types_Expr_91450e05(v_161);
x_174 = k_std_map_insert_a965dc39_u(t_172, x_171, __nm_t7377f77db2032719(), t_173);
t_175 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_176 = k_strata_kernel_json_str_a5e0b490(v_162);
x_177 = k_std_map_insert_a965dc39_u(t_175, x_174, __nm_t6eeef4ae5635575a(), t_176);
t_178 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_177)) };
t_179 = k_std_map_insert_a965dc39_u(t_163, t_164, __nm_t11fc1983d208ffd8(), t_178);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_179)) };
return r_224;
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o8(mut v_180: Arc<String>, mut v_181: Tstrata_types_BranchTest, mut v_182: Arc<Vec<Tstrata_types_TenantOperationStep>>, mut v_183: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Tstrata_types_Json {
let mut t_184: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_185: Tstd_Map_3e2222ea;
let mut x_186: Tstd_Map_3e2222ea;
let mut t_187: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_188: Tstrata_types_Json;
let mut x_189: Tstd_Map_3e2222ea;
let mut t_190: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_191: Tstrata_types_Json;
let mut x_192: Tstd_Map_3e2222ea;
let mut t_193: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_194: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>;
let mut t_195: Tstrata_types_Json;
let mut x_196: Tstd_Map_3e2222ea;
let mut t_197: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_198: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>;
let mut t_199: Tstrata_types_Json;
let mut x_200: Tstd_Map_3e2222ea;
let mut t_201: Tstrata_types_Json;
let mut t_202: Tstd_Map_3e2222ea;
let mut r_224: Tstrata_types_Json;
t_184 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_185 = k_std_map_empty_0cbb3f3c();
x_186 = k_std_map_empty_0cbb3f3c();
t_187 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_188 = k_strata_kernel_json_str_a5e0b490(v_180);
x_189 = k_std_map_insert_a965dc39_u(t_187, x_186, __nm_tfde4253a55b7c4de(), t_188);
t_190 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_191 = k_strata_kernel_json_types_BranchTest_f5c6328b(v_181);
x_192 = k_std_map_insert_a965dc39_u(t_190, x_189, __nm_t75b150e36b0729a2(), t_191);
t_193 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_194 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_40bf7fd6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>) };
t_195 = k_strata_kernel_json_array_1590090c_u(t_194, v_182);
x_196 = k_std_map_insert_a965dc39_u(t_193, x_192, __nm_t5a7fabf7feff0fcb(), t_195);
t_197 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_198 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_40bf7fd6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>) };
t_199 = k_strata_kernel_json_array_1590090c_u(t_198, v_183);
x_200 = k_std_map_insert_a965dc39_u(t_197, x_196, __nm_te4ee4efa794e6db5(), t_199);
t_201 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_200)) };
t_202 = k_std_map_insert_a965dc39_u(t_184, t_185, __nm_tb8b6bfd950a9332a(), t_201);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_202)) };
return r_224;
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o9(mut v_203: Arc<String>, mut v_204: Tstrata_types_SettingId, mut v_205: Tstrata_types_OperationSettingLevel, mut v_206: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_207: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_208: Tstd_Map_3e2222ea;
let mut x_209: Tstd_Map_3e2222ea;
let mut t_210: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_211: Tstrata_types_Json;
let mut x_212: Tstd_Map_3e2222ea;
let mut t_213: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_214: Tstrata_types_Json;
let mut x_215: Tstd_Map_3e2222ea;
let mut t_216: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_217: Tstrata_types_Json;
let mut x_218: Tstd_Map_3e2222ea;
let mut t_219: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_220: Tstrata_types_Json;
let mut x_221: Tstd_Map_3e2222ea;
let mut t_222: Tstrata_types_Json;
let mut t_223: Tstd_Map_3e2222ea;
let mut r_224: Tstrata_types_Json;
t_207 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_208 = k_std_map_empty_0cbb3f3c();
x_209 = k_std_map_empty_0cbb3f3c();
t_210 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_211 = k_strata_kernel_json_str_a5e0b490(v_203);
x_212 = k_std_map_insert_a965dc39_u(t_210, x_209, __nm_tfde4253a55b7c4de(), t_211);
t_213 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_214 = k_strata_kernel_json_types_SettingId_1233f38a(v_204);
x_215 = k_std_map_insert_a965dc39_u(t_213, x_212, __nm_td90bd83ef2471fff(), t_214);
t_216 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_217 = k_strata_kernel_json_types_OperationSettin_d76f5ae6(v_205);
x_218 = k_std_map_insert_a965dc39_u(t_216, x_215, __nm_t9c754a9078ba8bb2(), t_217);
t_219 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_220 = k_strata_kernel_json_types_Expr_91450e05(v_206);
x_221 = k_std_map_insert_a965dc39_u(t_219, x_218, __nm_tb24a5876733d2e89(), t_220);
t_222 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_221)) };
t_223 = k_std_map_insert_a965dc39_u(t_207, t_208, __nm_ta05565158d094e21(), t_222);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_223)) };
return r_224;
}

pub fn k_strata_kernel_json_types_TenantOperation_4aa1e3d9(mut a0: Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstrata_types_Json;
let mut x_3: Tstd_Map_3e2222ea;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Tstrata_types_Json;
let mut x_6: Tstd_Map_3e2222ea;
let mut r_10: Tstd_Map_3e2222ea;
let mut x_11: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(a0.f_0);
x_3 = k_std_map_insert_a965dc39_u(t_1, x_0, __nm_t4fedd35a5b9918c4(), t_2);
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, __nm_tfd91cd96bed05e24(), t_5);
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_10 = x_6;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_7: Tstrata_types_FieldId;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstrata_types_Json;
v_7 = __f0;
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_7);
r_10 = k_std_map_insert_a965dc39_u(t_8, x_6, __nm_t4e8f64f6a5c04396(), t_9);
}
_ => {
__nm_trap();
}
}
}
x_11 = r_10;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_11)) };
}

pub fn k_strata_kernel_json_types_TenantOperation_7b0a599d(mut a0: Tstrata_types_TenantOperationLeg) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstrata_types_Json;
let mut x_3: Tstd_Map_3e2222ea;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Tstrata_types_Json;
let mut x_6: Tstd_Map_3e2222ea;
let mut r_10: Tstd_Map_3e2222ea;
let mut x_11: Tstd_Map_3e2222ea;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Tstrata_types_Json;
let mut x_14: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TenantOperation_d815211b(a0.f_0);
x_3 = k_std_map_insert_a965dc39_u(t_1, x_0, __nm_t1040e350f8141b2e(), t_2);
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_types_LedgerUnit_249374ef(a0.f_1);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, __nm_tdf174922d38a9e92(), t_5);
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_10 = x_6;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_7: Tstrata_types_Expr;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstrata_types_Json;
v_7 = __f0;
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_strata_kernel_json_types_Expr_91450e05(v_7);
r_10 = k_std_map_insert_a965dc39_u(t_8, x_6, __nm_t75419ae57e4af79c(), t_9);
}
_ => {
__nm_trap();
}
}
}
x_11 = r_10;
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_strata_kernel_json_types_Expr_91450e05(a0.f_3);
x_14 = k_std_map_insert_a965dc39_u(t_12, x_11, __nm_tbc88312ff8400cb2(), t_13);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_14)) };
}

pub fn k_strata_kernel_json_types_TenantOperation_7d0fdbff(mut a0: Tstrata_types_TenantOperationId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f(mut a0: Tstrata_types_TenantOperationDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstrata_types_Json;
let mut x_3: Tstd_Map_3e2222ea;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Tstrata_types_Json;
let mut x_6: Tstd_Map_3e2222ea;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json>;
let mut t_9: Tstrata_types_Json;
let mut x_10: Tstd_Map_3e2222ea;
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_12: Tstrata_types_Json;
let mut x_13: Tstd_Map_3e2222ea;
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_15: Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json>;
let mut t_16: Tstrata_types_Json;
let mut x_17: Tstd_Map_3e2222ea;
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_19: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Tstrata_types_Json>;
let mut t_20: Tstrata_types_Json;
let mut x_21: Tstd_Map_3e2222ea;
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_23: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>;
let mut t_24: Tstrata_types_Json;
let mut x_25: Tstd_Map_3e2222ea;
let mut r_29: Tstd_Map_3e2222ea;
let mut x_30: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(a0.f_0);
x_3 = k_std_map_insert_a965dc39_u(t_1, x_0, __nm_tfde4253a55b7c4de(), t_2);
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, __nm_t3f7e4ecaad55dada(), t_5);
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_200957cc(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json>) };
t_9 = k_strata_kernel_json_array_cae96dfd_u(t_8, a0.f_2);
x_10 = k_std_map_insert_a965dc39_u(t_7, x_6, __nm_t2b56ebfb59891868(), t_9);
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_types_TenantOperation_bc33b4e1(a0.f_3);
x_13 = k_std_map_insert_a965dc39_u(t_11, x_10, __nm_ta02df7ce22c87510(), t_12);
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationSubject| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_4aa1e3d9(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json>) };
t_16 = k_strata_kernel_json_option_2f10ff15_u(t_15, a0.f_4);
x_17 = k_std_map_insert_a965dc39_u(t_14, x_13, __nm_t08e5c3d3622e9594(), t_16);
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_19 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationCondition| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_e1958ce0(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Tstrata_types_Json>) };
t_20 = k_strata_kernel_json_array_dc70fd3b_u(t_19, a0.f_5);
x_21 = k_std_map_insert_a965dc39_u(t_18, x_17, __nm_t3de53c0c9ec093fd(), t_20);
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_40bf7fd6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>) };
t_24 = k_strata_kernel_json_array_1590090c_u(t_23, a0.f_6);
x_25 = k_std_map_insert_a965dc39_u(t_22, x_21, __nm_t4de8e3d13e892d95(), t_24);
{ let __nm_s = a0.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2a84d40::C0 => {
r_29 = x_25;
}
__nm_Tstd_Option_f2a84d40::C1(__f0) => {
let mut v_26: Tstrata_types_AgentPolicy;
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_28: Tstrata_types_Json;
v_26 = __f0;
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_json_types_AgentPolicy_768f4c28(v_26);
r_29 = k_std_map_insert_a965dc39_u(t_27, x_25, __nm_tedc576afefff88de(), t_28);
}
_ => {
__nm_trap();
}
}
}
x_30 = r_29;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_30)) };
}

pub fn k_strata_kernel_json_types_TenantOperation_bc33b4e1(mut a0: Tstrata_types_TenantOperationInvokers) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstrata_types_Json;
let mut x_3: Tstd_Map_3e2222ea;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>;
let mut t_6: Tstrata_types_Json;
let mut x_7: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_bool_34b91b0e(a0.f_0);
x_3 = k_std_map_insert_a965dc39_u(t_1, x_0, __nm_t8940d59a41082502(), t_2);
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_6 = k_strata_kernel_json_set_31bb4736_u(t_5, a0.f_1);
x_7 = k_std_map_insert_a965dc39_u(t_4, x_3, __nm_tfa0d368552a7035f(), t_6);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_7)) };
}

pub fn k_strata_kernel_json_types_TenantOperation_d815211b(mut a0: Tstrata_types_TenantOperationPostingOwner) -> Tstrata_types_Json {
let mut r_18: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationPostingOwner::C0 => {
r_18 = k_strata_kernel_json_types_TenantOperation_d815211b_k0437eb59();
}
__nm_Tstrata_types_TenantOperationPostingOwner::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerPoolName;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstd_Map_3e2222ea;
let mut x_3: Tstd_Map_3e2222ea;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Tstrata_types_Json;
let mut x_6: Tstd_Map_3e2222ea;
let mut t_7: Tstrata_types_Json;
let mut t_8: Tstd_Map_3e2222ea;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
x_3 = k_std_map_empty_0cbb3f3c();
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_types_LedgerPoolName_3dad6675(v_0);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, __nm_t214fb570cff5d0e6(), t_5);
t_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_6)) };
t_8 = k_std_map_insert_a965dc39_u(t_1, t_2, __nm_tbbe8ee70f08b6456(), t_7);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_8)) };
}
__nm_Tstrata_types_TenantOperationPostingOwner::C2(__f0) => {
let mut v_9: Tstrata_types_Expr;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Map_3e2222ea;
let mut x_12: Tstd_Map_3e2222ea;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_14: Tstrata_types_Json;
let mut x_15: Tstd_Map_3e2222ea;
let mut t_16: Tstrata_types_Json;
let mut t_17: Tstd_Map_3e2222ea;
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_empty_0cbb3f3c();
x_12 = k_std_map_empty_0cbb3f3c();
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_Expr_91450e05(v_9);
x_15 = k_std_map_insert_a965dc39_u(t_13, x_12, __nm_tc53076276e0c0460(), t_14);
t_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_15)) };
t_17 = k_std_map_insert_a965dc39_u(t_10, t_11, __nm_t2251846ea946e2a7(), t_16);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_17)) };
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

fn k_strata_kernel_json_types_TenantOperation_d815211b_k0437eb59__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t173ddcf35cb29f72())) };
}

pub fn k_strata_kernel_json_types_TenantOperation_d815211b_k0437eb59() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_TenantOperation_d815211b_k0437eb59, k_strata_kernel_json_types_TenantOperation_d815211b_k0437eb59__nm_init)) }

pub fn k_strata_kernel_json_types_TenantOperation_e1958ce0(mut a0: Tstrata_types_TenantOperationCondition) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstrata_types_Json;
let mut x_3: Tstd_Map_3e2222ea;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Tstrata_types_Json;
let mut x_6: Tstd_Map_3e2222ea;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Tstrata_types_Json;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstrata_types_Json;
let mut x_12: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_3 = k_std_map_insert_a965dc39_u(t_1, x_0, __nm_tfde4253a55b7c4de(), t_2);
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_types_Expr_91450e05(a0.f_1);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, __nm_tfb4ab9dc95bbb5e5(), t_5);
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_str_a5e0b490(a0.f_2);
x_9 = k_std_map_insert_a965dc39_u(t_7, x_6, __nm_t6eeef4ae5635575a(), t_8);
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_json_str_a5e0b490(a0.f_3);
x_12 = k_std_map_insert_a965dc39_u(t_10, x_9, __nm_tb1535ee18e138d45(), t_11);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_TimeBucketUnit_ea1ad152(mut a0: Tstrata_types_TimeBucketUnit) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TimeBucketUnit::C0 => {
r_0 = k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_kc81f3d0b();
}
__nm_Tstrata_types_TimeBucketUnit::C1 => {
r_0 = k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k084e19b0();
}
__nm_Tstrata_types_TimeBucketUnit::C2 => {
r_0 = k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k0ed0d240();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k084e19b0__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_tac178670fcae3b59())) };
}

pub fn k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k084e19b0() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k084e19b0, k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k084e19b0__nm_init)) }

fn k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k0ed0d240__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t9057c1c0c6ded711())) };
}

pub fn k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k0ed0d240() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k0ed0d240, k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k0ed0d240__nm_init)) }

fn k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_kc81f3d0b__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t9d6eb6de8daf7bb7())) };
}

pub fn k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_kc81f3d0b() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_kc81f3d0b, k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_kc81f3d0b__nm_init)) }

pub fn k_strata_kernel_json_types_TimeBucket_add7b2ff(mut a0: Tstrata_types_TimeBucket) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstrata_types_Json;
let mut x_3: Tstd_Map_3e2222ea;
let mut r_7: Tstd_Map_3e2222ea;
let mut x_8: Tstd_Map_3e2222ea;
let mut r_12: Tstd_Map_3e2222ea;
let mut x_13: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TimeBucketUnit_ea1ad152(a0.f_0);
x_3 = k_std_map_insert_a965dc39_u(t_1, x_0, __nm_tdf174922d38a9e92(), t_2);
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_960e8fd3::C0 => {
r_7 = x_3;
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
let mut v_4: i64;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Tstrata_types_Json;
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_i64_7274323c(v_4);
r_7 = k_std_map_insert_a965dc39_u(t_5, x_3, __nm_t5d21cebdbe23a6c0(), t_6);
}
_ => {
__nm_trap();
}
}
}
x_8 = r_7;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_12 = x_8;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_9: u32;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstrata_types_Json;
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_json_u32_b573195b(v_9);
r_12 = k_std_map_insert_a965dc39_u(t_10, x_8, __nm_t876b87e14d052edf(), t_11);
}
_ => {
__nm_trap();
}
}
}
x_13 = r_12;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_13)) };
}

pub fn k_strata_kernel_json_types_Timestamp_85bf3549(mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Json {
return k_strata_kernel_json_i64_7274323c(a0.f_0);
}

pub fn k_strata_kernel_json_types_Uuid_5d938ad9(mut a0: Tstrata_types_Uuid) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a0.f_0)) };
}

pub fn k_strata_kernel_json_types_Value_9f8198f0(mut a0: Tstrata_types_Value) -> Tstrata_types_Json {
let mut r_31: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_31 = k_strata_kernel_json_types_Value_9f8198f0_kca769f5c();
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_0: u8;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstd_Map_3e2222ea;
let mut t_3: Tstrata_types_Json;
let mut t_4: Tstd_Map_3e2222ea;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
t_3 = k_strata_kernel_json_bool_34b91b0e(v_0);
t_4 = k_std_map_insert_a965dc39_u(t_1, t_2, __nm_tec3df30ee95e84a0(), t_3);
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_4)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_5: i64;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_7: Tstd_Map_3e2222ea;
let mut t_8: Tstrata_types_Json;
let mut t_9: Tstd_Map_3e2222ea;
v_5 = __f0;
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = k_std_map_empty_0cbb3f3c();
t_8 = k_strata_kernel_json_i64_7274323c(v_5);
t_9 = k_std_map_insert_a965dc39_u(t_6, t_7, __nm_tb74ae04d17863114(), t_8);
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_9)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_10: Arc<String>;
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_12: Tstd_Map_3e2222ea;
let mut t_13: Tstrata_types_Json;
let mut t_14: Tstd_Map_3e2222ea;
v_10 = __f0;
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = k_std_map_empty_0cbb3f3c();
t_13 = k_strata_kernel_json_str_a5e0b490(v_10);
t_14 = k_std_map_insert_a965dc39_u(t_11, t_12, __nm_tee8acb5c673f209e(), t_13);
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_14)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_15: i64;
let mut t_16: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_17: Tstd_Map_3e2222ea;
let mut t_18: Tstrata_types_Json;
let mut t_19: Tstd_Map_3e2222ea;
v_15 = __f0;
t_16 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_17 = k_std_map_empty_0cbb3f3c();
t_18 = k_strata_kernel_json_i64_7274323c(v_15);
t_19 = k_std_map_insert_a965dc39_u(t_16, t_17, __nm_t57595963b7e36b7f(), t_18);
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_19)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_20: Tstrata_types_RecordId;
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_22: Tstd_Map_3e2222ea;
let mut t_23: Tstrata_types_Json;
let mut t_24: Tstd_Map_3e2222ea;
v_20 = __f0;
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_22 = k_std_map_empty_0cbb3f3c();
t_23 = k_strata_kernel_json_types_RecordId_5bd2d2d8(v_20);
t_24 = k_std_map_insert_a965dc39_u(t_21, t_22, __nm_t9fa1d5441754496e(), t_23);
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_24)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_25: Arc<Vec<Tstrata_types_Value>>;
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_27: Tstd_Map_3e2222ea;
let mut t_28: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>;
let mut t_29: Tstrata_types_Json;
let mut t_30: Tstd_Map_3e2222ea;
v_25 = __f0;
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_27 = k_std_map_empty_0cbb3f3c();
t_28 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_29 = k_strata_kernel_json_array_36516a42_u(t_28, v_25);
t_30 = k_std_map_insert_a965dc39_u(t_26, t_27, __nm_t446930593e60b237(), t_29);
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_30)) };
}
_ => {
__nm_trap();
}
}
}
return r_31;
}

fn k_strata_kernel_json_types_Value_9f8198f0_kca769f5c__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t431f77e4d2b517de())) };
}

pub fn k_strata_kernel_json_types_Value_9f8198f0_kca769f5c() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_types_Value_9f8198f0_kca769f5c, k_strata_kernel_json_types_Value_9f8198f0_kca769f5c__nm_init)) }

pub fn k_strata_kernel_json_u32_b573195b(mut a0: u32) -> Tstrata_types_Json {
let mut t_0: Big;
let mut t_1: Arc<String>;
t_0 = __nm_bofu(((a0) as u128));
t_1 = __nm_bdec(t_0);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_1)) };
}

pub fn k_strata_kernel_json_u64_08c95e84(mut a0: u64) -> Tstrata_types_Json {
let mut t_0: Big;
let mut t_1: Arc<String>;
t_0 = __nm_bofu(((a0) as u128));
t_1 = __nm_bdec(t_0);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_1)) };
}

struct __nm_Ks {
__nm_c7d9f479e4b67435e: std::cell::RefCell<Option<Tstrata_types_Json>>,
__nm_t001af81b3a657f43: std::cell::RefCell<Option<Arc<String>>>,
__nm_t01746a8fe66e4179: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0338ccf2edd70de9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0340a08852340541: std::cell::RefCell<Option<Arc<String>>>,
__nm_t03b80503b1c4afd5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t03e0e6dea84d9f7d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0526086e42d4201d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0590ff7093d5b459: std::cell::RefCell<Option<Arc<String>>>,
__nm_t080f9789a9034727: std::cell::RefCell<Option<Arc<String>>>,
__nm_t08e5c3d3622e9594: std::cell::RefCell<Option<Arc<String>>>,
__nm_t08f0939b59186bba: std::cell::RefCell<Option<Arc<String>>>,
__nm_t091fd52a74634f64: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0d01a1b4cbbdecdd: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0e1630e583b57e14: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1040e350f8141b2e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t10f289352a1878f2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t11fc1983d208ffd8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t135da9184abdfef6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t14c13dfbcbfa7adb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1549c834499d70a6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t156360b03a87c988: std::cell::RefCell<Option<Arc<String>>>,
__nm_t169484e7e3ea799a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t16d223885a767d6b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t173ddcf35cb29f72: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1882befd40aa4ef6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t19a8ac2a85bdac0e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1a4952782e69c3dc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1cbe2c3134e0ac8e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t214fb570cff5d0e6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2200ad70f62629a5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2251846ea946e2a7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2553fbc59d76041a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t25683201573473c5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t25f64849792edc65: std::cell::RefCell<Option<Arc<String>>>,
__nm_t26b4f4068c15591b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t28dc32f0d683527c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2925b20db680e334: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2a76eab95a78aef3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2b35ccd7d3c3344e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2b56ebfb59891868: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3046589f5fc2e544: std::cell::RefCell<Option<Arc<String>>>,
__nm_t33432f7d5c94950b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t34cf85d360ae5d95: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t37c98e74c8b04643: std::cell::RefCell<Option<Arc<String>>>,
__nm_t37e236fe44b47346: std::cell::RefCell<Option<Arc<String>>>,
__nm_t38241d00840bffb6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3a08a715c3de003a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3aa5b753ed597178: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3de53c0c9ec093fd: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3f7e4ecaad55dada: std::cell::RefCell<Option<Arc<String>>>,
__nm_t40d1b3910bcdf89f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t420657732f745dff: std::cell::RefCell<Option<Arc<String>>>,
__nm_t42b3061fa73bec6b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t431f77e4d2b517de: std::cell::RefCell<Option<Arc<String>>>,
__nm_t446930593e60b237: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4598f97d3fb2b494: std::cell::RefCell<Option<Arc<String>>>,
__nm_t487ebcd2262690c3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4de8e3d13e892d95: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4e1222ce78131bd2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4e8cd1d8a0ce97a0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4e8f64f6a5c04396: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4f10748be5a84850: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4fedd35a5b9918c4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t503faa506be0681e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t50ec56d6ec69ddbb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5183519a1d341112: std::cell::RefCell<Option<Arc<String>>>,
__nm_t52e0a0cdbf660560: std::cell::RefCell<Option<Arc<String>>>,
__nm_t57595963b7e36b7f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t57ec61f02b1c17d0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t58711169396ded5c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t58ee0049eca94dd0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t59c03de15b88ceac: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5a7fabf7feff0fcb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5abcc2f43b5de8f2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5c077be5ffeb3b1d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5c2699dfcb53362e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5d21cebdbe23a6c0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5e8dab58c082b3c4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t604a7d77e9238547: std::cell::RefCell<Option<Arc<String>>>,
__nm_t60d1894dc9202e65: std::cell::RefCell<Option<Arc<String>>>,
__nm_t61f4dc1201c5bf6a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6430f730a91e5fe3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t643766b5ba88e84a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t646173217113f18f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6770e3b2411c4af5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t68d049c2856df2aa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t68f90235461906e8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6c91b188a44cb443: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6ddbb70841566b0d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6eeef4ae5635575a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7166e464bbaf83a1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t717fa1754842f007: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7225f16dee8761bd: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7256a324819e89af: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7377f77db2032719: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7482a9b637f8143b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7513a9f035c9289e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t75419ae57e4af79c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t75b150e36b0729a2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7630958b9f95a915: std::cell::RefCell<Option<Arc<String>>>,
__nm_t77413b11a83af426: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7f0e351f6e3c1c0c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t801f2af787b00396: std::cell::RefCell<Option<Arc<String>>>,
__nm_t86c1a12869404014: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8728765e0fc07613: std::cell::RefCell<Option<Arc<String>>>,
__nm_t876b87e14d052edf: std::cell::RefCell<Option<Arc<String>>>,
__nm_t87d2bab0dfc35767: std::cell::RefCell<Option<Arc<String>>>,
__nm_t87dc2d628019c203: std::cell::RefCell<Option<Arc<String>>>,
__nm_t88d25c60bb2e6d8a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8940d59a41082502: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8ad371f774f48754: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8c1c9c3abd68b438: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8c850ca287b1e8aa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8d671446ca39de9a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8dff35bfa74037b4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9057c1c0c6ded711: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9314295f797c7411: std::cell::RefCell<Option<Arc<String>>>,
__nm_t96f2c46d1f2c20ba: std::cell::RefCell<Option<Arc<String>>>,
__nm_t991a18b1bd070677: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9ae8178eff6624b1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9b6ac04f29023247: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9b6f773ca321876b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9c754a9078ba8bb2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9d6eb6de8daf7bb7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9db92e3c9dbd3abf: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9fa1d5441754496e: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta02df7ce22c87510: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta05565158d094e21: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta50ddc87433ae1e0: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta7227bd9ff236664: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta77362d9babd5416: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta79dc0c08fc9336b: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta7ff9e33a42c83fe: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta97fd0b85ba3012b: std::cell::RefCell<Option<Arc<String>>>,
__nm_tab17506d42480957: std::cell::RefCell<Option<Arc<String>>>,
__nm_tac178670fcae3b59: std::cell::RefCell<Option<Arc<String>>>,
__nm_tacf0b59b6e907f81: std::cell::RefCell<Option<Arc<String>>>,
__nm_taf4a29d5d106353b: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb0417792d5cd6243: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb1535ee18e138d45: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb24a5876733d2e89: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb3567205c278791d: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb4fa2cc3b3605c12: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb50677fbd50024e7: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb53111bab9468bfa: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb6de26b1bbd9d889: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb6e10fcb77c8a0dd: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb74ae04d17863114: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb85598ec2d5aab49: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb8b6bfd950a9332a: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb989f5560d5baffb: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb9fb68997c2c8957: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbb62958956466a33: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbbe8ee70f08b6456: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbc12133b4738341a: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbc88312ff8400cb2: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbccf9675ddb4e96c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbdce5aac0ea2fb71: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbe051deeedb51398: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbe4726d146b7db93: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc3c9c903baa32010: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc4522a444aceff5b: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc53076276e0c0460: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc55b9816a1e765fb: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc6a75dc591a18b2d: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc8ddcef7cb151b76: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc8fd77ff6ea2d5c9: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcaa1f5a310309e13: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcacc9c1d1729675f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcf4cbeaa8dab6a94: std::cell::RefCell<Option<Arc<String>>>,
__nm_td022ee7d29a2ba41: std::cell::RefCell<Option<Arc<String>>>,
__nm_td2461949191865b0: std::cell::RefCell<Option<Arc<String>>>,
__nm_td57b2de3d6f6f72f: std::cell::RefCell<Option<Arc<String>>>,
__nm_td581b20c7077afd4: std::cell::RefCell<Option<Arc<String>>>,
__nm_td5b8b13c8b986518: std::cell::RefCell<Option<Arc<String>>>,
__nm_td7e78ef9a5a89079: std::cell::RefCell<Option<Arc<String>>>,
__nm_td8b446177ef228c9: std::cell::RefCell<Option<Arc<String>>>,
__nm_td90bd83ef2471fff: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdc869f20bcff2138: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdd789fa5851d07e1: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdf174922d38a9e92: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdf4e4de7584d0957: std::cell::RefCell<Option<Arc<String>>>,
__nm_te10431b82748102b: std::cell::RefCell<Option<Arc<String>>>,
__nm_te1529fbdf4a339db: std::cell::RefCell<Option<Arc<String>>>,
__nm_te2ae2233ee82a215: std::cell::RefCell<Option<Arc<String>>>,
__nm_te46844dbc9d4001b: std::cell::RefCell<Option<Arc<String>>>,
__nm_te4ee4efa794e6db5: std::cell::RefCell<Option<Arc<String>>>,
__nm_te509cecb2c0815df: std::cell::RefCell<Option<Arc<String>>>,
__nm_te56c5b30f3a368c2: std::cell::RefCell<Option<Arc<String>>>,
__nm_te6d9a4ef52f0dc59: std::cell::RefCell<Option<Arc<String>>>,
__nm_te7194410a1a1751e: std::cell::RefCell<Option<Arc<String>>>,
__nm_te94c873738cdcd94: std::cell::RefCell<Option<Arc<String>>>,
__nm_tec3df30ee95e84a0: std::cell::RefCell<Option<Arc<String>>>,
__nm_tecda261f78361243: std::cell::RefCell<Option<Arc<String>>>,
__nm_tedc576afefff88de: std::cell::RefCell<Option<Arc<String>>>,
__nm_tee8acb5c673f209e: std::cell::RefCell<Option<Arc<String>>>,
__nm_teed86dd4b021a821: std::cell::RefCell<Option<Arc<String>>>,
__nm_tefcb35c41ed01ea7: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf04320c83da6a41c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf2b2851f01e1568f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf2bdf63fb26484ef: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf5539bf1fca7e69e: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf87d3f2dc54641d5: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf9171c0d869b49b4: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfa0d368552a7035f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfb4ab9dc95bbb5e5: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfb57c70901b14bad: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfbca3e60162ff2b4: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfd91cd96bed05e24: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfde4253a55b7c4de: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfe33efb0ed6c85f4: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_json_str_types_Record_07f4e56f_kb3c672dc: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_json_text_9f83c7e0_k1aca4643: std::cell::RefCell<Option<Arc<Vec<u8>>>>,
k_strata_kernel_json_types_AgentPolicy_768f4c28_k8ceb474a: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_AgentPolicy_768f4c28_ka1df3bba: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_AgentPolicy_768f4c28_ke629cdb1: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_AgentPolicy_768f4c28_kfa579ba8: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_AggregateKind_7a90d894_k090a4bf0: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_AggregateKind_7a90d894_k5acb7246: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_AggregateKind_7a90d894_k614fe634: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_AggregateKind_7a90d894_k6d438007: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_AggregateKind_7a90d894_k7fc4c5b1: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_AggregateKind_7a90d894_kbf73edfe: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_ArithOp_14a2a37e_k0049d59c: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_ArithOp_14a2a37e_k3246b134: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_ArithOp_14a2a37e_k7d274f72: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_CmpOp_88f73682_k05f42610: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_CmpOp_88f73682_k172ad345: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_CmpOp_88f73682_k603071b9: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_CmpOp_88f73682_k8f134f14: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_CmpOp_88f73682_k9cac7619: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_CmpOp_88f73682_kb01c8ee1: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_DurationUnit_59f13873_k2fd02e88: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_DurationUnit_59f13873_k38d43dd9: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_DurationUnit_59f13873_kd5358071: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_Expr_91450e05_k490051a6: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_Expr_91450e05_k9a4f495c: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Json>>>>,
k_strata_kernel_json_types_Expr_91450e05_ke5ed4614: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_FieldType_82f7fbc6_k19a89af5: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_FieldType_82f7fbc6_k354e75d8: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_FieldType_82f7fbc6_kcb056b11: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_FieldType_82f7fbc6_kd093d7bc: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_FieldType_82f7fbc6_kea87e3b9: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_OnDelete_bfabd859_ka2af86b2: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_OnDelete_bfabd859_kedbf8dc4: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_OperationSettin_d76f5ae6_k5075ca79: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_OperationSettin_d76f5ae6_k92d0e3e5: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_Scope_465ae664_k27df194d: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_Scope_465ae664_k3464b5fe: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_Scope_465ae664_k6f8dbd9a: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_SettingLevel_3fd15606_k204736d4: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_SettingLevel_3fd15606_k44c661c4: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_SettingLevel_3fd15606_k45650b75: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_SettingLevel_3fd15606_k99ea920b: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_TenantOperation_d815211b_k0437eb59: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k084e19b0: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k0ed0d240: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_kc81f3d0b: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_json_types_Value_9f8198f0_kca769f5c: std::cell::RefCell<Option<Tstrata_types_Json>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c7d9f479e4b67435e: std::cell::RefCell::new(None), __nm_t001af81b3a657f43: std::cell::RefCell::new(None), __nm_t01746a8fe66e4179: std::cell::RefCell::new(None), __nm_t0338ccf2edd70de9: std::cell::RefCell::new(None), __nm_t0340a08852340541: std::cell::RefCell::new(None), __nm_t03b80503b1c4afd5: std::cell::RefCell::new(None), __nm_t03e0e6dea84d9f7d: std::cell::RefCell::new(None), __nm_t0526086e42d4201d: std::cell::RefCell::new(None), __nm_t0590ff7093d5b459: std::cell::RefCell::new(None), __nm_t080f9789a9034727: std::cell::RefCell::new(None), __nm_t08e5c3d3622e9594: std::cell::RefCell::new(None), __nm_t08f0939b59186bba: std::cell::RefCell::new(None), __nm_t091fd52a74634f64: std::cell::RefCell::new(None), __nm_t0d01a1b4cbbdecdd: std::cell::RefCell::new(None), __nm_t0e1630e583b57e14: std::cell::RefCell::new(None), __nm_t1040e350f8141b2e: std::cell::RefCell::new(None), __nm_t10f289352a1878f2: std::cell::RefCell::new(None), __nm_t11fc1983d208ffd8: std::cell::RefCell::new(None), __nm_t135da9184abdfef6: std::cell::RefCell::new(None), __nm_t14c13dfbcbfa7adb: std::cell::RefCell::new(None), __nm_t1549c834499d70a6: std::cell::RefCell::new(None), __nm_t156360b03a87c988: std::cell::RefCell::new(None), __nm_t169484e7e3ea799a: std::cell::RefCell::new(None), __nm_t16d223885a767d6b: std::cell::RefCell::new(None), __nm_t173ddcf35cb29f72: std::cell::RefCell::new(None), __nm_t1882befd40aa4ef6: std::cell::RefCell::new(None), __nm_t19a8ac2a85bdac0e: std::cell::RefCell::new(None), __nm_t1a4952782e69c3dc: std::cell::RefCell::new(None), __nm_t1cbe2c3134e0ac8e: std::cell::RefCell::new(None), __nm_t214fb570cff5d0e6: std::cell::RefCell::new(None), __nm_t2200ad70f62629a5: std::cell::RefCell::new(None), __nm_t2251846ea946e2a7: std::cell::RefCell::new(None), __nm_t2553fbc59d76041a: std::cell::RefCell::new(None), __nm_t25683201573473c5: std::cell::RefCell::new(None), __nm_t25f64849792edc65: std::cell::RefCell::new(None), __nm_t26b4f4068c15591b: std::cell::RefCell::new(None), __nm_t28dc32f0d683527c: std::cell::RefCell::new(None), __nm_t2925b20db680e334: std::cell::RefCell::new(None), __nm_t2a76eab95a78aef3: std::cell::RefCell::new(None), __nm_t2b35ccd7d3c3344e: std::cell::RefCell::new(None), __nm_t2b56ebfb59891868: std::cell::RefCell::new(None), __nm_t3046589f5fc2e544: std::cell::RefCell::new(None), __nm_t33432f7d5c94950b: std::cell::RefCell::new(None), __nm_t34cf85d360ae5d95: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t37c98e74c8b04643: std::cell::RefCell::new(None), __nm_t37e236fe44b47346: std::cell::RefCell::new(None), __nm_t38241d00840bffb6: std::cell::RefCell::new(None), __nm_t3a08a715c3de003a: std::cell::RefCell::new(None), __nm_t3aa5b753ed597178: std::cell::RefCell::new(None), __nm_t3de53c0c9ec093fd: std::cell::RefCell::new(None), __nm_t3f7e4ecaad55dada: std::cell::RefCell::new(None), __nm_t40d1b3910bcdf89f: std::cell::RefCell::new(None), __nm_t420657732f745dff: std::cell::RefCell::new(None), __nm_t42b3061fa73bec6b: std::cell::RefCell::new(None), __nm_t431f77e4d2b517de: std::cell::RefCell::new(None), __nm_t446930593e60b237: std::cell::RefCell::new(None), __nm_t4598f97d3fb2b494: std::cell::RefCell::new(None), __nm_t487ebcd2262690c3: std::cell::RefCell::new(None), __nm_t4de8e3d13e892d95: std::cell::RefCell::new(None), __nm_t4e1222ce78131bd2: std::cell::RefCell::new(None), __nm_t4e8cd1d8a0ce97a0: std::cell::RefCell::new(None), __nm_t4e8f64f6a5c04396: std::cell::RefCell::new(None), __nm_t4f10748be5a84850: std::cell::RefCell::new(None), __nm_t4fedd35a5b9918c4: std::cell::RefCell::new(None), __nm_t503faa506be0681e: std::cell::RefCell::new(None), __nm_t50ec56d6ec69ddbb: std::cell::RefCell::new(None), __nm_t5183519a1d341112: std::cell::RefCell::new(None), __nm_t52e0a0cdbf660560: std::cell::RefCell::new(None), __nm_t57595963b7e36b7f: std::cell::RefCell::new(None), __nm_t57ec61f02b1c17d0: std::cell::RefCell::new(None), __nm_t58711169396ded5c: std::cell::RefCell::new(None), __nm_t58ee0049eca94dd0: std::cell::RefCell::new(None), __nm_t59c03de15b88ceac: std::cell::RefCell::new(None), __nm_t5a7fabf7feff0fcb: std::cell::RefCell::new(None), __nm_t5abcc2f43b5de8f2: std::cell::RefCell::new(None), __nm_t5c077be5ffeb3b1d: std::cell::RefCell::new(None), __nm_t5c2699dfcb53362e: std::cell::RefCell::new(None), __nm_t5d21cebdbe23a6c0: std::cell::RefCell::new(None), __nm_t5e8dab58c082b3c4: std::cell::RefCell::new(None), __nm_t604a7d77e9238547: std::cell::RefCell::new(None), __nm_t60d1894dc9202e65: std::cell::RefCell::new(None), __nm_t61f4dc1201c5bf6a: std::cell::RefCell::new(None), __nm_t6430f730a91e5fe3: std::cell::RefCell::new(None), __nm_t643766b5ba88e84a: std::cell::RefCell::new(None), __nm_t646173217113f18f: std::cell::RefCell::new(None), __nm_t6770e3b2411c4af5: std::cell::RefCell::new(None), __nm_t68d049c2856df2aa: std::cell::RefCell::new(None), __nm_t68f90235461906e8: std::cell::RefCell::new(None), __nm_t6c91b188a44cb443: std::cell::RefCell::new(None), __nm_t6ddbb70841566b0d: std::cell::RefCell::new(None), __nm_t6eeef4ae5635575a: std::cell::RefCell::new(None), __nm_t7166e464bbaf83a1: std::cell::RefCell::new(None), __nm_t717fa1754842f007: std::cell::RefCell::new(None), __nm_t7225f16dee8761bd: std::cell::RefCell::new(None), __nm_t7256a324819e89af: std::cell::RefCell::new(None), __nm_t7377f77db2032719: std::cell::RefCell::new(None), __nm_t7482a9b637f8143b: std::cell::RefCell::new(None), __nm_t7513a9f035c9289e: std::cell::RefCell::new(None), __nm_t75419ae57e4af79c: std::cell::RefCell::new(None), __nm_t75b150e36b0729a2: std::cell::RefCell::new(None), __nm_t7630958b9f95a915: std::cell::RefCell::new(None), __nm_t77413b11a83af426: std::cell::RefCell::new(None), __nm_t7f0e351f6e3c1c0c: std::cell::RefCell::new(None), __nm_t801f2af787b00396: std::cell::RefCell::new(None), __nm_t86c1a12869404014: std::cell::RefCell::new(None), __nm_t8728765e0fc07613: std::cell::RefCell::new(None), __nm_t876b87e14d052edf: std::cell::RefCell::new(None), __nm_t87d2bab0dfc35767: std::cell::RefCell::new(None), __nm_t87dc2d628019c203: std::cell::RefCell::new(None), __nm_t88d25c60bb2e6d8a: std::cell::RefCell::new(None), __nm_t8940d59a41082502: std::cell::RefCell::new(None), __nm_t8ad371f774f48754: std::cell::RefCell::new(None), __nm_t8c1c9c3abd68b438: std::cell::RefCell::new(None), __nm_t8c850ca287b1e8aa: std::cell::RefCell::new(None), __nm_t8d671446ca39de9a: std::cell::RefCell::new(None), __nm_t8dff35bfa74037b4: std::cell::RefCell::new(None), __nm_t9057c1c0c6ded711: std::cell::RefCell::new(None), __nm_t9314295f797c7411: std::cell::RefCell::new(None), __nm_t96f2c46d1f2c20ba: std::cell::RefCell::new(None), __nm_t991a18b1bd070677: std::cell::RefCell::new(None), __nm_t9ae8178eff6624b1: std::cell::RefCell::new(None), __nm_t9b6ac04f29023247: std::cell::RefCell::new(None), __nm_t9b6f773ca321876b: std::cell::RefCell::new(None), __nm_t9c754a9078ba8bb2: std::cell::RefCell::new(None), __nm_t9d6eb6de8daf7bb7: std::cell::RefCell::new(None), __nm_t9db92e3c9dbd3abf: std::cell::RefCell::new(None), __nm_t9fa1d5441754496e: std::cell::RefCell::new(None), __nm_ta02df7ce22c87510: std::cell::RefCell::new(None), __nm_ta05565158d094e21: std::cell::RefCell::new(None), __nm_ta50ddc87433ae1e0: std::cell::RefCell::new(None), __nm_ta7227bd9ff236664: std::cell::RefCell::new(None), __nm_ta77362d9babd5416: std::cell::RefCell::new(None), __nm_ta79dc0c08fc9336b: std::cell::RefCell::new(None), __nm_ta7ff9e33a42c83fe: std::cell::RefCell::new(None), __nm_ta97fd0b85ba3012b: std::cell::RefCell::new(None), __nm_tab17506d42480957: std::cell::RefCell::new(None), __nm_tac178670fcae3b59: std::cell::RefCell::new(None), __nm_tacf0b59b6e907f81: std::cell::RefCell::new(None), __nm_taf4a29d5d106353b: std::cell::RefCell::new(None), __nm_tb0417792d5cd6243: std::cell::RefCell::new(None), __nm_tb1535ee18e138d45: std::cell::RefCell::new(None), __nm_tb24a5876733d2e89: std::cell::RefCell::new(None), __nm_tb3567205c278791d: std::cell::RefCell::new(None), __nm_tb4fa2cc3b3605c12: std::cell::RefCell::new(None), __nm_tb50677fbd50024e7: std::cell::RefCell::new(None), __nm_tb53111bab9468bfa: std::cell::RefCell::new(None), __nm_tb6de26b1bbd9d889: std::cell::RefCell::new(None), __nm_tb6e10fcb77c8a0dd: std::cell::RefCell::new(None), __nm_tb74ae04d17863114: std::cell::RefCell::new(None), __nm_tb85598ec2d5aab49: std::cell::RefCell::new(None), __nm_tb8b6bfd950a9332a: std::cell::RefCell::new(None), __nm_tb989f5560d5baffb: std::cell::RefCell::new(None), __nm_tb9fb68997c2c8957: std::cell::RefCell::new(None), __nm_tbb62958956466a33: std::cell::RefCell::new(None), __nm_tbbe8ee70f08b6456: std::cell::RefCell::new(None), __nm_tbc12133b4738341a: std::cell::RefCell::new(None), __nm_tbc88312ff8400cb2: std::cell::RefCell::new(None), __nm_tbccf9675ddb4e96c: std::cell::RefCell::new(None), __nm_tbdce5aac0ea2fb71: std::cell::RefCell::new(None), __nm_tbe051deeedb51398: std::cell::RefCell::new(None), __nm_tbe4726d146b7db93: std::cell::RefCell::new(None), __nm_tc3c9c903baa32010: std::cell::RefCell::new(None), __nm_tc4522a444aceff5b: std::cell::RefCell::new(None), __nm_tc53076276e0c0460: std::cell::RefCell::new(None), __nm_tc55b9816a1e765fb: std::cell::RefCell::new(None), __nm_tc6a75dc591a18b2d: std::cell::RefCell::new(None), __nm_tc8ddcef7cb151b76: std::cell::RefCell::new(None), __nm_tc8fd77ff6ea2d5c9: std::cell::RefCell::new(None), __nm_tcaa1f5a310309e13: std::cell::RefCell::new(None), __nm_tcacc9c1d1729675f: std::cell::RefCell::new(None), __nm_tcf4cbeaa8dab6a94: std::cell::RefCell::new(None), __nm_td022ee7d29a2ba41: std::cell::RefCell::new(None), __nm_td2461949191865b0: std::cell::RefCell::new(None), __nm_td57b2de3d6f6f72f: std::cell::RefCell::new(None), __nm_td581b20c7077afd4: std::cell::RefCell::new(None), __nm_td5b8b13c8b986518: std::cell::RefCell::new(None), __nm_td7e78ef9a5a89079: std::cell::RefCell::new(None), __nm_td8b446177ef228c9: std::cell::RefCell::new(None), __nm_td90bd83ef2471fff: std::cell::RefCell::new(None), __nm_tdc869f20bcff2138: std::cell::RefCell::new(None), __nm_tdd789fa5851d07e1: std::cell::RefCell::new(None), __nm_tdf174922d38a9e92: std::cell::RefCell::new(None), __nm_tdf4e4de7584d0957: std::cell::RefCell::new(None), __nm_te10431b82748102b: std::cell::RefCell::new(None), __nm_te1529fbdf4a339db: std::cell::RefCell::new(None), __nm_te2ae2233ee82a215: std::cell::RefCell::new(None), __nm_te46844dbc9d4001b: std::cell::RefCell::new(None), __nm_te4ee4efa794e6db5: std::cell::RefCell::new(None), __nm_te509cecb2c0815df: std::cell::RefCell::new(None), __nm_te56c5b30f3a368c2: std::cell::RefCell::new(None), __nm_te6d9a4ef52f0dc59: std::cell::RefCell::new(None), __nm_te7194410a1a1751e: std::cell::RefCell::new(None), __nm_te94c873738cdcd94: std::cell::RefCell::new(None), __nm_tec3df30ee95e84a0: std::cell::RefCell::new(None), __nm_tecda261f78361243: std::cell::RefCell::new(None), __nm_tedc576afefff88de: std::cell::RefCell::new(None), __nm_tee8acb5c673f209e: std::cell::RefCell::new(None), __nm_teed86dd4b021a821: std::cell::RefCell::new(None), __nm_tefcb35c41ed01ea7: std::cell::RefCell::new(None), __nm_tf04320c83da6a41c: std::cell::RefCell::new(None), __nm_tf2b2851f01e1568f: std::cell::RefCell::new(None), __nm_tf2bdf63fb26484ef: std::cell::RefCell::new(None), __nm_tf5539bf1fca7e69e: std::cell::RefCell::new(None), __nm_tf87d3f2dc54641d5: std::cell::RefCell::new(None), __nm_tf9171c0d869b49b4: std::cell::RefCell::new(None), __nm_tfa0d368552a7035f: std::cell::RefCell::new(None), __nm_tfb4ab9dc95bbb5e5: std::cell::RefCell::new(None), __nm_tfb57c70901b14bad: std::cell::RefCell::new(None), __nm_tfbca3e60162ff2b4: std::cell::RefCell::new(None), __nm_tfd91cd96bed05e24: std::cell::RefCell::new(None), __nm_tfde4253a55b7c4de: std::cell::RefCell::new(None), __nm_tfe33efb0ed6c85f4: std::cell::RefCell::new(None), k_strata_kernel_json_str_types_Record_07f4e56f_kb3c672dc: std::cell::RefCell::new(None), k_strata_kernel_json_text_9f83c7e0_k1aca4643: std::cell::RefCell::new(None), k_strata_kernel_json_types_AgentPolicy_768f4c28_k8ceb474a: std::cell::RefCell::new(None), k_strata_kernel_json_types_AgentPolicy_768f4c28_ka1df3bba: std::cell::RefCell::new(None), k_strata_kernel_json_types_AgentPolicy_768f4c28_ke629cdb1: std::cell::RefCell::new(None), k_strata_kernel_json_types_AgentPolicy_768f4c28_kfa579ba8: std::cell::RefCell::new(None), k_strata_kernel_json_types_AggregateKind_7a90d894_k090a4bf0: std::cell::RefCell::new(None), k_strata_kernel_json_types_AggregateKind_7a90d894_k5acb7246: std::cell::RefCell::new(None), k_strata_kernel_json_types_AggregateKind_7a90d894_k614fe634: std::cell::RefCell::new(None), k_strata_kernel_json_types_AggregateKind_7a90d894_k6d438007: std::cell::RefCell::new(None), k_strata_kernel_json_types_AggregateKind_7a90d894_k7fc4c5b1: std::cell::RefCell::new(None), k_strata_kernel_json_types_AggregateKind_7a90d894_kbf73edfe: std::cell::RefCell::new(None), k_strata_kernel_json_types_ArithOp_14a2a37e_k0049d59c: std::cell::RefCell::new(None), k_strata_kernel_json_types_ArithOp_14a2a37e_k3246b134: std::cell::RefCell::new(None), k_strata_kernel_json_types_ArithOp_14a2a37e_k7d274f72: std::cell::RefCell::new(None), k_strata_kernel_json_types_CmpOp_88f73682_k05f42610: std::cell::RefCell::new(None), k_strata_kernel_json_types_CmpOp_88f73682_k172ad345: std::cell::RefCell::new(None), k_strata_kernel_json_types_CmpOp_88f73682_k603071b9: std::cell::RefCell::new(None), k_strata_kernel_json_types_CmpOp_88f73682_k8f134f14: std::cell::RefCell::new(None), k_strata_kernel_json_types_CmpOp_88f73682_k9cac7619: std::cell::RefCell::new(None), k_strata_kernel_json_types_CmpOp_88f73682_kb01c8ee1: std::cell::RefCell::new(None), k_strata_kernel_json_types_DurationUnit_59f13873_k2fd02e88: std::cell::RefCell::new(None), k_strata_kernel_json_types_DurationUnit_59f13873_k38d43dd9: std::cell::RefCell::new(None), k_strata_kernel_json_types_DurationUnit_59f13873_kd5358071: std::cell::RefCell::new(None), k_strata_kernel_json_types_Expr_91450e05_k490051a6: std::cell::RefCell::new(None), k_strata_kernel_json_types_Expr_91450e05_k9a4f495c: std::cell::RefCell::new(None), k_strata_kernel_json_types_Expr_91450e05_ke5ed4614: std::cell::RefCell::new(None), k_strata_kernel_json_types_FieldType_82f7fbc6_k19a89af5: std::cell::RefCell::new(None), k_strata_kernel_json_types_FieldType_82f7fbc6_k354e75d8: std::cell::RefCell::new(None), k_strata_kernel_json_types_FieldType_82f7fbc6_kcb056b11: std::cell::RefCell::new(None), k_strata_kernel_json_types_FieldType_82f7fbc6_kd093d7bc: std::cell::RefCell::new(None), k_strata_kernel_json_types_FieldType_82f7fbc6_kea87e3b9: std::cell::RefCell::new(None), k_strata_kernel_json_types_OnDelete_bfabd859_ka2af86b2: std::cell::RefCell::new(None), k_strata_kernel_json_types_OnDelete_bfabd859_kedbf8dc4: std::cell::RefCell::new(None), k_strata_kernel_json_types_OperationSettin_d76f5ae6_k5075ca79: std::cell::RefCell::new(None), k_strata_kernel_json_types_OperationSettin_d76f5ae6_k92d0e3e5: std::cell::RefCell::new(None), k_strata_kernel_json_types_Scope_465ae664_k27df194d: std::cell::RefCell::new(None), k_strata_kernel_json_types_Scope_465ae664_k3464b5fe: std::cell::RefCell::new(None), k_strata_kernel_json_types_Scope_465ae664_k6f8dbd9a: std::cell::RefCell::new(None), k_strata_kernel_json_types_SettingLevel_3fd15606_k204736d4: std::cell::RefCell::new(None), k_strata_kernel_json_types_SettingLevel_3fd15606_k44c661c4: std::cell::RefCell::new(None), k_strata_kernel_json_types_SettingLevel_3fd15606_k45650b75: std::cell::RefCell::new(None), k_strata_kernel_json_types_SettingLevel_3fd15606_k99ea920b: std::cell::RefCell::new(None), k_strata_kernel_json_types_TenantOperation_d815211b_k0437eb59: std::cell::RefCell::new(None), k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k084e19b0: std::cell::RefCell::new(None), k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k0ed0d240: std::cell::RefCell::new(None), k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_kc81f3d0b: std::cell::RefCell::new(None), k_strata_kernel_json_types_Value_9f8198f0_kca769f5c: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c7d9f479e4b67435e() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.__nm_c7d9f479e4b67435e, || Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) })) }
#[inline]
fn __nm_t001af81b3a657f43() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t001af81b3a657f43, || Arc::new(String::from("file")))) }
#[inline]
fn __nm_t01746a8fe66e4179() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t01746a8fe66e4179, || Arc::new(String::from("update")))) }
#[inline]
fn __nm_t0338ccf2edd70de9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0338ccf2edd70de9, || Arc::new(String::from("Arith")))) }
#[inline]
fn __nm_t0340a08852340541() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0340a08852340541, || Arc::new(String::from("Var")))) }
#[inline]
fn __nm_t03b80503b1c4afd5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t03b80503b1c4afd5, || Arc::new(String::from("Param")))) }
#[inline]
fn __nm_t03e0e6dea84d9f7d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t03e0e6dea84d9f7d, || Arc::new(String::from("\"fields\":")))) }
#[inline]
fn __nm_t0526086e42d4201d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0526086e42d4201d, || Arc::new(String::from("Duration")))) }
#[inline]
fn __nm_t0590ff7093d5b459() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0590ff7093d5b459, || Arc::new(String::from("AssignTeamRole")))) }
#[inline]
fn __nm_t080f9789a9034727() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t080f9789a9034727, || Arc::new(String::from("AddTeamMember")))) }
#[inline]
fn __nm_t08e5c3d3622e9594() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t08e5c3d3622e9594, || Arc::new(String::from("subject")))) }
#[inline]
fn __nm_t08f0939b59186bba() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t08f0939b59186bba, || Arc::new(String::from("kind")))) }
#[inline]
fn __nm_t091fd52a74634f64() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t091fd52a74634f64, || Arc::new(String::from("scan_bound")))) }
#[inline]
fn __nm_t0d01a1b4cbbdecdd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0d01a1b4cbbdecdd, || Arc::new(String::from("posting")))) }
#[inline]
fn __nm_t0e1630e583b57e14() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0e1630e583b57e14, || Arc::new(String::from("identifier")))) }
#[inline]
fn __nm_t1040e350f8141b2e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1040e350f8141b2e, || Arc::new(String::from("owner")))) }
#[inline]
fn __nm_t10f289352a1878f2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t10f289352a1878f2, || Arc::new(String::from("PostLedgerTransaction")))) }
#[inline]
fn __nm_t11fc1983d208ffd8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t11fc1983d208ffd8, || Arc::new(String::from("FindRecord")))) }
#[inline]
fn __nm_t135da9184abdfef6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t135da9184abdfef6, || Arc::new(String::from("New")))) }
#[inline]
fn __nm_t14c13dfbcbfa7adb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t14c13dfbcbfa7adb, || Arc::new(String::from("format")))) }
#[inline]
fn __nm_t1549c834499d70a6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1549c834499d70a6, || Arc::new(String::from("IsEmoji")))) }
#[inline]
fn __nm_t156360b03a87c988() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t156360b03a87c988, || Arc::new(String::from("media_types")))) }
#[inline]
fn __nm_t169484e7e3ea799a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t169484e7e3ea799a, || Arc::new(String::from("UpdateRecord")))) }
#[inline]
fn __nm_t16d223885a767d6b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t16d223885a767d6b, || Arc::new(String::from("on")))) }
#[inline]
fn __nm_t173ddcf35cb29f72() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t173ddcf35cb29f72, || Arc::new(String::from("Invoker")))) }
#[inline]
fn __nm_t1882befd40aa4ef6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1882befd40aa4ef6, || Arc::new(String::from("Sub")))) }
#[inline]
fn __nm_t19a8ac2a85bdac0e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t19a8ac2a85bdac0e, || Arc::new(String::from("{\"Ref\":")))) }
#[inline]
fn __nm_t1a4952782e69c3dc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1a4952782e69c3dc, || Arc::new(String::from("RemoveTeamMember")))) }
#[inline]
fn __nm_t1cbe2c3134e0ac8e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1cbe2c3134e0ac8e, || Arc::new(String::from("[")))) }
#[inline]
fn __nm_t214fb570cff5d0e6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t214fb570cff5d0e6, || Arc::new(String::from("pool")))) }
#[inline]
fn __nm_t2200ad70f62629a5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2200ad70f62629a5, || Arc::new(String::from("Record")))) }
#[inline]
fn __nm_t2251846ea946e2a7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2251846ea946e2a7, || Arc::new(String::from("Principal")))) }
#[inline]
fn __nm_t2553fbc59d76041a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2553fbc59d76041a, || Arc::new(String::from("role")))) }
#[inline]
fn __nm_t25683201573473c5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t25683201573473c5, || Arc::new(String::from("off")))) }
#[inline]
fn __nm_t25f64849792edc65() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t25f64849792edc65, || Arc::new(String::from("average")))) }
#[inline]
fn __nm_t26b4f4068c15591b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t26b4f4068c15591b, || Arc::new(String::from("}")))) }
#[inline]
fn __nm_t28dc32f0d683527c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t28dc32f0d683527c, || Arc::new(String::from("Minutes")))) }
#[inline]
fn __nm_t2925b20db680e334() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2925b20db680e334, || Arc::new(String::from("PostLedger")))) }
#[inline]
fn __nm_t2a76eab95a78aef3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2a76eab95a78aef3, || Arc::new(String::from("read")))) }
#[inline]
fn __nm_t2b35ccd7d3c3344e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2b35ccd7d3c3344e, || Arc::new(String::from("IsNull")))) }
#[inline]
fn __nm_t2b56ebfb59891868() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2b56ebfb59891868, || Arc::new(String::from("inputs")))) }
#[inline]
fn __nm_t3046589f5fc2e544() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3046589f5fc2e544, || Arc::new(String::from("\"created_at\":")))) }
#[inline]
fn __nm_t33432f7d5c94950b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t33432f7d5c94950b, || Arc::new(String::from("Through")))) }
#[inline]
fn __nm_t34cf85d360ae5d95() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t34cf85d360ae5d95, || Arc::new(String::from("platform")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t37c98e74c8b04643() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t37c98e74c8b04643, || Arc::new(String::from("minimum")))) }
#[inline]
fn __nm_t37e236fe44b47346() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t37e236fe44b47346, || Arc::new(String::from("{\"Str\":")))) }
#[inline]
fn __nm_t38241d00840bffb6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t38241d00840bffb6, || Arc::new(String::from("HasRole")))) }
#[inline]
fn __nm_t3a08a715c3de003a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3a08a715c3de003a, || Arc::new(String::from("both")))) }
#[inline]
fn __nm_t3aa5b753ed597178() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3aa5b753ed597178, || Arc::new(String::from("bucket")))) }
#[inline]
fn __nm_t3de53c0c9ec093fd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3de53c0c9ec093fd, || Arc::new(String::from("conditions")))) }
#[inline]
fn __nm_t3f7e4ecaad55dada() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3f7e4ecaad55dada, || Arc::new(String::from("label")))) }
#[inline]
fn __nm_t40d1b3910bcdf89f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t40d1b3910bcdf89f, || Arc::new(String::from("date-of-birth")))) }
#[inline]
fn __nm_t420657732f745dff() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t420657732f745dff, || Arc::new(String::from("Not")))) }
#[inline]
fn __nm_t42b3061fa73bec6b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t42b3061fa73bec6b, || Arc::new(String::from("financial")))) }
#[inline]
fn __nm_t431f77e4d2b517de() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t431f77e4d2b517de, || Arc::new(String::from("Null")))) }
#[inline]
fn __nm_t446930593e60b237() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t446930593e60b237, || Arc::new(String::from("List")))) }
#[inline]
fn __nm_t4598f97d3fb2b494() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4598f97d3fb2b494, || Arc::new(String::from("group_by")))) }
#[inline]
fn __nm_t487ebcd2262690c3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t487ebcd2262690c3, || Arc::new(String::from("RevokeRole")))) }
#[inline]
fn __nm_t4de8e3d13e892d95() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4de8e3d13e892d95, || Arc::new(String::from("steps")))) }
#[inline]
fn __nm_t4e1222ce78131bd2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4e1222ce78131bd2, || Arc::new(String::from("SetNull")))) }
#[inline]
fn __nm_t4e8cd1d8a0ce97a0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4e8cd1d8a0ce97a0, || Arc::new(String::from("Now")))) }
#[inline]
fn __nm_t4e8f64f6a5c04396() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4e8f64f6a5c04396, || Arc::new(String::from("self_action")))) }
#[inline]
fn __nm_t4f10748be5a84850() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4f10748be5a84850, || Arc::new(String::from("RevokeTeamRole")))) }
#[inline]
fn __nm_t4fedd35a5b9918c4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4fedd35a5b9918c4, || Arc::new(String::from("object")))) }
#[inline]
fn __nm_t503faa506be0681e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t503faa506be0681e, || Arc::new(String::from("renditions")))) }
#[inline]
fn __nm_t50ec56d6ec69ddbb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t50ec56d6ec69ddbb, || Arc::new(String::from("ReverseLedgerTransaction")))) }
#[inline]
fn __nm_t5183519a1d341112() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5183519a1d341112, || Arc::new(String::from("\"id\":")))) }
#[inline]
fn __nm_t52e0a0cdbf660560() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t52e0a0cdbf660560, || Arc::new(String::from("binding")))) }
#[inline]
fn __nm_t57595963b7e36b7f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t57595963b7e36b7f, || Arc::new(String::from("Time")))) }
#[inline]
fn __nm_t57ec61f02b1c17d0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t57ec61f02b1c17d0, || Arc::new(String::from("Eq")))) }
#[inline]
fn __nm_t58711169396ded5c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t58711169396ded5c, || Arc::new(String::from("maintained")))) }
#[inline]
fn __nm_t58ee0049eca94dd0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t58ee0049eca94dd0, || Arc::new(String::from("fan_out")))) }
#[inline]
fn __nm_t59c03de15b88ceac() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t59c03de15b88ceac, || Arc::new(String::from("location")))) }
#[inline]
fn __nm_t5a7fabf7feff0fcb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5a7fabf7feff0fcb, || Arc::new(String::from("matched")))) }
#[inline]
fn __nm_t5abcc2f43b5de8f2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5abcc2f43b5de8f2, || Arc::new(String::from("{\"Time\":")))) }
#[inline]
fn __nm_t5c077be5ffeb3b1d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5c077be5ffeb3b1d, || Arc::new(String::from("Lt")))) }
#[inline]
fn __nm_t5c2699dfcb53362e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5c2699dfcb53362e, || Arc::new(String::from("descending")))) }
#[inline]
fn __nm_t5d21cebdbe23a6c0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5d21cebdbe23a6c0, || Arc::new(String::from("offset_minutes")))) }
#[inline]
fn __nm_t5e8dab58c082b3c4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5e8dab58c082b3c4, || Arc::new(String::from("sum")))) }
#[inline]
fn __nm_t604a7d77e9238547() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t604a7d77e9238547, || Arc::new(String::from("true")))) }
#[inline]
fn __nm_t60d1894dc9202e65() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t60d1894dc9202e65, || Arc::new(String::from("other")))) }
#[inline]
fn __nm_t61f4dc1201c5bf6a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t61f4dc1201c5bf6a, || Arc::new(String::from("closed")))) }
#[inline]
fn __nm_t6430f730a91e5fe3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6430f730a91e5fe3, || Arc::new(String::from("team")))) }
#[inline]
fn __nm_t643766b5ba88e84a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t643766b5ba88e84a, || Arc::new(String::from("AncestorOf")))) }
#[inline]
fn __nm_t646173217113f18f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t646173217113f18f, || Arc::new(String::from("reason")))) }
#[inline]
fn __nm_t6770e3b2411c4af5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6770e3b2411c4af5, || Arc::new(String::from("Le")))) }
#[inline]
fn __nm_t68d049c2856df2aa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t68d049c2856df2aa, || Arc::new(String::from("digest")))) }
#[inline]
fn __nm_t68f90235461906e8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t68f90235461906e8, || Arc::new(String::from("deny")))) }
#[inline]
fn __nm_t6c91b188a44cb443() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6c91b188a44cb443, || Arc::new(String::from("In")))) }
#[inline]
fn __nm_t6ddbb70841566b0d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6ddbb70841566b0d, || Arc::new(String::from("n")))) }
#[inline]
fn __nm_t6eeef4ae5635575a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6eeef4ae5635575a, || Arc::new(String::from("error")))) }
#[inline]
fn __nm_t7166e464bbaf83a1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7166e464bbaf83a1, || Arc::new(String::from("inbox")))) }
#[inline]
fn __nm_t717fa1754842f007() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t717fa1754842f007, || Arc::new(String::from("\"created_by\":")))) }
#[inline]
fn __nm_t7225f16dee8761bd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7225f16dee8761bd, || Arc::new(String::from("on_delete")))) }
#[inline]
fn __nm_t7256a324819e89af() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7256a324819e89af, || Arc::new(String::from("Contains")))) }
#[inline]
fn __nm_t7377f77db2032719() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7377f77db2032719, || Arc::new(String::from("predicate")))) }
#[inline]
fn __nm_t7482a9b637f8143b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7482a9b637f8143b, || Arc::new(String::from("Hours")))) }
#[inline]
fn __nm_t7513a9f035c9289e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7513a9f035c9289e, || Arc::new(String::from("Ne")))) }
#[inline]
fn __nm_t75419ae57e4af79c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t75419ae57e4af79c, || Arc::new(String::from("scope")))) }
#[inline]
fn __nm_t75b150e36b0729a2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t75b150e36b0729a2, || Arc::new(String::from("test")))) }
#[inline]
fn __nm_t7630958b9f95a915() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7630958b9f95a915, || Arc::new(String::from("Condition")))) }
#[inline]
fn __nm_t77413b11a83af426() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t77413b11a83af426, || Arc::new(String::from("null")))) }
#[inline]
fn __nm_t7f0e351f6e3c1c0c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7f0e351f6e3c1c0c, || Arc::new(String::from("mail")))) }
#[inline]
fn __nm_t801f2af787b00396() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t801f2af787b00396, || Arc::new(String::from("Mul")))) }
#[inline]
fn __nm_t86c1a12869404014() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t86c1a12869404014, || Arc::new(String::from("{\"Int\":")))) }
#[inline]
fn __nm_t8728765e0fc07613() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8728765e0fc07613, || Arc::new(String::from("invitation")))) }
#[inline]
fn __nm_t876b87e14d052edf() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t876b87e14d052edf, || Arc::new(String::from("week_start")))) }
#[inline]
fn __nm_t87d2bab0dfc35767() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t87d2bab0dfc35767, || Arc::new(String::from("And")))) }
#[inline]
fn __nm_t87dc2d628019c203() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t87dc2d628019c203, || Arc::new(String::from("Days")))) }
#[inline]
fn __nm_t88d25c60bb2e6d8a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t88d25c60bb2e6d8a, || Arc::new(String::from("CreateInvitation")))) }
#[inline]
fn __nm_t8940d59a41082502() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8940d59a41082502, || Arc::new(String::from("signed_in")))) }
#[inline]
fn __nm_t8ad371f774f48754() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8ad371f774f48754, || Arc::new(String::from("audience")))) }
#[inline]
fn __nm_t8c1c9c3abd68b438() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8c1c9c3abd68b438, || Arc::new(String::from("Add")))) }
#[inline]
fn __nm_t8c850ca287b1e8aa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8c850ca287b1e8aa, || Arc::new(String::from("MsBetween")))) }
#[inline]
fn __nm_t8d671446ca39de9a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8d671446ca39de9a, || Arc::new(String::from("members")))) }
#[inline]
fn __nm_t8dff35bfa74037b4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8dff35bfa74037b4, || Arc::new(String::from("address")))) }
#[inline]
fn __nm_t9057c1c0c6ded711() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9057c1c0c6ded711, || Arc::new(String::from("month")))) }
#[inline]
fn __nm_t9314295f797c7411() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9314295f797c7411, || Arc::new(String::from("field")))) }
#[inline]
fn __nm_t96f2c46d1f2c20ba() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t96f2c46d1f2c20ba, || Arc::new(String::from("operation")))) }
#[inline]
fn __nm_t991a18b1bd070677() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t991a18b1bd070677, || Arc::new(String::from("count")))) }
#[inline]
fn __nm_t9ae8178eff6624b1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9ae8178eff6624b1, || Arc::new(String::from("open")))) }
#[inline]
fn __nm_t9b6ac04f29023247() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9b6ac04f29023247, || Arc::new(String::from("Graphemes")))) }
#[inline]
fn __nm_t9b6f773ca321876b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9b6f773ca321876b, || Arc::new(String::from("\"Null\"")))) }
#[inline]
fn __nm_t9c754a9078ba8bb2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9c754a9078ba8bb2, || Arc::new(String::from("level")))) }
#[inline]
fn __nm_t9d6eb6de8daf7bb7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9d6eb6de8daf7bb7, || Arc::new(String::from("day")))) }
#[inline]
fn __nm_t9db92e3c9dbd3abf() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9db92e3c9dbd3abf, || Arc::new(String::from("Len")))) }
#[inline]
fn __nm_t9fa1d5441754496e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9fa1d5441754496e, || Arc::new(String::from("Ref")))) }
#[inline]
fn __nm_ta02df7ce22c87510() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta02df7ce22c87510, || Arc::new(String::from("invokers")))) }
#[inline]
fn __nm_ta05565158d094e21() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta05565158d094e21, || Arc::new(String::from("WriteSetting")))) }
#[inline]
fn __nm_ta50ddc87433ae1e0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta50ddc87433ae1e0, || Arc::new(String::from("ty")))) }
#[inline]
fn __nm_ta7227bd9ff236664() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta7227bd9ff236664, || Arc::new(String::from("phone-number")))) }
#[inline]
fn __nm_ta77362d9babd5416() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta77362d9babd5416, || Arc::new(String::from("Ge")))) }
#[inline]
fn __nm_ta79dc0c08fc9336b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta79dc0c08fc9336b, || Arc::new(String::from("record")))) }
#[inline]
fn __nm_ta7ff9e33a42c83fe() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta7ff9e33a42c83fe, || Arc::new(String::from("free-text")))) }
#[inline]
fn __nm_ta97fd0b85ba3012b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta97fd0b85ba3012b, || Arc::new(String::from("create")))) }
#[inline]
fn __nm_tab17506d42480957() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tab17506d42480957, || Arc::new(String::from("postal-address")))) }
#[inline]
fn __nm_tac178670fcae3b59() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tac178670fcae3b59, || Arc::new(String::from("week")))) }
#[inline]
fn __nm_tacf0b59b6e907f81() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tacf0b59b6e907f81, || Arc::new(String::from("person")))) }
#[inline]
fn __nm_taf4a29d5d106353b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_taf4a29d5d106353b, || Arc::new(String::from("width")))) }
#[inline]
fn __nm_tb0417792d5cd6243() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb0417792d5cd6243, || Arc::new(String::from("daily")))) }
#[inline]
fn __nm_tb1535ee18e138d45() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb1535ee18e138d45, || Arc::new(String::from("message")))) }
#[inline]
fn __nm_tb24a5876733d2e89() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb24a5876733d2e89, || Arc::new(String::from("value")))) }
#[inline]
fn __nm_tb3567205c278791d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb3567205c278791d, || Arc::new(String::from("name")))) }
#[inline]
fn __nm_tb4fa2cc3b3605c12() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb4fa2cc3b3605c12, || Arc::new(String::from("false")))) }
#[inline]
fn __nm_tb50677fbd50024e7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb50677fbd50024e7, || Arc::new(String::from("weekly")))) }
#[inline]
fn __nm_tb53111bab9468bfa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb53111bab9468bfa, || Arc::new(String::from("File")))) }
#[inline]
fn __nm_tb6de26b1bbd9d889() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb6de26b1bbd9d889, || Arc::new(String::from("]")))) }
#[inline]
fn __nm_tb6e10fcb77c8a0dd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb6e10fcb77c8a0dd, || Arc::new(String::from("maximum")))) }
#[inline]
fn __nm_tb74ae04d17863114() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb74ae04d17863114, || Arc::new(String::from("Int")))) }
#[inline]
fn __nm_tb85598ec2d5aab49() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb85598ec2d5aab49, || Arc::new(String::from("\"version\":")))) }
#[inline]
fn __nm_tb8b6bfd950a9332a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb8b6bfd950a9332a, || Arc::new(String::from("Branch")))) }
#[inline]
fn __nm_tb989f5560d5baffb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb989f5560d5baffb, || Arc::new(String::from("InvokeOperation")))) }
#[inline]
fn __nm_tb9fb68997c2c8957() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb9fb68997c2c8957, || Arc::new(String::from("email-address")))) }
#[inline]
fn __nm_tbb62958956466a33() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbb62958956466a33, || Arc::new(String::from("max_bytes")))) }
#[inline]
fn __nm_tbbe8ee70f08b6456() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbbe8ee70f08b6456, || Arc::new(String::from("Pool")))) }
#[inline]
fn __nm_tbc12133b4738341a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbc12133b4738341a, || Arc::new(String::from("delete")))) }
#[inline]
fn __nm_tbc88312ff8400cb2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbc88312ff8400cb2, || Arc::new(String::from("amount")))) }
#[inline]
fn __nm_tbccf9675ddb4e96c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbccf9675ddb4e96c, || Arc::new(String::from("required")))) }
#[inline]
fn __nm_tbdce5aac0ea2fb71() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbdce5aac0ea2fb71, || Arc::new(String::from("ReverseLedger")))) }
#[inline]
fn __nm_tbe051deeedb51398() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbe051deeedb51398, || Arc::new(String::from("tenant")))) }
#[inline]
fn __nm_tbe4726d146b7db93() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbe4726d146b7db93, || Arc::new(String::from("least-first")))) }
#[inline]
fn __nm_tc3c9c903baa32010() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc3c9c903baa32010, || Arc::new(String::from("hour")))) }
#[inline]
fn __nm_tc4522a444aceff5b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc4522a444aceff5b, || Arc::new(String::from("reference")))) }
#[inline]
fn __nm_tc53076276e0c0460() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc53076276e0c0460, || Arc::new(String::from("principal")))) }
#[inline]
fn __nm_tc55b9816a1e765fb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc55b9816a1e765fb, || Arc::new(String::from("\"object\":")))) }
#[inline]
fn __nm_tc6a75dc591a18b2d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc6a75dc591a18b2d, || Arc::new(String::from("{\"List\":")))) }
#[inline]
fn __nm_tc8ddcef7cb151b76() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc8ddcef7cb151b76, || Arc::new(String::from("special-category")))) }
#[inline]
fn __nm_tc8fd77ff6ea2d5c9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc8fd77ff6ea2d5c9, || Arc::new(String::from("IsSlug")))) }
#[inline]
fn __nm_tcaa1f5a310309e13() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcaa1f5a310309e13, || Arc::new(String::from("Found")))) }
#[inline]
fn __nm_tcacc9c1d1729675f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcacc9c1d1729675f, || Arc::new(String::from("approval")))) }
#[inline]
fn __nm_tcf4cbeaa8dab6a94() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcf4cbeaa8dab6a94, || Arc::new(String::from("promotional")))) }
#[inline]
fn __nm_td022ee7d29a2ba41() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td022ee7d29a2ba41, || Arc::new(String::from("group_by_second")))) }
#[inline]
fn __nm_td2461949191865b0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td2461949191865b0, || Arc::new(String::from("Old")))) }
#[inline]
fn __nm_td57b2de3d6f6f72f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td57b2de3d6f6f72f, || Arc::new(String::from("Lit")))) }
#[inline]
fn __nm_td581b20c7077afd4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td581b20c7077afd4, || Arc::new(String::from("{\"Bool\":")))) }
#[inline]
fn __nm_td5b8b13c8b986518() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td5b8b13c8b986518, || Arc::new(String::from("AssignRole")))) }
#[inline]
fn __nm_td7e78ef9a5a89079() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td7e78ef9a5a89079, || Arc::new(String::from("{")))) }
#[inline]
fn __nm_td8b446177ef228c9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td8b446177ef228c9, || Arc::new(String::from("idempotency_key")))) }
#[inline]
fn __nm_td90bd83ef2471fff() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td90bd83ef2471fff, || Arc::new(String::from("setting")))) }
#[inline]
fn __nm_tdc869f20bcff2138() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdc869f20bcff2138, || Arc::new(String::from("preview")))) }
#[inline]
fn __nm_tdd789fa5851d07e1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdd789fa5851d07e1, || Arc::new(String::from("Text")))) }
#[inline]
fn __nm_tdf174922d38a9e92() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdf174922d38a9e92, || Arc::new(String::from("unit")))) }
#[inline]
fn __nm_tdf4e4de7584d0957() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdf4e4de7584d0957, || Arc::new(String::from("StartsWith")))) }
#[inline]
fn __nm_te10431b82748102b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te10431b82748102b, || Arc::new(String::from("top")))) }
#[inline]
fn __nm_te1529fbdf4a339db() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te1529fbdf4a339db, || Arc::new(String::from("greatest-first")))) }
#[inline]
fn __nm_te2ae2233ee82a215() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te2ae2233ee82a215, || Arc::new(String::from("transaction")))) }
#[inline]
fn __nm_te46844dbc9d4001b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te46844dbc9d4001b, || Arc::new(String::from("expected_revision")))) }
#[inline]
fn __nm_te4ee4efa794e6db5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te4ee4efa794e6db5, || Arc::new(String::from("unmatched")))) }
#[inline]
fn __nm_te509cecb2c0815df() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te509cecb2c0815df, || Arc::new(String::from("direct")))) }
#[inline]
fn __nm_te56c5b30f3a368c2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te56c5b30f3a368c2, || Arc::new(String::from("Or")))) }
#[inline]
fn __nm_te6d9a4ef52f0dc59() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te6d9a4ef52f0dc59, || Arc::new(String::from("legs")))) }
#[inline]
fn __nm_te7194410a1a1751e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te7194410a1a1751e, || Arc::new(String::from("Language")))) }
#[inline]
fn __nm_te94c873738cdcd94() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te94c873738cdcd94, || Arc::new(String::from("DeleteRecord")))) }
#[inline]
fn __nm_tec3df30ee95e84a0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tec3df30ee95e84a0, || Arc::new(String::from("Bool")))) }
#[inline]
fn __nm_tecda261f78361243() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tecda261f78361243, || Arc::new(String::from("Cmp")))) }
#[inline]
fn __nm_tedc576afefff88de() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tedc576afefff88de, || Arc::new(String::from("agent_policy")))) }
#[inline]
fn __nm_tee8acb5c673f209e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tee8acb5c673f209e, || Arc::new(String::from("Str")))) }
#[inline]
fn __nm_teed86dd4b021a821() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_teed86dd4b021a821, || Arc::new(String::from("Lower")))) }
#[inline]
fn __nm_tefcb35c41ed01ea7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tefcb35c41ed01ea7, || Arc::new(String::from("target")))) }
#[inline]
fn __nm_tf04320c83da6a41c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf04320c83da6a41c, || Arc::new(String::from("height")))) }
#[inline]
fn __nm_tf2b2851f01e1568f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf2b2851f01e1568f, || Arc::new(String::from("Restrict")))) }
#[inline]
fn __nm_tf2bdf63fb26484ef() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf2bdf63fb26484ef, || Arc::new(String::from("\"updated_at\":")))) }
#[inline]
fn __nm_tf5539bf1fca7e69e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf5539bf1fca7e69e, || Arc::new(String::from("transactional")))) }
#[inline]
fn __nm_tf87d3f2dc54641d5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf87d3f2dc54641d5, || Arc::new(String::from("Gt")))) }
#[inline]
fn __nm_tf9171c0d869b49b4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf9171c0d869b49b4, || Arc::new(String::from("CreateRecord")))) }
#[inline]
fn __nm_tfa0d368552a7035f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfa0d368552a7035f, || Arc::new(String::from("roles")))) }
#[inline]
fn __nm_tfb4ab9dc95bbb5e5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfb4ab9dc95bbb5e5, || Arc::new(String::from("expr")))) }
#[inline]
fn __nm_tfb57c70901b14bad() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfb57c70901b14bad, || Arc::new(String::from("fields")))) }
#[inline]
fn __nm_tfbca3e60162ff2b4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfbca3e60162ff2b4, || Arc::new(String::from("Concat")))) }
#[inline]
fn __nm_tfd91cd96bed05e24() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfd91cd96bed05e24, || Arc::new(String::from("input")))) }
#[inline]
fn __nm_tfde4253a55b7c4de() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfde4253a55b7c4de, || Arc::new(String::from("id")))) }
#[inline]
fn __nm_tfe33efb0ed6c85f4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfe33efb0ed6c85f4, || Arc::new(String::from("If")))) }

