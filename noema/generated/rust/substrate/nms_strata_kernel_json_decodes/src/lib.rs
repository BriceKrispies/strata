#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_array::*;
use nms_std_char_cyc_1::*;
use nms_std_cmp::*;
use nms_std_eq::*;
use nms_std_set::*;
use nms_std_utf8::*;
use nms_strata_kernel_model::*;
use nms_strata_types_1::*;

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

struct __nm_Ks {
__nm_t001af81b3a657f43: std::cell::RefCell<Option<Arc<String>>>,
__nm_t01746a8fe66e4179: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0e1630e583b57e14: std::cell::RefCell<Option<Arc<String>>>,
__nm_t16d223885a767d6b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t25683201573473c5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t25f64849792edc65: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2a76eab95a78aef3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t37c98e74c8b04643: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3a08a715c3de003a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t40d1b3910bcdf89f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t42b3061fa73bec6b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t59c03de15b88ceac: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5e8dab58c082b3c4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t60d1894dc9202e65: std::cell::RefCell<Option<Arc<String>>>,
__nm_t61f4dc1201c5bf6a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t68d049c2856df2aa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7166e464bbaf83a1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7f0e351f6e3c1c0c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9057c1c0c6ded711: std::cell::RefCell<Option<Arc<String>>>,
__nm_t991a18b1bd070677: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9ae8178eff6624b1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9d6eb6de8daf7bb7: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta7227bd9ff236664: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta7ff9e33a42c83fe: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta97fd0b85ba3012b: std::cell::RefCell<Option<Arc<String>>>,
__nm_tab17506d42480957: std::cell::RefCell<Option<Arc<String>>>,
__nm_tac178670fcae3b59: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb0417792d5cd6243: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb3567205c278791d: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb50677fbd50024e7: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb6e10fcb77c8a0dd: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb9fb68997c2c8957: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbc12133b4738341a: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbccf9675ddb4e96c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbe4726d146b7db93: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc3c9c903baa32010: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc8ddcef7cb151b76: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcf4cbeaa8dab6a94: std::cell::RefCell<Option<Arc<String>>>,
__nm_te10431b82748102b: std::cell::RefCell<Option<Arc<String>>>,
__nm_te1529fbdf4a339db: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf5539bf1fca7e69e: std::cell::RefCell<Option<Arc<String>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_t001af81b3a657f43: std::cell::RefCell::new(None), __nm_t01746a8fe66e4179: std::cell::RefCell::new(None), __nm_t0e1630e583b57e14: std::cell::RefCell::new(None), __nm_t16d223885a767d6b: std::cell::RefCell::new(None), __nm_t25683201573473c5: std::cell::RefCell::new(None), __nm_t25f64849792edc65: std::cell::RefCell::new(None), __nm_t2a76eab95a78aef3: std::cell::RefCell::new(None), __nm_t37c98e74c8b04643: std::cell::RefCell::new(None), __nm_t3a08a715c3de003a: std::cell::RefCell::new(None), __nm_t40d1b3910bcdf89f: std::cell::RefCell::new(None), __nm_t42b3061fa73bec6b: std::cell::RefCell::new(None), __nm_t59c03de15b88ceac: std::cell::RefCell::new(None), __nm_t5e8dab58c082b3c4: std::cell::RefCell::new(None), __nm_t60d1894dc9202e65: std::cell::RefCell::new(None), __nm_t61f4dc1201c5bf6a: std::cell::RefCell::new(None), __nm_t68d049c2856df2aa: std::cell::RefCell::new(None), __nm_t7166e464bbaf83a1: std::cell::RefCell::new(None), __nm_t7f0e351f6e3c1c0c: std::cell::RefCell::new(None), __nm_t9057c1c0c6ded711: std::cell::RefCell::new(None), __nm_t991a18b1bd070677: std::cell::RefCell::new(None), __nm_t9ae8178eff6624b1: std::cell::RefCell::new(None), __nm_t9d6eb6de8daf7bb7: std::cell::RefCell::new(None), __nm_ta7227bd9ff236664: std::cell::RefCell::new(None), __nm_ta7ff9e33a42c83fe: std::cell::RefCell::new(None), __nm_ta97fd0b85ba3012b: std::cell::RefCell::new(None), __nm_tab17506d42480957: std::cell::RefCell::new(None), __nm_tac178670fcae3b59: std::cell::RefCell::new(None), __nm_tb0417792d5cd6243: std::cell::RefCell::new(None), __nm_tb3567205c278791d: std::cell::RefCell::new(None), __nm_tb50677fbd50024e7: std::cell::RefCell::new(None), __nm_tb6e10fcb77c8a0dd: std::cell::RefCell::new(None), __nm_tb9fb68997c2c8957: std::cell::RefCell::new(None), __nm_tbc12133b4738341a: std::cell::RefCell::new(None), __nm_tbccf9675ddb4e96c: std::cell::RefCell::new(None), __nm_tbe4726d146b7db93: std::cell::RefCell::new(None), __nm_tc3c9c903baa32010: std::cell::RefCell::new(None), __nm_tc8ddcef7cb151b76: std::cell::RefCell::new(None), __nm_tcf4cbeaa8dab6a94: std::cell::RefCell::new(None), __nm_te10431b82748102b: std::cell::RefCell::new(None), __nm_te1529fbdf4a339db: std::cell::RefCell::new(None), __nm_tf5539bf1fca7e69e: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_t001af81b3a657f43() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t001af81b3a657f43, || Arc::new(String::from("file")))) }
#[inline]
fn __nm_t01746a8fe66e4179() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t01746a8fe66e4179, || Arc::new(String::from("update")))) }
#[inline]
fn __nm_t0e1630e583b57e14() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0e1630e583b57e14, || Arc::new(String::from("identifier")))) }
#[inline]
fn __nm_t16d223885a767d6b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t16d223885a767d6b, || Arc::new(String::from("on")))) }
#[inline]
fn __nm_t25683201573473c5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t25683201573473c5, || Arc::new(String::from("off")))) }
#[inline]
fn __nm_t25f64849792edc65() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t25f64849792edc65, || Arc::new(String::from("average")))) }
#[inline]
fn __nm_t2a76eab95a78aef3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2a76eab95a78aef3, || Arc::new(String::from("read")))) }
#[inline]
fn __nm_t37c98e74c8b04643() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t37c98e74c8b04643, || Arc::new(String::from("minimum")))) }
#[inline]
fn __nm_t3a08a715c3de003a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3a08a715c3de003a, || Arc::new(String::from("both")))) }
#[inline]
fn __nm_t40d1b3910bcdf89f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t40d1b3910bcdf89f, || Arc::new(String::from("date-of-birth")))) }
#[inline]
fn __nm_t42b3061fa73bec6b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t42b3061fa73bec6b, || Arc::new(String::from("financial")))) }
#[inline]
fn __nm_t59c03de15b88ceac() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t59c03de15b88ceac, || Arc::new(String::from("location")))) }
#[inline]
fn __nm_t5e8dab58c082b3c4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5e8dab58c082b3c4, || Arc::new(String::from("sum")))) }
#[inline]
fn __nm_t60d1894dc9202e65() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t60d1894dc9202e65, || Arc::new(String::from("other")))) }
#[inline]
fn __nm_t61f4dc1201c5bf6a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t61f4dc1201c5bf6a, || Arc::new(String::from("closed")))) }
#[inline]
fn __nm_t68d049c2856df2aa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t68d049c2856df2aa, || Arc::new(String::from("digest")))) }
#[inline]
fn __nm_t7166e464bbaf83a1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7166e464bbaf83a1, || Arc::new(String::from("inbox")))) }
#[inline]
fn __nm_t7f0e351f6e3c1c0c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7f0e351f6e3c1c0c, || Arc::new(String::from("mail")))) }
#[inline]
fn __nm_t9057c1c0c6ded711() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9057c1c0c6ded711, || Arc::new(String::from("month")))) }
#[inline]
fn __nm_t991a18b1bd070677() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t991a18b1bd070677, || Arc::new(String::from("count")))) }
#[inline]
fn __nm_t9ae8178eff6624b1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9ae8178eff6624b1, || Arc::new(String::from("open")))) }
#[inline]
fn __nm_t9d6eb6de8daf7bb7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9d6eb6de8daf7bb7, || Arc::new(String::from("day")))) }
#[inline]
fn __nm_ta7227bd9ff236664() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta7227bd9ff236664, || Arc::new(String::from("phone-number")))) }
#[inline]
fn __nm_ta7ff9e33a42c83fe() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta7ff9e33a42c83fe, || Arc::new(String::from("free-text")))) }
#[inline]
fn __nm_ta97fd0b85ba3012b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta97fd0b85ba3012b, || Arc::new(String::from("create")))) }
#[inline]
fn __nm_tab17506d42480957() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tab17506d42480957, || Arc::new(String::from("postal-address")))) }
#[inline]
fn __nm_tac178670fcae3b59() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tac178670fcae3b59, || Arc::new(String::from("week")))) }
#[inline]
fn __nm_tb0417792d5cd6243() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb0417792d5cd6243, || Arc::new(String::from("daily")))) }
#[inline]
fn __nm_tb3567205c278791d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb3567205c278791d, || Arc::new(String::from("name")))) }
#[inline]
fn __nm_tb50677fbd50024e7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb50677fbd50024e7, || Arc::new(String::from("weekly")))) }
#[inline]
fn __nm_tb6e10fcb77c8a0dd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb6e10fcb77c8a0dd, || Arc::new(String::from("maximum")))) }
#[inline]
fn __nm_tb9fb68997c2c8957() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb9fb68997c2c8957, || Arc::new(String::from("email-address")))) }
#[inline]
fn __nm_tbc12133b4738341a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbc12133b4738341a, || Arc::new(String::from("delete")))) }
#[inline]
fn __nm_tbccf9675ddb4e96c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbccf9675ddb4e96c, || Arc::new(String::from("required")))) }
#[inline]
fn __nm_tbe4726d146b7db93() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbe4726d146b7db93, || Arc::new(String::from("least-first")))) }
#[inline]
fn __nm_tc3c9c903baa32010() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc3c9c903baa32010, || Arc::new(String::from("hour")))) }
#[inline]
fn __nm_tc8ddcef7cb151b76() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc8ddcef7cb151b76, || Arc::new(String::from("special-category")))) }
#[inline]
fn __nm_tcf4cbeaa8dab6a94() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcf4cbeaa8dab6a94, || Arc::new(String::from("promotional")))) }
#[inline]
fn __nm_te10431b82748102b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te10431b82748102b, || Arc::new(String::from("top")))) }
#[inline]
fn __nm_te1529fbdf4a339db() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te1529fbdf4a339db, || Arc::new(String::from("greatest-first")))) }
#[inline]
fn __nm_tf5539bf1fca7e69e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf5539bf1fca7e69e, || Arc::new(String::from("transactional")))) }

