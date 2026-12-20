#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_model::*;
use nmk_strata_types_1::*;

pub fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u8 = 0u8;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: u8 = 0u8;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: u8 = 0u8;
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
let mut r_13: u8 = 0u8;
let mut r_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
let mut r_16: u8 = 0u8;
let mut r_17: u8 = 0u8;
t_0 = k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kbb4fd47f();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_17 = 1u8;
} else {
t_2 = k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kcee99b29();
t_3 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_2);
if (t_3) != 0 {
r_16 = 1u8;
} else {
t_4 = k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k14b054df();
t_5 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_4);
if (t_5) != 0 {
r_15 = 1u8;
} else {
t_6 = k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k4072fa79();
t_7 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_6);
if (t_7) != 0 {
r_14 = 1u8;
} else {
t_8 = k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k07d9a711();
t_9 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_8);
if (t_9) != 0 {
r_13 = 1u8;
} else {
t_10 = k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k2cb25b28();
t_11 = k_std_eq_str_3d2bf7a2_u(a0, t_10);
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
return r_17;
}

fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k07d9a711__nm_init() -> Arc<String> {
return Arc::new(String::from("sum"));
}

pub fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k07d9a711() -> Arc<String> { __nm_konst(8337955487008233443u64, "k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k07d9a711", k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k07d9a711__nm_init) }

fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k14b054df__nm_init() -> Arc<String> {
return Arc::new(String::from("minimum"));
}

pub fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k14b054df() -> Arc<String> { __nm_konst(17705390695887059515u64, "k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k14b054df", k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k14b054df__nm_init) }

fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k2cb25b28__nm_init() -> Arc<String> {
return Arc::new(String::from("count"));
}

pub fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k2cb25b28() -> Arc<String> { __nm_konst(8038917505827086942u64, "k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k2cb25b28", k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k2cb25b28__nm_init) }

fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k4072fa79__nm_init() -> Arc<String> {
return Arc::new(String::from("average"));
}

pub fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k4072fa79() -> Arc<String> { __nm_konst(14396030853460762269u64, "k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k4072fa79", k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_k4072fa79__nm_init) }

fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kbb4fd47f__nm_init() -> Arc<String> {
return Arc::new(String::from("top"));
}

pub fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kbb4fd47f() -> Arc<String> { __nm_konst(8956010231607559192u64, "k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kbb4fd47f", k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kbb4fd47f__nm_init) }

fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kcee99b29__nm_init() -> Arc<String> {
return Arc::new(String::from("maximum"));
}

pub fn k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kcee99b29() -> Arc<String> { __nm_konst(4941525773377097328u64, "k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kcee99b29", k_strata_kernel_json_decodes_types_Aggrega_c54ee43a_kcee99b29__nm_init) }

pub fn k_strata_kernel_json_decodes_types_Capabil_1aa9cebe(mut a0: Arc<String>) -> u8 {
return 1u8;
}

pub fn k_strata_kernel_json_decodes_types_DigestP_acf69dd7(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut r_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
t_0 = k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k615c8b04();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_5 = 1u8;
} else {
t_2 = k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k51e6b3f3();
t_3 = k_std_eq_str_3d2bf7a2_u(a0, t_2);
if (t_3) != 0 {
r_4 = 1u8;
} else {
r_4 = 0u8;
}
r_5 = r_4;
}
return r_5;
}

fn k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k51e6b3f3__nm_init() -> Arc<String> {
return Arc::new(String::from("daily"));
}

pub fn k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k51e6b3f3() -> Arc<String> { __nm_konst(12016457735252372964u64, "k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k51e6b3f3", k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k51e6b3f3__nm_init) }

fn k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k615c8b04__nm_init() -> Arc<String> {
return Arc::new(String::from("weekly"));
}

pub fn k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k615c8b04() -> Arc<String> { __nm_konst(14660685107001315404u64, "k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k615c8b04", k_strata_kernel_json_decodes_types_DigestP_acf69dd7_k615c8b04__nm_init) }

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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut r_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
t_0 = k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd5515a62();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_5 = 1u8;
} else {
t_2 = k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd56db007();
t_3 = k_std_eq_str_3d2bf7a2_u(a0, t_2);
if (t_3) != 0 {
r_4 = 1u8;
} else {
r_4 = 0u8;
}
r_5 = r_4;
}
return r_5;
}

fn k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd5515a62__nm_init() -> Arc<String> {
return Arc::new(String::from("least-first"));
}

pub fn k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd5515a62() -> Arc<String> { __nm_konst(3869077062914828321u64, "k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd5515a62", k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd5515a62__nm_init) }

fn k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd56db007__nm_init() -> Arc<String> {
return Arc::new(String::from("greatest-first"));
}

pub fn k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd56db007() -> Arc<String> { __nm_konst(4800242891445642681u64, "k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd56db007", k_strata_kernel_json_decodes_types_LedgerO_bf2bc67b_kd56db007__nm_init) }

pub fn k_strata_kernel_json_decodes_types_LedgerP_cb93af77(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_6fd7a52f = Tstrata_types_Result_6fd7a52f::__nm_zero();
let mut v_1: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_LedgerPoolName_new_6ca8aa04(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6fd7a52f::C0(__f0) => {
v_1 = __f0;
r_3 = 1u8;
}
__nm_Tstrata_types_Result_6fd7a52f::C1(__f0) => {
v_2 = __f0;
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u8 = 0u8;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
let mut r_9: u8 = 0u8;
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
t_0 = k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k1585eb15();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_11 = 1u8;
} else {
t_2 = k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k4eba9b60();
t_3 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_2);
if (t_3) != 0 {
r_10 = 1u8;
} else {
t_4 = k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k334a0777();
t_5 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_4);
if (t_5) != 0 {
r_9 = 1u8;
} else {
t_6 = k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k06fb990f();
t_7 = k_std_eq_str_3d2bf7a2_u(a0, t_6);
if (t_7) != 0 {
r_8 = 1u8;
} else {
r_8 = 0u8;
}
r_9 = r_8;
}
r_10 = r_9;
}
r_11 = r_10;
}
return r_11;
}

fn k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k06fb990f__nm_init() -> Arc<String> {
return Arc::new(String::from("hour"));
}

pub fn k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k06fb990f() -> Arc<String> { __nm_konst(7856621963355559449u64, "k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k06fb990f", k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k06fb990f__nm_init) }

fn k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k1585eb15__nm_init() -> Arc<String> {
return Arc::new(String::from("month"));
}

pub fn k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k1585eb15() -> Arc<String> { __nm_konst(15768535929813130254u64, "k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k1585eb15", k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k1585eb15__nm_init) }

fn k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k334a0777__nm_init() -> Arc<String> {
return Arc::new(String::from("day"));
}

pub fn k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k334a0777() -> Arc<String> { __nm_konst(3681698680497974110u64, "k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k334a0777", k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k334a0777__nm_init) }

fn k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k4eba9b60__nm_init() -> Arc<String> {
return Arc::new(String::from("week"));
}

pub fn k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k4eba9b60() -> Arc<String> { __nm_konst(12536497276246833835u64, "k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k4eba9b60", k_strata_kernel_json_decodes_types_LedgerP_d4142bc4_k4eba9b60__nm_init) }

pub fn k_strata_kernel_json_decodes_types_LedgerU_b7cfc1ad(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_46ef12a2 = Tstrata_types_Result_46ef12a2::__nm_zero();
let mut v_1: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_LedgerUnit_new_c8a82c08(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_46ef12a2::C0(__f0) => {
v_1 = __f0;
r_3 = 1u8;
}
__nm_Tstrata_types_Result_46ef12a2::C1(__f0) => {
v_2 = __f0;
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
let mut t_0: Tstrata_types_Result_16813634 = Tstrata_types_Result_16813634::__nm_zero();
let mut v_1: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_MessageCategoryId_ne_9cf1ded2(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_16813634::C0(__f0) => {
v_1 = __f0;
r_3 = 1u8;
}
__nm_Tstrata_types_Result_16813634::C1(__f0) => {
v_2 = __f0;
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
t_0 = k_strata_kernel_json_decodes_types_Message_f6a1393d_kb3a5dd90();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_8 = 1u8;
} else {
t_2 = k_strata_kernel_json_decodes_types_Message_f6a1393d_k3a1bc189();
t_3 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_2);
if (t_3) != 0 {
r_7 = 1u8;
} else {
t_4 = k_strata_kernel_json_decodes_types_Message_f6a1393d_kf4599829();
t_5 = k_std_eq_str_3d2bf7a2_u(a0, t_4);
if (t_5) != 0 {
r_6 = 1u8;
} else {
r_6 = 0u8;
}
r_7 = r_6;
}
r_8 = r_7;
}
return r_8;
}

fn k_strata_kernel_json_decodes_types_Message_f6a1393d_k3a1bc189__nm_init() -> Arc<String> {
return Arc::new(String::from("transactional"));
}

pub fn k_strata_kernel_json_decodes_types_Message_f6a1393d_k3a1bc189() -> Arc<String> { __nm_konst(967062114666243113u64, "k_strata_kernel_json_decodes_types_Message_f6a1393d_k3a1bc189", k_strata_kernel_json_decodes_types_Message_f6a1393d_k3a1bc189__nm_init) }

fn k_strata_kernel_json_decodes_types_Message_f6a1393d_kb3a5dd90__nm_init() -> Arc<String> {
return Arc::new(String::from("promotional"));
}

pub fn k_strata_kernel_json_decodes_types_Message_f6a1393d_kb3a5dd90() -> Arc<String> { __nm_konst(3150278568821904756u64, "k_strata_kernel_json_decodes_types_Message_f6a1393d_kb3a5dd90", k_strata_kernel_json_decodes_types_Message_f6a1393d_kb3a5dd90__nm_init) }

fn k_strata_kernel_json_decodes_types_Message_f6a1393d_kf4599829__nm_init() -> Arc<String> {
return Arc::new(String::from("required"));
}

pub fn k_strata_kernel_json_decodes_types_Message_f6a1393d_kf4599829() -> Arc<String> { __nm_konst(13923358216963841173u64, "k_strata_kernel_json_decodes_types_Message_f6a1393d_kf4599829", k_strata_kernel_json_decodes_types_Message_f6a1393d_kf4599829__nm_init) }

pub fn k_strata_kernel_json_decodes_types_Notific_8c60218f(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut r_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
t_0 = k_strata_kernel_json_decodes_types_Notific_8c60218f_k3f44d206();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_5 = 1u8;
} else {
t_2 = k_strata_kernel_json_decodes_types_Notific_8c60218f_ked6aced0();
t_3 = k_std_eq_str_3d2bf7a2_u(a0, t_2);
if (t_3) != 0 {
r_4 = 1u8;
} else {
r_4 = 0u8;
}
r_5 = r_4;
}
return r_5;
}

fn k_strata_kernel_json_decodes_types_Notific_8c60218f_k3f44d206__nm_init() -> Arc<String> {
return Arc::new(String::from("inbox"));
}

pub fn k_strata_kernel_json_decodes_types_Notific_8c60218f_k3f44d206() -> Arc<String> { __nm_konst(12129915993646537907u64, "k_strata_kernel_json_decodes_types_Notific_8c60218f_k3f44d206", k_strata_kernel_json_decodes_types_Notific_8c60218f_k3f44d206__nm_init) }

fn k_strata_kernel_json_decodes_types_Notific_8c60218f_ked6aced0__nm_init() -> Arc<String> {
return Arc::new(String::from("mail"));
}

pub fn k_strata_kernel_json_decodes_types_Notific_8c60218f_ked6aced0() -> Arc<String> { __nm_konst(1796078699767882004u64, "k_strata_kernel_json_decodes_types_Notific_8c60218f_ked6aced0", k_strata_kernel_json_decodes_types_Notific_8c60218f_ked6aced0__nm_init) }

pub fn k_strata_kernel_json_decodes_types_Notific_c1e6d674(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
t_0 = k_strata_kernel_json_decodes_types_Notific_c1e6d674_k0818f289();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_8 = 1u8;
} else {
t_2 = k_strata_kernel_json_decodes_types_Notific_c1e6d674_keb7e373d();
t_3 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_2);
if (t_3) != 0 {
r_7 = 1u8;
} else {
t_4 = k_strata_kernel_json_decodes_types_Notific_c1e6d674_k04f7d564();
t_5 = k_std_eq_str_3d2bf7a2_u(a0, t_4);
if (t_5) != 0 {
r_6 = 1u8;
} else {
r_6 = 0u8;
}
r_7 = r_6;
}
r_8 = r_7;
}
return r_8;
}

fn k_strata_kernel_json_decodes_types_Notific_c1e6d674_k04f7d564__nm_init() -> Arc<String> {
return Arc::new(String::from("on"));
}

pub fn k_strata_kernel_json_decodes_types_Notific_c1e6d674_k04f7d564() -> Arc<String> { __nm_konst(11371891827284933893u64, "k_strata_kernel_json_decodes_types_Notific_c1e6d674_k04f7d564", k_strata_kernel_json_decodes_types_Notific_c1e6d674_k04f7d564__nm_init) }

fn k_strata_kernel_json_decodes_types_Notific_c1e6d674_k0818f289__nm_init() -> Arc<String> {
return Arc::new(String::from("digest"));
}

pub fn k_strata_kernel_json_decodes_types_Notific_c1e6d674_k0818f289() -> Arc<String> { __nm_konst(819827583783579473u64, "k_strata_kernel_json_decodes_types_Notific_c1e6d674_k0818f289", k_strata_kernel_json_decodes_types_Notific_c1e6d674_k0818f289__nm_init) }

fn k_strata_kernel_json_decodes_types_Notific_c1e6d674_keb7e373d__nm_init() -> Arc<String> {
return Arc::new(String::from("off"));
}

pub fn k_strata_kernel_json_decodes_types_Notific_c1e6d674_keb7e373d() -> Arc<String> { __nm_konst(8964410371723117630u64, "k_strata_kernel_json_decodes_types_Notific_c1e6d674_keb7e373d", k_strata_kernel_json_decodes_types_Notific_c1e6d674_keb7e373d__nm_init) }

pub fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u8 = 0u8;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
let mut r_9: u8 = 0u8;
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
t_0 = k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k67f537b8();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_11 = 1u8;
} else {
t_2 = k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_kae02431b();
t_3 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_2);
if (t_3) != 0 {
r_10 = 1u8;
} else {
t_4 = k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k741e1586();
t_5 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_4);
if (t_5) != 0 {
r_9 = 1u8;
} else {
t_6 = k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k2539bcb2();
t_7 = k_std_eq_str_3d2bf7a2_u(a0, t_6);
if (t_7) != 0 {
r_8 = 1u8;
} else {
r_8 = 0u8;
}
r_9 = r_8;
}
r_10 = r_9;
}
r_11 = r_10;
}
return r_11;
}

fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k2539bcb2__nm_init() -> Arc<String> {
return Arc::new(String::from("read"));
}

pub fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k2539bcb2() -> Arc<String> { __nm_konst(648049941186986043u64, "k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k2539bcb2", k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k2539bcb2__nm_init) }

fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k67f537b8__nm_init() -> Arc<String> {
return Arc::new(String::from("delete"));
}

pub fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k67f537b8() -> Arc<String> { __nm_konst(18196289339799941532u64, "k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k67f537b8", k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k67f537b8__nm_init) }

fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k741e1586__nm_init() -> Arc<String> {
return Arc::new(String::from("create"));
}

pub fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k741e1586() -> Arc<String> { __nm_konst(5778981509105470143u64, "k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k741e1586", k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_k741e1586__nm_init) }

fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_kae02431b__nm_init() -> Arc<String> {
return Arc::new(String::from("update"));
}

pub fn k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_kae02431b() -> Arc<String> { __nm_konst(9661265202931185236u64, "k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_kae02431b", k_strata_kernel_json_decodes_types_ObjectA_2cc67e69_kae02431b__nm_init) }

pub fn k_strata_kernel_json_decodes_types_ObjectT_f3e1f430(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_1 = __f0;
r_3 = 1u8;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_2 = __f0;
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u8 = 0u8;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: u8 = 0u8;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: u8 = 0u8;
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: u8 = 0u8;
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: u8 = 0u8;
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: u8 = 0u8;
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: u8 = 0u8;
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: u8 = 0u8;
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: u8 = 0u8;
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
let mut r_25: u8 = 0u8;
let mut r_26: u8 = 0u8;
let mut r_27: u8 = 0u8;
let mut r_28: u8 = 0u8;
let mut r_29: u8 = 0u8;
let mut r_30: u8 = 0u8;
let mut r_31: u8 = 0u8;
let mut r_32: u8 = 0u8;
let mut r_33: u8 = 0u8;
let mut r_34: u8 = 0u8;
let mut r_35: u8 = 0u8;
t_0 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_kbd778de4();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_35 = 1u8;
} else {
t_2 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_kc775270b();
t_3 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_2);
if (t_3) != 0 {
r_34 = 1u8;
} else {
t_4 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_k96740e3c();
t_5 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_4);
if (t_5) != 0 {
r_33 = 1u8;
} else {
t_6 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_kb42d986e();
t_7 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_6);
if (t_7) != 0 {
r_32 = 1u8;
} else {
t_8 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_ke20c1a4d();
t_9 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_8);
if (t_9) != 0 {
r_31 = 1u8;
} else {
t_10 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_k00f58467();
t_11 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_10);
if (t_11) != 0 {
r_30 = 1u8;
} else {
t_12 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_keb3cd7bc();
t_13 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_12);
if (t_13) != 0 {
r_29 = 1u8;
} else {
t_14 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4834b695();
t_15 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_14);
if (t_15) != 0 {
r_28 = 1u8;
} else {
t_16 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4ceb4a0d();
t_17 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_16);
if (t_17) != 0 {
r_27 = 1u8;
} else {
t_18 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_k61d27c64();
t_19 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_18);
if (t_19) != 0 {
r_26 = 1u8;
} else {
t_20 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_k15217217();
t_21 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_20);
if (t_21) != 0 {
r_25 = 1u8;
} else {
t_22 = k_strata_kernel_json_decodes_types_Persona_fff35ebf_ka382cd46();
t_23 = k_std_eq_str_3d2bf7a2_u(a0, t_22);
if (t_23) != 0 {
r_24 = 1u8;
} else {
r_24 = 0u8;
}
r_25 = r_24;
}
r_26 = r_25;
}
r_27 = r_26;
}
r_28 = r_27;
}
r_29 = r_28;
}
r_30 = r_29;
}
r_31 = r_30;
}
r_32 = r_31;
}
r_33 = r_32;
}
r_34 = r_33;
}
r_35 = r_34;
}
return r_35;
}

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k00f58467__nm_init() -> Arc<String> {
return Arc::new(String::from("location"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k00f58467() -> Arc<String> { __nm_konst(13483553013426112867u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_k00f58467", k_strata_kernel_json_decodes_types_Persona_fff35ebf_k00f58467__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k15217217__nm_init() -> Arc<String> {
return Arc::new(String::from("email-address"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k15217217() -> Arc<String> { __nm_konst(12801752595238160411u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_k15217217", k_strata_kernel_json_decodes_types_Persona_fff35ebf_k15217217__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4834b695__nm_init() -> Arc<String> {
return Arc::new(String::from("identifier"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4834b695() -> Arc<String> { __nm_konst(14871300379865091308u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4834b695", k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4834b695__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4ceb4a0d__nm_init() -> Arc<String> {
return Arc::new(String::from("postal-address"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4ceb4a0d() -> Arc<String> { __nm_konst(17027697983247896742u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4ceb4a0d", k_strata_kernel_json_decodes_types_Persona_fff35ebf_k4ceb4a0d__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k61d27c64__nm_init() -> Arc<String> {
return Arc::new(String::from("phone-number"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k61d27c64() -> Arc<String> { __nm_konst(15195124009876888649u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_k61d27c64", k_strata_kernel_json_decodes_types_Persona_fff35ebf_k61d27c64__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k96740e3c__nm_init() -> Arc<String> {
return Arc::new(String::from("free-text"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_k96740e3c() -> Arc<String> { __nm_konst(8338659374078487957u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_k96740e3c", k_strata_kernel_json_decodes_types_Persona_fff35ebf_k96740e3c__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_ka382cd46__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_ka382cd46() -> Arc<String> { __nm_konst(9229469766795252163u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_ka382cd46", k_strata_kernel_json_decodes_types_Persona_fff35ebf_ka382cd46__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_kb42d986e__nm_init() -> Arc<String> {
return Arc::new(String::from("special-category"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_kb42d986e() -> Arc<String> { __nm_konst(5184259372606444188u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_kb42d986e", k_strata_kernel_json_decodes_types_Persona_fff35ebf_kb42d986e__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_kbd778de4__nm_init() -> Arc<String> {
return Arc::new(String::from("other"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_kbd778de4() -> Arc<String> { __nm_konst(143623417046467746u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_kbd778de4", k_strata_kernel_json_decodes_types_Persona_fff35ebf_kbd778de4__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_kc775270b__nm_init() -> Arc<String> {
return Arc::new(String::from("file"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_kc775270b() -> Arc<String> { __nm_konst(14981856673501547103u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_kc775270b", k_strata_kernel_json_decodes_types_Persona_fff35ebf_kc775270b__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_ke20c1a4d__nm_init() -> Arc<String> {
return Arc::new(String::from("financial"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_ke20c1a4d() -> Arc<String> { __nm_konst(4443039359443121810u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_ke20c1a4d", k_strata_kernel_json_decodes_types_Persona_fff35ebf_ke20c1a4d__nm_init) }

fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_keb3cd7bc__nm_init() -> Arc<String> {
return Arc::new(String::from("date-of-birth"));
}

pub fn k_strata_kernel_json_decodes_types_Persona_fff35ebf_keb3cd7bc() -> Arc<String> { __nm_konst(14351485304858075534u64, "k_strata_kernel_json_decodes_types_Persona_fff35ebf_keb3cd7bc", k_strata_kernel_json_decodes_types_Persona_fff35ebf_keb3cd7bc__nm_init) }

pub fn k_strata_kernel_json_decodes_types_Princip_703f2730(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_a974e693 = Tstrata_types_Result_a974e693::__nm_zero();
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_PrincipalId_new_005520f9(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a974e693::C0(__f0) => {
v_1 = __f0;
r_3 = 1u8;
}
__nm_Tstrata_types_Result_a974e693::C1(__f0) => {
v_2 = __f0;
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
let mut t_0: Tstrata_types_Result_5f6c40d2 = Tstrata_types_Result_5f6c40d2::__nm_zero();
let mut v_1: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_ProductId_new_fad5771e(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5f6c40d2::C0(__f0) => {
v_1 = __f0;
r_3 = 1u8;
}
__nm_Tstrata_types_Result_5f6c40d2::C1(__f0) => {
v_2 = __f0;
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut r_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
t_0 = k_strata_kernel_json_decodes_types_Registr_e15be195_k9932f289();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_5 = 1u8;
} else {
t_2 = k_strata_kernel_json_decodes_types_Registr_e15be195_k7d9e60a9();
t_3 = k_std_eq_str_3d2bf7a2_u(a0, t_2);
if (t_3) != 0 {
r_4 = 1u8;
} else {
r_4 = 0u8;
}
r_5 = r_4;
}
return r_5;
}

fn k_strata_kernel_json_decodes_types_Registr_e15be195_k7d9e60a9__nm_init() -> Arc<String> {
return Arc::new(String::from("open"));
}

pub fn k_strata_kernel_json_decodes_types_Registr_e15be195_k7d9e60a9() -> Arc<String> { __nm_konst(5262317492780947808u64, "k_strata_kernel_json_decodes_types_Registr_e15be195_k7d9e60a9", k_strata_kernel_json_decodes_types_Registr_e15be195_k7d9e60a9__nm_init) }

fn k_strata_kernel_json_decodes_types_Registr_e15be195_k9932f289__nm_init() -> Arc<String> {
return Arc::new(String::from("closed"));
}

pub fn k_strata_kernel_json_decodes_types_Registr_e15be195_k9932f289() -> Arc<String> { __nm_konst(12628660353970179156u64, "k_strata_kernel_json_decodes_types_Registr_e15be195_k9932f289", k_strata_kernel_json_decodes_types_Registr_e15be195_k9932f289__nm_init) }

pub fn k_strata_kernel_json_decodes_types_RoleId_5a48a42b(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_6609bc17 = Tstrata_types_Result_6609bc17::__nm_zero();
let mut v_1: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_RoleId_new_e9c8ab63(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6609bc17::C0(__f0) => {
v_1 = __f0;
r_3 = 1u8;
}
__nm_Tstrata_types_Result_6609bc17::C1(__f0) => {
v_2 = __f0;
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
t_0 = k_strata_kernel_json_decodes_types_SendCha_dc60b219_k9ee0478d();
t_1 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_0);
if (t_1) != 0 {
r_8 = 1u8;
} else {
t_2 = k_strata_kernel_json_decodes_types_SendCha_dc60b219_k79de47c1();
t_3 = k_std_eq_str_3d2bf7a2_u(a0.clone(), t_2);
if (t_3) != 0 {
r_7 = 1u8;
} else {
t_4 = k_strata_kernel_json_decodes_types_SendCha_dc60b219_k076f8946();
t_5 = k_std_eq_str_3d2bf7a2_u(a0, t_4);
if (t_5) != 0 {
r_6 = 1u8;
} else {
r_6 = 0u8;
}
r_7 = r_6;
}
r_8 = r_7;
}
return r_8;
}

fn k_strata_kernel_json_decodes_types_SendCha_dc60b219_k076f8946__nm_init() -> Arc<String> {
return Arc::new(String::from("mail"));
}

pub fn k_strata_kernel_json_decodes_types_SendCha_dc60b219_k076f8946() -> Arc<String> { __nm_konst(17617039781356199218u64, "k_strata_kernel_json_decodes_types_SendCha_dc60b219_k076f8946", k_strata_kernel_json_decodes_types_SendCha_dc60b219_k076f8946__nm_init) }

fn k_strata_kernel_json_decodes_types_SendCha_dc60b219_k79de47c1__nm_init() -> Arc<String> {
return Arc::new(String::from("inbox"));
}

pub fn k_strata_kernel_json_decodes_types_SendCha_dc60b219_k79de47c1() -> Arc<String> { __nm_konst(13738214735859431504u64, "k_strata_kernel_json_decodes_types_SendCha_dc60b219_k79de47c1", k_strata_kernel_json_decodes_types_SendCha_dc60b219_k79de47c1__nm_init) }

fn k_strata_kernel_json_decodes_types_SendCha_dc60b219_k9ee0478d__nm_init() -> Arc<String> {
return Arc::new(String::from("both"));
}

pub fn k_strata_kernel_json_decodes_types_SendCha_dc60b219_k9ee0478d() -> Arc<String> { __nm_konst(8156511847692307410u64, "k_strata_kernel_json_decodes_types_SendCha_dc60b219_k9ee0478d", k_strata_kernel_json_decodes_types_SendCha_dc60b219_k9ee0478d__nm_init) }

pub fn k_strata_kernel_json_decodes_types_Setting_e79e50ce(mut a0: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Result_05a957b3 = Tstrata_types_Result_05a957b3::__nm_zero();
let mut v_1: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_SettingId_new_27e44e8a(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05a957b3::C0(__f0) => {
v_1 = __f0;
r_3 = 1u8;
}
__nm_Tstrata_types_Result_05a957b3::C1(__f0) => {
v_2 = __f0;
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
let mut t_0: Tstrata_types_Result_a3385c0e = Tstrata_types_Result_a3385c0e::__nm_zero();
let mut v_1: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_TeamId_new_a5683375(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3385c0e::C0(__f0) => {
v_1 = __f0;
r_3 = 1u8;
}
__nm_Tstrata_types_Result_a3385c0e::C1(__f0) => {
v_2 = __f0;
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
let mut t_0: Tstrata_types_Result_0b321b9f = Tstrata_types_Result_0b321b9f::__nm_zero();
let mut v_1: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: u8 = 0u8;
t_0 = k_strata_kernel_model_WorkflowId_new_3c628c64(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b321b9f::C0(__f0) => {
v_1 = __f0;
r_3 = 1u8;
}
__nm_Tstrata_types_Result_0b321b9f::C1(__f0) => {
v_2 = __f0;
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

