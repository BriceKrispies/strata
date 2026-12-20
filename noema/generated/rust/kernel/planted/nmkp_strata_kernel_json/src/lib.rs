#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc::*;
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

pub fn k_strata_kernel_json_escape_to_a41e4b36_u(mut a0: Arc<Vec<u8>>, mut a1: Arc<String>) -> Arc<Vec<u8>> {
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
t_1 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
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
t_8 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_4.clone())))) != 0 {
__nm_fail("strata.kernel.json.escape_to", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
x_9 = __nm_sbat(&*{a1.clone()}, ((__nm_btos(t_4)) as u64));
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
__nm_fail("strata.kernel.json.escape_to", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_29 = (x_9).wrapping_shr((4u8) as u32);
if ((((4u8) >= (8u8)) as u8)) != 0 {
__nm_fail("strata.kernel.json.escape_to", &*{Arc::new(String::from("shift amount out of range"))});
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
let mut t_0: Tstd_Result_84f52bec = Tstd_Result_84f52bec::__nm_zero();
let mut v_1: Tstd_json_Value = Tstd_json_Value::__nm_zero();
let mut t_2: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_3: Tstd_json_Error = Tstd_json_Error::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Tstrata_types_Result_9fb7268b = Tstrata_types_Result_9fb7268b::__nm_zero();
t_0 = k_std_json_parse_885eab89(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Result_84f52bec::C0(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_json_of_std_287cb633(v_1);
r_5 = Tstrata_types_Result_9fb7268b { v: Arc::new(__nm_Tstrata_types_Result_9fb7268b::C0(t_2)) };
}
__nm_Tstd_Result_84f52bec::C1(__f0) => {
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
let mut t_0: Big = Big::default();
let mut t_1: Arc<String> = Arc::new(String::new());
t_0 = __nm_bofs(((a0) as i128));
t_1 = __nm_bdec(t_0);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_1)) };
}

pub fn k_strata_kernel_json_key_6b191010(mut a0: Tstrata_types_Json) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
let mut v_1: u8 = 0u8;
let mut r_2: Arc<String> = Arc::new(String::new());
let mut v_3: Arc<String> = Arc::new(String::new());
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut r_6: Arc<String> = Arc::new(String::new());
let mut v_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_8: Arc<String> = Arc::new(String::new());
let mut r_9: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
__nm_fail("strata.kernel.json.key", &*{Arc::new(String::from("key must be a string"))});
r_9 = r_0;
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_1 = __f0;
__nm_fail("strata.kernel.json.key", &*{Arc::new(String::from("key must be a string"))});
r_9 = r_2;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_3 = __f0;
r_9 = v_3;
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_4 = __f0;
r_9 = v_4;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_5 = __f0;
__nm_fail("strata.kernel.json.key", &*{Arc::new(String::from("key must be a string"))});
r_9 = r_6;
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_7 = __f0;
__nm_fail("strata.kernel.json.key", &*{Arc::new(String::from("key must be a string"))});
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
let mut t_0: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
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
let mut t_0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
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
let mut v_0: u8 = 0u8;
let mut v_1: Tstd_json_Number = Tstd_json_Number::__nm_zero();
let mut v_2: u64 = 0u64;
let mut v_3: Arc<String> = Arc::new(String::new());
let mut t_4: Big = Big::default();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut v_6: i64 = 0i64;
let mut v_7: Arc<String> = Arc::new(String::new());
let mut t_8: Big = Big::default();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut v_10: f64 = 0.0f64;
let mut v_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut r_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_14: Arc<String> = Arc::new(String::new());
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
let mut t_29: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_json_Value::C0 => {
r_31 = k_strata_kernel_json_of_std_287cb633_k2fdb66a0();
}
__nm_Tstd_json_Value::C1(__f0) => {
v_0 = __f0;
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(v_0)) };
}
__nm_Tstd_json_Value::C2(__f0) => {
v_1 = __f0;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_json_Number::C0(__f0, __f1) => {
v_2 = __f0;
v_3 = __f1;
t_4 = __nm_bofu(((v_2) as u128));
t_5 = __nm_bdec(t_4);
r_13 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_5)) };
}
__nm_Tstd_json_Number::C1(__f0, __f1) => {
v_6 = __f0;
v_7 = __f1;
t_8 = __nm_bofs(((v_6) as i128));
t_9 = __nm_bdec(t_8);
r_13 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_9)) };
}
__nm_Tstd_json_Number::C2(__f0, __f1) => {
v_10 = __f0;
v_11 = __f1;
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
v_14 = __f0;
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_14)) };
}
__nm_Tstd_json_Value::C4(__f0) => {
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
v_21 = __f0;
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

fn k_strata_kernel_json_of_std_287cb633_k2fdb66a0__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_kernel_json_of_std_287cb633_k2fdb66a0() -> Tstrata_types_Json { __nm_konst(13195979040713789145u64, "k_strata_kernel_json_of_std_287cb633_k2fdb66a0", k_strata_kernel_json_of_std_287cb633_k2fdb66a0__nm_init) }

pub fn k_strata_kernel_json_str_a5e0b490(mut a0: Arc<String>) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a0)) };
}

pub fn k_strata_kernel_json_str_array_aed2592a_u(mut a0: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_Value>>) -> Arc<String> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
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
t_4 = k_strata_kernel_json_str_array_aed2592a_u_k72f24aea();
t_5 = k_strata_kernel_json_str_array_aed2592a_u_ka9267d8e();
return k_strata_kernel_json_str_join_b483ab00_u(t_0, t_4, t_5);
}

fn k_strata_kernel_json_str_array_aed2592a_u_k72f24aea__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_json_str_array_aed2592a_u_k72f24aea() -> Arc<String> { __nm_konst(16375098635493295937u64, "k_strata_kernel_json_str_array_aed2592a_u_k72f24aea", k_strata_kernel_json_str_array_aed2592a_u_k72f24aea__nm_init) }

fn k_strata_kernel_json_str_array_aed2592a_u_ka9267d8e__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_json_str_array_aed2592a_u_ka9267d8e() -> Arc<String> { __nm_konst(7783111878405848444u64, "k_strata_kernel_json_str_array_aed2592a_u_ka9267d8e", k_strata_kernel_json_str_array_aed2592a_u_ka9267d8e__nm_init) }

pub fn k_strata_kernel_json_str_join_b483ab00_u(mut a0: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a2: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: u8 = 0u8;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut r_10: Arc<String> = Arc::new(String::new());
let mut x_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_json_str_join_b483ab00_u_k772b894f();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.json.str.join");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_6 = k_strata_kernel_json_str_join_b483ab00_u_k772b894f();
t_7 = __nm_seq(&*{t_1.clone()}, &*{t_6});
if (t_7) != 0 {
r_10 = t_2;
} else {
t_8 = k_strata_kernel_json_str_join_b483ab00_u_kb3a49d54();
t_9 = __nm_cat(t_1, &*{t_8});
r_10 = __nm_cat(t_9, &*{t_2});
}
t_1 = r_10;
t_3 = (t_3).wrapping_add(1u64);
}
x_11 = t_1;
t_12 = __nm_cat(a1, &*{x_11});
return __nm_cat(t_12, &*{a2});
}

fn k_strata_kernel_json_str_join_b483ab00_u_k772b894f__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_json_str_join_b483ab00_u_k772b894f() -> Arc<String> { __nm_konst(2716558913604169248u64, "k_strata_kernel_json_str_join_b483ab00_u_k772b894f", k_strata_kernel_json_str_join_b483ab00_u_k772b894f__nm_init) }

fn k_strata_kernel_json_str_join_b483ab00_u_kb3a49d54__nm_init() -> Arc<String> {
return Arc::new(String::from(","));
}

pub fn k_strata_kernel_json_str_join_b483ab00_u_kb3a49d54() -> Arc<String> { __nm_konst(428183611112487685u64, "k_strata_kernel_json_str_join_b483ab00_u_kb3a49d54", k_strata_kernel_json_str_join_b483ab00_u_kb3a49d54__nm_init) }

pub fn k_strata_kernel_json_str_map_96923a8a_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>, mut a2: Tstd_Map_53439446) -> Arc<String> {
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_11: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> Arc<String>> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> Arc<String>>);
let mut t_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
t_0 = k_std_map_entries_53c3aff2(a2);
t_11 = { let __c0 = a0; let __c1 = a1; (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> Arc<String> { k_strata_kernel_json_str_map_96923a8a_u_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> Arc<String>>) };
t_12 = Arc::new(Vec::<Arc<String>>::new());
t_13 = 0u64;
t_14 = (t_0.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.json.str.map");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
{ let __v = (&*(t_11.clone()))(t_0[__nm_ix(t_13)].clone()); __nm_push("strata.kernel.json.str.map", &mut t_12, __v); }
t_13 = (t_13).wrapping_add(1u64);
}
t_16 = k_strata_kernel_json_str_map_96923a8a_u_k3cfbc6c4();
t_17 = k_strata_kernel_json_str_map_96923a8a_u_ka3f6a306();
return k_strata_kernel_json_str_join_b483ab00_u(t_12, t_16, t_17);
}

fn k_strata_kernel_json_str_map_96923a8a_u_k286b69ee__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_json_str_map_96923a8a_u_k286b69ee() -> Arc<String> { __nm_konst(13031578673747599294u64, "k_strata_kernel_json_str_map_96923a8a_u_k286b69ee", k_strata_kernel_json_str_map_96923a8a_u_k286b69ee__nm_init) }

fn k_strata_kernel_json_str_map_96923a8a_u_k3cfbc6c4__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_json_str_map_96923a8a_u_k3cfbc6c4() -> Arc<String> { __nm_konst(5348745098678080623u64, "k_strata_kernel_json_str_map_96923a8a_u_k3cfbc6c4", k_strata_kernel_json_str_map_96923a8a_u_k3cfbc6c4__nm_init) }

fn k_strata_kernel_json_str_map_96923a8a_u_ka3f6a306__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_json_str_map_96923a8a_u_ka3f6a306() -> Arc<String> { __nm_konst(4623846843100907341u64, "k_strata_kernel_json_str_map_96923a8a_u_ka3f6a306", k_strata_kernel_json_str_map_96923a8a_u_ka3f6a306__nm_init) }

pub fn k_strata_kernel_json_str_map_96923a8a_u_l_1(mut cp_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut cp_9: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>, mut a0: Tstd_Tuple2_dbd99d95) -> Arc<String> {
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
t_3 = (&*(cp_2))(a0.f_0);
t_4 = k_strata_kernel_json_key_6b191010(t_3);
t_5 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_4)) };
t_6 = k_strata_kernel_json_text_9f83c7e0(t_5);
t_7 = k_strata_kernel_json_str_map_96923a8a_u_k286b69ee();
t_8 = __nm_cat(t_6, &*{t_7});
t_10 = (&*(cp_9))(a0.f_1);
return __nm_cat(t_8, &*{t_10});
}

pub fn k_strata_kernel_json_str_option_d6342559_u(mut a0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<String>>, mut a1: Tstd_Option_1e1b3699) -> Arc<String> {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_1: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_1 = k_strata_kernel_json_str_option_d6342559_u_k90a7d461();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_0 = __f0;
r_1 = (&*(a0))(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_json_str_option_d6342559_u_k90a7d461__nm_init() -> Arc<String> {
return Arc::new(String::from("null"));
}

pub fn k_strata_kernel_json_str_option_d6342559_u_k90a7d461() -> Arc<String> { __nm_konst(16598435397337257733u64, "k_strata_kernel_json_str_option_d6342559_u_k90a7d461", k_strata_kernel_json_str_option_d6342559_u_k90a7d461__nm_init) }

pub fn k_strata_kernel_json_str_types_ObjectTypeI_9c4fc3ab(mut a0: Tstrata_types_ObjectTypeId) -> Arc<String> {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
return k_strata_kernel_json_str_via_633b9aef_u(t_0, a0.f_0);
}

pub fn k_strata_kernel_json_str_types_PrincipalId_464e2c8e(mut a0: Tstrata_types_PrincipalId) -> Arc<String> {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
return k_strata_kernel_json_str_via_633b9aef_u(t_0, a0.f_0);
}

pub fn k_strata_kernel_json_str_types_RecordId_d5579923(mut a0: Tstrata_types_RecordId) -> Arc<String> {
let mut t_0: Arc<dyn Fn(u64) -> Tstrata_types_Json> = (Arc::new(|_p0: u64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>);
t_0 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
return k_strata_kernel_json_str_via_557ae7ec_u(t_0, a0.f_0);
}

pub fn k_strata_kernel_json_str_types_Record_07f4e56f(mut a0: Tstrata_types_Record) -> Arc<String> {
let mut x_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut x_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut x_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<dyn Fn(u64) -> Tstrata_types_Json> = (Arc::new(|_p0: u64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>);
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut x_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<String>>);
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut x_18: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut x_22: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut x_26: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_29: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>);
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut x_32: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
x_0 = k_strata_kernel_json_str_types_Record_07f4e56f_kb3c672dc();
t_1 = k_strata_kernel_json_str_types_Record_07f4e56f_ke55dee18();
t_2 = k_strata_kernel_json_str_types_RecordId_d5579923(a0.f_0);
t_3 = __nm_cat(t_1, &*{t_2});
x_4 = { let mut __t = x_0; let __v = t_3; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_5 = k_strata_kernel_json_str_types_Record_07f4e56f_k31bb9468();
t_6 = k_strata_kernel_json_str_types_ObjectTypeI_9c4fc3ab(a0.f_1);
t_7 = __nm_cat(t_5, &*{t_6});
x_8 = { let mut __t = x_4; let __v = t_7; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_9 = k_strata_kernel_json_str_types_Record_07f4e56f_kc7aa600e();
t_10 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
t_11 = k_strata_kernel_json_str_via_557ae7ec_u(t_10, a0.f_2);
t_12 = __nm_cat(t_9, &*{t_11});
x_13 = { let mut __t = x_8; let __v = t_12; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_14 = k_strata_kernel_json_str_types_Record_07f4e56f_k6dd5d557();
t_15 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<String> { k_strata_kernel_json_str_types_PrincipalId_464e2c8e(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<String>>) };
t_16 = k_strata_kernel_json_str_option_d6342559_u(t_15, a0.f_3);
t_17 = __nm_cat(t_14, &*{t_16});
x_18 = { let mut __t = x_13; let __v = t_17; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_19 = k_strata_kernel_json_str_types_Record_07f4e56f_k9764f124();
t_20 = k_strata_kernel_json_str_types_Timestamp_321239bf(a0.f_4);
t_21 = __nm_cat(t_19, &*{t_20});
x_22 = { let mut __t = x_18; let __v = t_21; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_23 = k_strata_kernel_json_str_types_Record_07f4e56f_k703f7e18();
t_24 = k_strata_kernel_json_str_types_Timestamp_321239bf(a0.f_5);
t_25 = __nm_cat(t_23, &*{t_24});
x_26 = { let mut __t = x_22; let __v = t_25; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_27 = k_strata_kernel_json_str_types_Record_07f4e56f_k8a769e43();
t_28 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_29 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<String> { k_strata_kernel_json_str_types_Value_7f808bc4(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>) };
t_30 = k_strata_kernel_json_str_map_96923a8a_u(t_28, t_29, a0.f_6);
t_31 = __nm_cat(t_27, &*{t_30});
x_32 = { let mut __t = x_26; let __v = t_31; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_33 = k_strata_kernel_json_str_types_Record_07f4e56f_kd7bdfcad();
t_34 = k_strata_kernel_json_str_types_Record_07f4e56f_k352bbf70();
return k_strata_kernel_json_str_join_b483ab00_u(x_32, t_33, t_34);
}

fn k_strata_kernel_json_str_types_Record_07f4e56f_k31bb9468__nm_init() -> Arc<String> {
return Arc::new(String::from("\"object\":"));
}

pub fn k_strata_kernel_json_str_types_Record_07f4e56f_k31bb9468() -> Arc<String> { __nm_konst(13103346866254965394u64, "k_strata_kernel_json_str_types_Record_07f4e56f_k31bb9468", k_strata_kernel_json_str_types_Record_07f4e56f_k31bb9468__nm_init) }

fn k_strata_kernel_json_str_types_Record_07f4e56f_k352bbf70__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_json_str_types_Record_07f4e56f_k352bbf70() -> Arc<String> { __nm_konst(10420446865055382383u64, "k_strata_kernel_json_str_types_Record_07f4e56f_k352bbf70", k_strata_kernel_json_str_types_Record_07f4e56f_k352bbf70__nm_init) }

fn k_strata_kernel_json_str_types_Record_07f4e56f_k6dd5d557__nm_init() -> Arc<String> {
return Arc::new(String::from("\"created_by\":"));
}

pub fn k_strata_kernel_json_str_types_Record_07f4e56f_k6dd5d557() -> Arc<String> { __nm_konst(806507421296145728u64, "k_strata_kernel_json_str_types_Record_07f4e56f_k6dd5d557", k_strata_kernel_json_str_types_Record_07f4e56f_k6dd5d557__nm_init) }

fn k_strata_kernel_json_str_types_Record_07f4e56f_k703f7e18__nm_init() -> Arc<String> {
return Arc::new(String::from("\"updated_at\":"));
}

pub fn k_strata_kernel_json_str_types_Record_07f4e56f_k703f7e18() -> Arc<String> { __nm_konst(18091318621064250758u64, "k_strata_kernel_json_str_types_Record_07f4e56f_k703f7e18", k_strata_kernel_json_str_types_Record_07f4e56f_k703f7e18__nm_init) }

fn k_strata_kernel_json_str_types_Record_07f4e56f_k8a769e43__nm_init() -> Arc<String> {
return Arc::new(String::from("\"fields\":"));
}

pub fn k_strata_kernel_json_str_types_Record_07f4e56f_k8a769e43() -> Arc<String> { __nm_konst(11535739253368709312u64, "k_strata_kernel_json_str_types_Record_07f4e56f_k8a769e43", k_strata_kernel_json_str_types_Record_07f4e56f_k8a769e43__nm_init) }

fn k_strata_kernel_json_str_types_Record_07f4e56f_k9764f124__nm_init() -> Arc<String> {
return Arc::new(String::from("\"created_at\":"));
}

pub fn k_strata_kernel_json_str_types_Record_07f4e56f_k9764f124() -> Arc<String> { __nm_konst(12750696431520322202u64, "k_strata_kernel_json_str_types_Record_07f4e56f_k9764f124", k_strata_kernel_json_str_types_Record_07f4e56f_k9764f124__nm_init) }

fn k_strata_kernel_json_str_types_Record_07f4e56f_kb3c672dc__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_json_str_types_Record_07f4e56f_kb3c672dc() -> Arc<Vec<Arc<String>>> { __nm_konst(5284029969560669687u64, "k_strata_kernel_json_str_types_Record_07f4e56f_kb3c672dc", k_strata_kernel_json_str_types_Record_07f4e56f_kb3c672dc__nm_init) }

fn k_strata_kernel_json_str_types_Record_07f4e56f_kc7aa600e__nm_init() -> Arc<String> {
return Arc::new(String::from("\"version\":"));
}

pub fn k_strata_kernel_json_str_types_Record_07f4e56f_kc7aa600e() -> Arc<String> { __nm_konst(13444213467016454833u64, "k_strata_kernel_json_str_types_Record_07f4e56f_kc7aa600e", k_strata_kernel_json_str_types_Record_07f4e56f_kc7aa600e__nm_init) }

fn k_strata_kernel_json_str_types_Record_07f4e56f_kd7bdfcad__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_json_str_types_Record_07f4e56f_kd7bdfcad() -> Arc<String> { __nm_konst(7571530404756002227u64, "k_strata_kernel_json_str_types_Record_07f4e56f_kd7bdfcad", k_strata_kernel_json_str_types_Record_07f4e56f_kd7bdfcad__nm_init) }

fn k_strata_kernel_json_str_types_Record_07f4e56f_ke55dee18__nm_init() -> Arc<String> {
return Arc::new(String::from("\"id\":"));
}

pub fn k_strata_kernel_json_str_types_Record_07f4e56f_ke55dee18() -> Arc<String> { __nm_konst(2610200782231907585u64, "k_strata_kernel_json_str_types_Record_07f4e56f_ke55dee18", k_strata_kernel_json_str_types_Record_07f4e56f_ke55dee18__nm_init) }

pub fn k_strata_kernel_json_str_types_Timestamp_321239bf(mut a0: Tstrata_types_Timestamp) -> Arc<String> {
let mut t_0: Arc<dyn Fn(i64) -> Tstrata_types_Json> = (Arc::new(|_p0: i64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>);
t_0 = { (Arc::new(move |_a0: i64| -> Tstrata_types_Json { k_strata_kernel_json_i64_7274323c(_a0) }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>) };
return k_strata_kernel_json_str_via_a1ced0dd_u(t_0, a0.f_0);
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4(mut a0: Tstrata_types_Value) -> Arc<String> {
let mut v_0: u8 = 0u8;
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<dyn Fn(u8) -> Tstrata_types_Json> = (Arc::new(|_p0: u8| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u8) -> Tstrata_types_Json>);
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut v_6: i64 = 0i64;
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<dyn Fn(i64) -> Tstrata_types_Json> = (Arc::new(|_p0: i64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>);
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut v_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut v_18: i64 = 0i64;
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<dyn Fn(i64) -> Tstrata_types_Json> = (Arc::new(|_p0: i64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>);
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut v_24: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut v_29: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>);
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut r_35: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_35 = k_strata_kernel_json_str_types_Value_7f808bc4_k7daf507a();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_json_str_types_Value_7f808bc4_k5f258baa();
t_2 = { (Arc::new(move |_a0: u8| -> Tstrata_types_Json { k_strata_kernel_json_bool_34b91b0e(_a0) }) as Arc<dyn Fn(u8) -> Tstrata_types_Json>) };
t_3 = k_strata_kernel_json_str_via_eee8bc13_u(t_2, v_0);
t_4 = __nm_cat(t_1, &*{t_3});
t_5 = k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9();
r_35 = __nm_cat(t_4, &*{t_5});
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_6 = __f0;
t_7 = k_strata_kernel_json_str_types_Value_7f808bc4_k4bbd1022();
t_8 = { (Arc::new(move |_a0: i64| -> Tstrata_types_Json { k_strata_kernel_json_i64_7274323c(_a0) }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>) };
t_9 = k_strata_kernel_json_str_via_a1ced0dd_u(t_8, v_6);
t_10 = __nm_cat(t_7, &*{t_9});
t_11 = k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9();
r_35 = __nm_cat(t_10, &*{t_11});
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_12 = __f0;
t_13 = k_strata_kernel_json_str_types_Value_7f808bc4_ka283ddb8();
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_15 = k_strata_kernel_json_str_via_633b9aef_u(t_14, v_12);
t_16 = __nm_cat(t_13, &*{t_15});
t_17 = k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9();
r_35 = __nm_cat(t_16, &*{t_17});
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_18 = __f0;
t_19 = k_strata_kernel_json_str_types_Value_7f808bc4_keed2f8d3();
t_20 = { (Arc::new(move |_a0: i64| -> Tstrata_types_Json { k_strata_kernel_json_i64_7274323c(_a0) }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>) };
t_21 = k_strata_kernel_json_str_via_a1ced0dd_u(t_20, v_18);
t_22 = __nm_cat(t_19, &*{t_21});
t_23 = k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9();
r_35 = __nm_cat(t_22, &*{t_23});
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_24 = __f0;
t_25 = k_strata_kernel_json_str_types_Value_7f808bc4_k24bf2f50();
t_26 = k_strata_kernel_json_str_types_RecordId_d5579923(v_24);
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9();
r_35 = __nm_cat(t_27, &*{t_28});
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_29 = __f0;
t_30 = k_strata_kernel_json_str_types_Value_7f808bc4_k6a596c5d();
t_31 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<String> { k_strata_kernel_json_str_types_Value_7f808bc4(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>) };
t_32 = k_strata_kernel_json_str_array_aed2592a_u(t_31, v_29);
t_33 = __nm_cat(t_30, &*{t_32});
t_34 = k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9();
r_35 = __nm_cat(t_33, &*{t_34});
}
_ => {
__nm_trap();
}
}
}
return r_35;
}

fn k_strata_kernel_json_str_types_Value_7f808bc4_k24bf2f50__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Ref\":"));
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4_k24bf2f50() -> Arc<String> { __nm_konst(2378390376412681414u64, "k_strata_kernel_json_str_types_Value_7f808bc4_k24bf2f50", k_strata_kernel_json_str_types_Value_7f808bc4_k24bf2f50__nm_init) }

fn k_strata_kernel_json_str_types_Value_7f808bc4_k4bbd1022__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Int\":"));
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4_k4bbd1022() -> Arc<String> { __nm_konst(8084480939611942712u64, "k_strata_kernel_json_str_types_Value_7f808bc4_k4bbd1022", k_strata_kernel_json_str_types_Value_7f808bc4_k4bbd1022__nm_init) }

fn k_strata_kernel_json_str_types_Value_7f808bc4_k5f258baa__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Bool\":"));
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4_k5f258baa() -> Arc<String> { __nm_konst(11526070593122985082u64, "k_strata_kernel_json_str_types_Value_7f808bc4_k5f258baa", k_strata_kernel_json_str_types_Value_7f808bc4_k5f258baa__nm_init) }

fn k_strata_kernel_json_str_types_Value_7f808bc4_k6a596c5d__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"List\":"));
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4_k6a596c5d() -> Arc<String> { __nm_konst(8969620908974417894u64, "k_strata_kernel_json_str_types_Value_7f808bc4_k6a596c5d", k_strata_kernel_json_str_types_Value_7f808bc4_k6a596c5d__nm_init) }

fn k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9() -> Arc<String> { __nm_konst(3351785356904114327u64, "k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9", k_strata_kernel_json_str_types_Value_7f808bc4_k77520cd9__nm_init) }

fn k_strata_kernel_json_str_types_Value_7f808bc4_k7daf507a__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Null\""));
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4_k7daf507a() -> Arc<String> { __nm_konst(7054422578622704784u64, "k_strata_kernel_json_str_types_Value_7f808bc4_k7daf507a", k_strata_kernel_json_str_types_Value_7f808bc4_k7daf507a__nm_init) }

fn k_strata_kernel_json_str_types_Value_7f808bc4_ka283ddb8__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Str\":"));
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4_ka283ddb8() -> Arc<String> { __nm_konst(16970013816375018906u64, "k_strata_kernel_json_str_types_Value_7f808bc4_ka283ddb8", k_strata_kernel_json_str_types_Value_7f808bc4_ka283ddb8__nm_init) }

fn k_strata_kernel_json_str_types_Value_7f808bc4_keed2f8d3__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Time\":"));
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4_keed2f8d3() -> Arc<String> { __nm_konst(2625571476710534919u64, "k_strata_kernel_json_str_types_Value_7f808bc4_keed2f8d3", k_strata_kernel_json_str_types_Value_7f808bc4_keed2f8d3__nm_init) }

pub fn k_strata_kernel_json_str_via_557ae7ec_u(mut a0: Arc<dyn Fn(u64) -> Tstrata_types_Json>, mut a1: u64) -> Arc<String> {
let mut t_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_json_str_via_633b9aef_u(mut a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>, mut a1: Arc<String>) -> Arc<String> {
let mut t_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_json_str_via_a1ced0dd_u(mut a0: Arc<dyn Fn(i64) -> Tstrata_types_Json>, mut a1: i64) -> Arc<String> {
let mut t_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_json_str_via_eee8bc13_u(mut a0: Arc<dyn Fn(u8) -> Tstrata_types_Json>, mut a1: u8) -> Arc<String> {
let mut t_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_json_text_9f83c7e0(mut a0: Tstrata_types_Json) -> Arc<String> {
let mut t_0: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<u8>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_json_text_9f83c7e0_k1aca4643();
t_1 = k_strata_kernel_json_text_to_21d367a0_u(a0, t_0);
t_2 = k_std_unicode_bytes_of_93048f3a(t_1);
if (((((std::str::from_utf8(&*{t_2.clone()}).is_ok() as u8)) == (0u8)) as u8)) != 0 {
__nm_fail("strata.kernel.json.text", &*{Arc::new(String::from("str.ofBytes: not valid UTF-8"))});
} else {
}
return (match std::str::from_utf8(&*{t_2}) { Ok(__nm_s) => { __nm_alloc(__nm_s.len()); Arc::new(String::from(__nm_s)) }, Err(_) => __nm_trap() });
}

fn k_strata_kernel_json_text_9f83c7e0_k1aca4643__nm_init() -> Arc<Vec<u8>> {
return Arc::new(Vec::<u8>::new());
}

pub fn k_strata_kernel_json_text_9f83c7e0_k1aca4643() -> Arc<Vec<u8>> { __nm_konst(9004163288216368895u64, "k_strata_kernel_json_text_9f83c7e0_k1aca4643", k_strata_kernel_json_text_9f83c7e0_k1aca4643__nm_init) }

pub fn k_strata_kernel_json_text_to_21d367a0_u(mut a0: Tstrata_types_Json, mut a1: Arc<Vec<u8>>) -> Arc<Vec<u8>> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut v_2: u8 = 0u8;
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut r_7: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut v_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut v_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut v_13: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut r_26: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut x_27: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut v_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_29: Arc<Vec<Tstd_Tuple2_10f8778a>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_32: Tstd_Tuple2_10f8778a = Tstd_Tuple2_10f8778a::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: u8 = 0u8;
let mut t_41: u8 = 0u8;
let mut r_42: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut x_43: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut r_48: Arc<Vec<u8>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
t_0 = k_strata_kernel_json_text_to_21d367a0_u_ke9ee2d13();
t_1 = k_std_str_bytes_33c0a508(t_0);
r_48 = k_std_array_concat_83910b24_u(a1, t_1);
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_2 = __f0;
if (v_2) != 0 {
t_3 = k_strata_kernel_json_text_to_21d367a0_u_k7c3046c2();
t_4 = k_std_str_bytes_33c0a508(t_3);
r_7 = k_std_array_concat_83910b24_u(a1, t_4);
} else {
t_5 = k_strata_kernel_json_text_to_21d367a0_u_ke2f0247b();
t_6 = k_std_str_bytes_33c0a508(t_5);
r_7 = k_std_array_concat_83910b24_u(a1, t_6);
}
r_48 = r_7;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_8 = __f0;
t_9 = k_std_str_bytes_33c0a508(v_8);
r_48 = k_std_array_concat_83910b24_u(a1, t_9);
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_10 = __f0;
t_11 = { let mut __t = a1; let __v = 34u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_12 = k_strata_kernel_json_escape_to_a41e4b36_u(t_11, v_10);
r_48 = { let mut __t = t_12; let __v = 34u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_13 = __f0;
t_14 = { let mut __t = a1; let __v = 91u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_15 = t_14;
t_17 = 0u64;
t_18 = (v_13.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.json.text_to");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = v_13[__nm_ix(t_17)].clone();
t_20 = __nm_bofu((((t_15.len() as u64)) as u128));
t_21 = Big::S(1i64);
t_22 = __nm_bsub(t_20, t_21);
t_23 = __nm_bofu((((t_15.len() as u64)) as u128));
if (((__nm_blt(t_22.clone(), Big::S(0i64))) | (__nm_ble(t_23, t_22.clone())))) != 0 {
__nm_fail("strata.kernel.json.text_to", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_24 = t_15[__nm_ix(((__nm_btos(t_22)) as u64))].clone();
t_25 = (((t_24) == (91u8)) as u8);
if (t_25) != 0 {
r_26 = t_15;
} else {
r_26 = { let mut __t = t_15; let __v = 44u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
}
x_27 = r_26;
t_15 = k_strata_kernel_json_text_to_21d367a0_u(t_16, x_27);
t_17 = (t_17).wrapping_add(1u64);
}
r_48 = { let mut __t = t_15; let __v = 93u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_28 = __f0;
t_29 = k_std_map_entries_cdcfb600(v_28);
t_30 = { let mut __t = a1; let __v = 123u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_31 = t_30;
t_33 = 0u64;
t_34 = (t_29.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.json.text_to");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = t_29[__nm_ix(t_33)].clone();
t_36 = __nm_bofu((((t_31.len() as u64)) as u128));
t_37 = Big::S(1i64);
t_38 = __nm_bsub(t_36, t_37);
t_39 = __nm_bofu((((t_31.len() as u64)) as u128));
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (__nm_ble(t_39, t_38.clone())))) != 0 {
__nm_fail("strata.kernel.json.text_to", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_40 = t_31[__nm_ix(((__nm_btos(t_38)) as u64))].clone();
t_41 = (((t_40) == (123u8)) as u8);
if (t_41) != 0 {
r_42 = t_31;
} else {
r_42 = { let mut __t = t_31; let __v = 44u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
}
x_43 = r_42;
t_44 = { let mut __t = x_43; let __v = 34u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_45 = k_strata_kernel_json_escape_to_a41e4b36_u(t_44, t_32.f_0);
t_46 = { let mut __t = t_45; let __v = 34u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_47 = { let mut __t = t_46; let __v = 58u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_31 = k_strata_kernel_json_text_to_21d367a0_u(t_32.f_1, t_47);
t_33 = (t_33).wrapping_add(1u64);
}
r_48 = { let mut __t = t_31; let __v = 125u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_48;
}

fn k_strata_kernel_json_text_to_21d367a0_u_k7c3046c2__nm_init() -> Arc<String> {
return Arc::new(String::from("true"));
}

pub fn k_strata_kernel_json_text_to_21d367a0_u_k7c3046c2() -> Arc<String> { __nm_konst(1263713728776620451u64, "k_strata_kernel_json_text_to_21d367a0_u_k7c3046c2", k_strata_kernel_json_text_to_21d367a0_u_k7c3046c2__nm_init) }

fn k_strata_kernel_json_text_to_21d367a0_u_ke2f0247b__nm_init() -> Arc<String> {
return Arc::new(String::from("false"));
}

pub fn k_strata_kernel_json_text_to_21d367a0_u_ke2f0247b() -> Arc<String> { __nm_konst(11842756717179246242u64, "k_strata_kernel_json_text_to_21d367a0_u_ke2f0247b", k_strata_kernel_json_text_to_21d367a0_u_ke2f0247b__nm_init) }

fn k_strata_kernel_json_text_to_21d367a0_u_ke9ee2d13__nm_init() -> Arc<String> {
return Arc::new(String::from("null"));
}

pub fn k_strata_kernel_json_text_to_21d367a0_u_ke9ee2d13() -> Arc<String> { __nm_konst(16335713081178502093u64, "k_strata_kernel_json_text_to_21d367a0_u_ke9ee2d13", k_strata_kernel_json_text_to_21d367a0_u_ke9ee2d13__nm_init) }

pub fn k_strata_kernel_json_types_AgentPolicy_768f4c28(mut a0: Tstrata_types_AgentPolicy) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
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
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("approval")))) };
}

pub fn k_strata_kernel_json_types_AgentPolicy_768f4c28_k8ceb474a() -> Tstrata_types_Json { __nm_konst(7972350479640009284u64, "k_strata_kernel_json_types_AgentPolicy_768f4c28_k8ceb474a", k_strata_kernel_json_types_AgentPolicy_768f4c28_k8ceb474a__nm_init) }

fn k_strata_kernel_json_types_AgentPolicy_768f4c28_ka1df3bba__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("preview")))) };
}

pub fn k_strata_kernel_json_types_AgentPolicy_768f4c28_ka1df3bba() -> Tstrata_types_Json { __nm_konst(2783855619132504499u64, "k_strata_kernel_json_types_AgentPolicy_768f4c28_ka1df3bba", k_strata_kernel_json_types_AgentPolicy_768f4c28_ka1df3bba__nm_init) }

fn k_strata_kernel_json_types_AgentPolicy_768f4c28_ke629cdb1__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("deny")))) };
}

pub fn k_strata_kernel_json_types_AgentPolicy_768f4c28_ke629cdb1() -> Tstrata_types_Json { __nm_konst(10880040228126625402u64, "k_strata_kernel_json_types_AgentPolicy_768f4c28_ke629cdb1", k_strata_kernel_json_types_AgentPolicy_768f4c28_ke629cdb1__nm_init) }

fn k_strata_kernel_json_types_AgentPolicy_768f4c28_kfa579ba8__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("direct")))) };
}

pub fn k_strata_kernel_json_types_AgentPolicy_768f4c28_kfa579ba8() -> Tstrata_types_Json { __nm_konst(16527553820152265624u64, "k_strata_kernel_json_types_AgentPolicy_768f4c28_kfa579ba8", k_strata_kernel_json_types_AgentPolicy_768f4c28_kfa579ba8__nm_init) }

pub fn k_strata_kernel_json_types_AggregateDef_b87d28b2(mut a0: Tstrata_types_AggregateDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_16: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_27: u32 = 0u32;
let mut t_28: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_41: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut t_42: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_45: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_46: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_47: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_48: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_51: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_52: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_AggregateDef_b87d28b2_k98253ea1();
t_3 = k_strata_kernel_json_types_AggregateId_664294fe(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_AggregateDef_b87d28b2_k79c3fcf8();
t_7 = k_strata_kernel_json_types_AggregateKind_7a90d894(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_13 = x_8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_json_types_AggregateDef_b87d28b2_k22776540();
t_12 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_9);
r_13 = k_std_map_insert_a965dc39_u(t_10, x_8, t_11, t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_19 = x_14;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_15 = __f0;
t_16 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_17 = k_strata_kernel_json_types_AggregateDef_b87d28b2_k8a6477b0();
t_18 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_15);
r_19 = k_std_map_insert_a965dc39_u(t_16, x_14, t_17, t_18);
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_25 = x_20;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_21 = __f0;
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = k_strata_kernel_json_types_AggregateDef_b87d28b2_k120e553f();
t_24 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_21);
r_25 = k_std_map_insert_a965dc39_u(t_22, x_20, t_23, t_24);
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_31 = x_26;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_27 = __f0;
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_29 = k_strata_kernel_json_types_AggregateDef_b87d28b2_k251fb58b();
t_30 = k_strata_kernel_json_u32_b573195b(v_27);
r_31 = k_std_map_insert_a965dc39_u(t_28, x_26, t_29, t_30);
}
_ => {
__nm_trap();
}
}
}
x_32 = r_31;
t_33 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_34 = k_strata_kernel_json_types_AggregateDef_b87d28b2_k94a632ec();
t_35 = k_strata_kernel_json_bool_34b91b0e(a0.f_6);
x_36 = k_std_map_insert_a965dc39_u(t_33, x_32, t_34, t_35);
t_37 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_json_types_AggregateDef_b87d28b2_k0edf7627();
t_39 = k_strata_kernel_json_u32_b573195b(a0.f_7);
x_40 = k_std_map_insert_a965dc39_u(t_37, x_36, t_38, t_39);
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d2b846bf::C0 => {
r_45 = x_40;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_41 = __f0;
t_42 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_43 = k_strata_kernel_json_types_AggregateDef_b87d28b2_ka1f97acf();
t_44 = k_strata_kernel_json_types_TimeBucket_add7b2ff(v_41);
r_45 = k_std_map_insert_a965dc39_u(t_42, x_40, t_43, t_44);
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ff8609c::C0 => {
r_51 = x_46;
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_47 = __f0;
t_48 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_49 = k_strata_kernel_json_types_AggregateDef_b87d28b2_k095849a3();
t_50 = k_strata_kernel_json_types_SummaryDecl_98a3dcd7(v_47);
r_51 = k_std_map_insert_a965dc39_u(t_48, x_46, t_49, t_50);
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_52)) };
}

fn k_strata_kernel_json_types_AggregateDef_b87d28b2_k095849a3__nm_init() -> Arc<String> {
return Arc::new(String::from("maintained"));
}

pub fn k_strata_kernel_json_types_AggregateDef_b87d28b2_k095849a3() -> Arc<String> { __nm_konst(4407853639229625189u64, "k_strata_kernel_json_types_AggregateDef_b87d28b2_k095849a3", k_strata_kernel_json_types_AggregateDef_b87d28b2_k095849a3__nm_init) }

fn k_strata_kernel_json_types_AggregateDef_b87d28b2_k0edf7627__nm_init() -> Arc<String> {
return Arc::new(String::from("scan_bound"));
}

pub fn k_strata_kernel_json_types_AggregateDef_b87d28b2_k0edf7627() -> Arc<String> { __nm_konst(6945108493156976872u64, "k_strata_kernel_json_types_AggregateDef_b87d28b2_k0edf7627", k_strata_kernel_json_types_AggregateDef_b87d28b2_k0edf7627__nm_init) }

fn k_strata_kernel_json_types_AggregateDef_b87d28b2_k120e553f__nm_init() -> Arc<String> {
return Arc::new(String::from("group_by_second"));
}

pub fn k_strata_kernel_json_types_AggregateDef_b87d28b2_k120e553f() -> Arc<String> { __nm_konst(9253422179127765203u64, "k_strata_kernel_json_types_AggregateDef_b87d28b2_k120e553f", k_strata_kernel_json_types_AggregateDef_b87d28b2_k120e553f__nm_init) }

fn k_strata_kernel_json_types_AggregateDef_b87d28b2_k22776540__nm_init() -> Arc<String> {
return Arc::new(String::from("field"));
}

pub fn k_strata_kernel_json_types_AggregateDef_b87d28b2_k22776540() -> Arc<String> { __nm_konst(445249745918734532u64, "k_strata_kernel_json_types_AggregateDef_b87d28b2_k22776540", k_strata_kernel_json_types_AggregateDef_b87d28b2_k22776540__nm_init) }

fn k_strata_kernel_json_types_AggregateDef_b87d28b2_k251fb58b__nm_init() -> Arc<String> {
return Arc::new(String::from("n"));
}

pub fn k_strata_kernel_json_types_AggregateDef_b87d28b2_k251fb58b() -> Arc<String> { __nm_konst(11954995928481804509u64, "k_strata_kernel_json_types_AggregateDef_b87d28b2_k251fb58b", k_strata_kernel_json_types_AggregateDef_b87d28b2_k251fb58b__nm_init) }

fn k_strata_kernel_json_types_AggregateDef_b87d28b2_k79c3fcf8__nm_init() -> Arc<String> {
return Arc::new(String::from("kind"));
}

pub fn k_strata_kernel_json_types_AggregateDef_b87d28b2_k79c3fcf8() -> Arc<String> { __nm_konst(10354262098853567132u64, "k_strata_kernel_json_types_AggregateDef_b87d28b2_k79c3fcf8", k_strata_kernel_json_types_AggregateDef_b87d28b2_k79c3fcf8__nm_init) }

fn k_strata_kernel_json_types_AggregateDef_b87d28b2_k8a6477b0__nm_init() -> Arc<String> {
return Arc::new(String::from("group_by"));
}

pub fn k_strata_kernel_json_types_AggregateDef_b87d28b2_k8a6477b0() -> Arc<String> { __nm_konst(2941099867832785471u64, "k_strata_kernel_json_types_AggregateDef_b87d28b2_k8a6477b0", k_strata_kernel_json_types_AggregateDef_b87d28b2_k8a6477b0__nm_init) }

fn k_strata_kernel_json_types_AggregateDef_b87d28b2_k94a632ec__nm_init() -> Arc<String> {
return Arc::new(String::from("descending"));
}

pub fn k_strata_kernel_json_types_AggregateDef_b87d28b2_k94a632ec() -> Arc<String> { __nm_konst(14218173602756103088u64, "k_strata_kernel_json_types_AggregateDef_b87d28b2_k94a632ec", k_strata_kernel_json_types_AggregateDef_b87d28b2_k94a632ec__nm_init) }

fn k_strata_kernel_json_types_AggregateDef_b87d28b2_k98253ea1__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_types_AggregateDef_b87d28b2_k98253ea1() -> Arc<String> { __nm_konst(17819006500050362218u64, "k_strata_kernel_json_types_AggregateDef_b87d28b2_k98253ea1", k_strata_kernel_json_types_AggregateDef_b87d28b2_k98253ea1__nm_init) }

fn k_strata_kernel_json_types_AggregateDef_b87d28b2_ka1f97acf__nm_init() -> Arc<String> {
return Arc::new(String::from("bucket"));
}

pub fn k_strata_kernel_json_types_AggregateDef_b87d28b2_ka1f97acf() -> Arc<String> { __nm_konst(11450120896034032197u64, "k_strata_kernel_json_types_AggregateDef_b87d28b2_ka1f97acf", k_strata_kernel_json_types_AggregateDef_b87d28b2_ka1f97acf__nm_init) }

pub fn k_strata_kernel_json_types_AggregateId_664294fe(mut a0: Tstrata_types_AggregateId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_AggregateKind_7a90d894(mut a0: Tstrata_types_AggregateKind) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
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
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("sum")))) };
}

pub fn k_strata_kernel_json_types_AggregateKind_7a90d894_k090a4bf0() -> Tstrata_types_Json { __nm_konst(3369493311812478482u64, "k_strata_kernel_json_types_AggregateKind_7a90d894_k090a4bf0", k_strata_kernel_json_types_AggregateKind_7a90d894_k090a4bf0__nm_init) }

fn k_strata_kernel_json_types_AggregateKind_7a90d894_k5acb7246__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("maximum")))) };
}

pub fn k_strata_kernel_json_types_AggregateKind_7a90d894_k5acb7246() -> Tstrata_types_Json { __nm_konst(12920454238238644108u64, "k_strata_kernel_json_types_AggregateKind_7a90d894_k5acb7246", k_strata_kernel_json_types_AggregateKind_7a90d894_k5acb7246__nm_init) }

fn k_strata_kernel_json_types_AggregateKind_7a90d894_k614fe634__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("top")))) };
}

pub fn k_strata_kernel_json_types_AggregateKind_7a90d894_k614fe634() -> Tstrata_types_Json { __nm_konst(14085776396925407269u64, "k_strata_kernel_json_types_AggregateKind_7a90d894_k614fe634", k_strata_kernel_json_types_AggregateKind_7a90d894_k614fe634__nm_init) }

fn k_strata_kernel_json_types_AggregateKind_7a90d894_k6d438007__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("minimum")))) };
}

pub fn k_strata_kernel_json_types_AggregateKind_7a90d894_k6d438007() -> Tstrata_types_Json { __nm_konst(11141497301916846393u64, "k_strata_kernel_json_types_AggregateKind_7a90d894_k6d438007", k_strata_kernel_json_types_AggregateKind_7a90d894_k6d438007__nm_init) }

fn k_strata_kernel_json_types_AggregateKind_7a90d894_k7fc4c5b1__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("count")))) };
}

pub fn k_strata_kernel_json_types_AggregateKind_7a90d894_k7fc4c5b1() -> Tstrata_types_Json { __nm_konst(16025129470978551957u64, "k_strata_kernel_json_types_AggregateKind_7a90d894_k7fc4c5b1", k_strata_kernel_json_types_AggregateKind_7a90d894_k7fc4c5b1__nm_init) }

fn k_strata_kernel_json_types_AggregateKind_7a90d894_kbf73edfe__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("average")))) };
}

pub fn k_strata_kernel_json_types_AggregateKind_7a90d894_kbf73edfe() -> Tstrata_types_Json { __nm_konst(4066501111410391405u64, "k_strata_kernel_json_types_AggregateKind_7a90d894_kbf73edfe", k_strata_kernel_json_types_AggregateKind_7a90d894_kbf73edfe__nm_init) }

pub fn k_strata_kernel_json_types_ArithOp_14a2a37e(mut a0: Tstrata_types_ArithOp) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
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
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Mul")))) };
}

pub fn k_strata_kernel_json_types_ArithOp_14a2a37e_k0049d59c() -> Tstrata_types_Json { __nm_konst(7725871771938719734u64, "k_strata_kernel_json_types_ArithOp_14a2a37e_k0049d59c", k_strata_kernel_json_types_ArithOp_14a2a37e_k0049d59c__nm_init) }

fn k_strata_kernel_json_types_ArithOp_14a2a37e_k3246b134__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Sub")))) };
}

pub fn k_strata_kernel_json_types_ArithOp_14a2a37e_k3246b134() -> Tstrata_types_Json { __nm_konst(15001235620661355015u64, "k_strata_kernel_json_types_ArithOp_14a2a37e_k3246b134", k_strata_kernel_json_types_ArithOp_14a2a37e_k3246b134__nm_init) }

fn k_strata_kernel_json_types_ArithOp_14a2a37e_k7d274f72__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Add")))) };
}

pub fn k_strata_kernel_json_types_ArithOp_14a2a37e_k7d274f72() -> Tstrata_types_Json { __nm_konst(10876919509632647369u64, "k_strata_kernel_json_types_ArithOp_14a2a37e_k7d274f72", k_strata_kernel_json_types_ArithOp_14a2a37e_k7d274f72__nm_init) }

pub fn k_strata_kernel_json_types_BranchTest_f5c6328b(mut a0: Tstrata_types_BranchTest) -> Tstrata_types_Json {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut x_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_16: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_20: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_BranchTest::C0(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
t_3 = k_strata_kernel_json_types_BranchTest_f5c6328b_k3ae6a52f();
x_4 = k_std_map_empty_0cbb3f3c();
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_BranchTest_f5c6328b_k646f95b4();
t_7 = k_strata_kernel_json_str_a5e0b490(v_0);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
t_10 = k_std_map_insert_a965dc39_u(t_1, t_2, t_3, t_9);
r_22 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_10)) };
}
__nm_Tstrata_types_BranchTest::C1(__f0) => {
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_std_map_empty_0cbb3f3c();
t_14 = k_strata_kernel_json_types_BranchTest_f5c6328b_kdd4eb4d4();
x_15 = k_std_map_empty_0cbb3f3c();
t_16 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_17 = k_strata_kernel_json_types_BranchTest_f5c6328b_k09a07b5b();
t_18 = k_strata_kernel_json_types_Expr_91450e05(v_11);
x_19 = k_std_map_insert_a965dc39_u(t_16, x_15, t_17, t_18);
t_20 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_19)) };
t_21 = k_std_map_insert_a965dc39_u(t_12, t_13, t_14, t_20);
r_22 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_21)) };
}
_ => {
__nm_trap();
}
}
}
return r_22;
}

fn k_strata_kernel_json_types_BranchTest_f5c6328b_k09a07b5b__nm_init() -> Arc<String> {
return Arc::new(String::from("expr"));
}

pub fn k_strata_kernel_json_types_BranchTest_f5c6328b_k09a07b5b() -> Arc<String> { __nm_konst(7437219311920725292u64, "k_strata_kernel_json_types_BranchTest_f5c6328b_k09a07b5b", k_strata_kernel_json_types_BranchTest_f5c6328b_k09a07b5b__nm_init) }

fn k_strata_kernel_json_types_BranchTest_f5c6328b_k3ae6a52f__nm_init() -> Arc<String> {
return Arc::new(String::from("Found"));
}

pub fn k_strata_kernel_json_types_BranchTest_f5c6328b_k3ae6a52f() -> Arc<String> { __nm_konst(6599962456768659343u64, "k_strata_kernel_json_types_BranchTest_f5c6328b_k3ae6a52f", k_strata_kernel_json_types_BranchTest_f5c6328b_k3ae6a52f__nm_init) }

fn k_strata_kernel_json_types_BranchTest_f5c6328b_k646f95b4__nm_init() -> Arc<String> {
return Arc::new(String::from("binding"));
}

pub fn k_strata_kernel_json_types_BranchTest_f5c6328b_k646f95b4() -> Arc<String> { __nm_konst(5614988344795443520u64, "k_strata_kernel_json_types_BranchTest_f5c6328b_k646f95b4", k_strata_kernel_json_types_BranchTest_f5c6328b_k646f95b4__nm_init) }

fn k_strata_kernel_json_types_BranchTest_f5c6328b_kdd4eb4d4__nm_init() -> Arc<String> {
return Arc::new(String::from("Condition"));
}

pub fn k_strata_kernel_json_types_BranchTest_f5c6328b_kdd4eb4d4() -> Arc<String> { __nm_konst(13693495611524283095u64, "k_strata_kernel_json_types_BranchTest_f5c6328b_kdd4eb4d4", k_strata_kernel_json_types_BranchTest_f5c6328b_kdd4eb4d4__nm_init) }

pub fn k_strata_kernel_json_types_CmpOp_88f73682(mut a0: Tstrata_types_CmpOp) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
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
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Le")))) };
}

pub fn k_strata_kernel_json_types_CmpOp_88f73682_k05f42610() -> Tstrata_types_Json { __nm_konst(3942428127495953882u64, "k_strata_kernel_json_types_CmpOp_88f73682_k05f42610", k_strata_kernel_json_types_CmpOp_88f73682_k05f42610__nm_init) }

fn k_strata_kernel_json_types_CmpOp_88f73682_k172ad345__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Ge")))) };
}

pub fn k_strata_kernel_json_types_CmpOp_88f73682_k172ad345() -> Tstrata_types_Json { __nm_konst(16986213907423767468u64, "k_strata_kernel_json_types_CmpOp_88f73682_k172ad345", k_strata_kernel_json_types_CmpOp_88f73682_k172ad345__nm_init) }

fn k_strata_kernel_json_types_CmpOp_88f73682_k603071b9__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Gt")))) };
}

pub fn k_strata_kernel_json_types_CmpOp_88f73682_k603071b9() -> Tstrata_types_Json { __nm_konst(3408752214327514838u64, "k_strata_kernel_json_types_CmpOp_88f73682_k603071b9", k_strata_kernel_json_types_CmpOp_88f73682_k603071b9__nm_init) }

fn k_strata_kernel_json_types_CmpOp_88f73682_k8f134f14__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Ne")))) };
}

pub fn k_strata_kernel_json_types_CmpOp_88f73682_k8f134f14() -> Tstrata_types_Json { __nm_konst(9677980579934195319u64, "k_strata_kernel_json_types_CmpOp_88f73682_k8f134f14", k_strata_kernel_json_types_CmpOp_88f73682_k8f134f14__nm_init) }

fn k_strata_kernel_json_types_CmpOp_88f73682_k9cac7619__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Eq")))) };
}

pub fn k_strata_kernel_json_types_CmpOp_88f73682_k9cac7619() -> Tstrata_types_Json { __nm_konst(16476793132125957089u64, "k_strata_kernel_json_types_CmpOp_88f73682_k9cac7619", k_strata_kernel_json_types_CmpOp_88f73682_k9cac7619__nm_init) }

fn k_strata_kernel_json_types_CmpOp_88f73682_kb01c8ee1__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Lt")))) };
}

pub fn k_strata_kernel_json_types_CmpOp_88f73682_kb01c8ee1() -> Tstrata_types_Json { __nm_konst(12739325528073118212u64, "k_strata_kernel_json_types_CmpOp_88f73682_kb01c8ee1", k_strata_kernel_json_types_CmpOp_88f73682_kb01c8ee1__nm_init) }

pub fn k_strata_kernel_json_types_DurationUnit_59f13873(mut a0: Tstrata_types_DurationUnit) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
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
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Minutes")))) };
}

pub fn k_strata_kernel_json_types_DurationUnit_59f13873_k2fd02e88() -> Tstrata_types_Json { __nm_konst(49487444187907238u64, "k_strata_kernel_json_types_DurationUnit_59f13873_k2fd02e88", k_strata_kernel_json_types_DurationUnit_59f13873_k2fd02e88__nm_init) }

fn k_strata_kernel_json_types_DurationUnit_59f13873_k38d43dd9__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Hours")))) };
}

pub fn k_strata_kernel_json_types_DurationUnit_59f13873_k38d43dd9() -> Tstrata_types_Json { __nm_konst(9533208183219630995u64, "k_strata_kernel_json_types_DurationUnit_59f13873_k38d43dd9", k_strata_kernel_json_types_DurationUnit_59f13873_k38d43dd9__nm_init) }

fn k_strata_kernel_json_types_DurationUnit_59f13873_kd5358071__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Days")))) };
}

pub fn k_strata_kernel_json_types_DurationUnit_59f13873_kd5358071() -> Tstrata_types_Json { __nm_konst(17632482361423059792u64, "k_strata_kernel_json_types_DurationUnit_59f13873_kd5358071", k_strata_kernel_json_types_DurationUnit_59f13873_kd5358071__nm_init) }

pub fn k_strata_kernel_json_types_Expr_91450e05(mut a0: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_6: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_18: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_19: Arc<String> = Arc::new(String::new());
let mut v_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_25: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_27: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_30: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_38: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_39: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_40: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_41: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_46: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_47: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_50: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_51: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_52: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_53: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_56: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_57: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_58: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_59: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_60: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_63: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_64: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_65: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_68: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_69: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_72: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_73: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_74: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_75: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_76: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_77: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_78: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_79: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_80: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_81: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_82: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_83: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_86: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_87: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_88: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_89: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_90: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_91: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_92: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_93: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_94: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_97: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_98: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_99: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_100: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_103: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_105: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_106: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_109: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_112: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_113: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_116: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_117: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_118: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_119: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_120: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_121: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_123: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_124: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_125: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_128: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_129: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_130: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_131: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_132: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_133: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_134: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_135: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_136: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_139: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_140: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_141: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_142: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_145: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_146: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_147: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_148: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_151: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_152: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_153: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_154: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_155: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_156: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_157: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_160: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_161: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_162: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_163: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_164: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_165: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_166: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_167: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_168: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_169: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_170: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_171: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_172: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_173: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_174: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_175: Arc<String> = Arc::new(String::new());
let mut t_176: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_177: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_178: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_179: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_180: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_181: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_182: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_183: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_184: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_185: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_186: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_187: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_188: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_189: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_190: Arc<String> = Arc::new(String::new());
let mut t_191: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_192: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_193: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_194: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_195: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_196: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_197: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_198: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_199: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_200: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_201: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_202: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_203: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_206: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_207: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_208: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_209: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_210: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_211: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_212: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_213: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_214: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_215: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_216: Arc<String> = Arc::new(String::new());
let mut t_217: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_218: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_219: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_220: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_221: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_222: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_223: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_224: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_225: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_226: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_227: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_228: Arc<String> = Arc::new(String::new());
let mut t_229: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_230: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_231: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_232: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_233: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_234: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_235: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_236: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_237: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_238: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_241: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_242: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
t_3 = k_strata_kernel_json_types_Expr_91450e05_k6caa6fbc();
t_4 = k_strata_kernel_json_types_Value_9f8198f0(v_0);
t_5 = k_std_map_insert_a965dc39_u(t_1, t_2, t_3, t_4);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_5)) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_6 = __f0;
v_7 = __f1;
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_empty_0cbb3f3c();
t_10 = k_strata_kernel_json_types_Expr_91450e05_ke8538d9f();
t_11 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_12 = k_strata_kernel_json_types_Scope_465ae664(v_6);
t_13 = { let mut __t = t_11; let __v = t_12; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_14 = k_strata_kernel_json_str_a5e0b490(v_7);
t_15 = { let mut __t = t_13; let __v = t_14; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_15)) };
t_17 = k_std_map_insert_a965dc39_u(t_8, t_9, t_10, t_16);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_17)) };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_18 = __f0;
v_19 = __f1;
v_20 = __f2;
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_22 = k_std_map_empty_0cbb3f3c();
t_23 = k_strata_kernel_json_types_Expr_91450e05_kecfeb701();
t_24 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_25 = k_strata_kernel_json_types_Scope_465ae664(v_18);
t_26 = { let mut __t = t_24; let __v = t_25; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_27 = k_strata_kernel_json_str_a5e0b490(v_19);
t_28 = { let mut __t = t_26; let __v = t_27; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_29 = k_strata_kernel_json_str_a5e0b490(v_20);
t_30 = { let mut __t = t_28; let __v = t_29; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_30)) };
t_32 = k_std_map_insert_a965dc39_u(t_21, t_22, t_23, t_31);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_32)) };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_33 = __f0;
t_34 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_35 = k_std_map_empty_0cbb3f3c();
t_36 = k_strata_kernel_json_types_Expr_91450e05_kea4e97a4();
t_37 = k_strata_kernel_json_str_a5e0b490(v_33);
t_38 = k_std_map_insert_a965dc39_u(t_34, t_35, t_36, t_37);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_38)) };
}
__nm_Tstrata_types_Expr::C4 => {
r_242 = k_strata_kernel_json_types_Expr_91450e05_k490051a6();
}
__nm_Tstrata_types_Expr::C5 => {
r_242 = k_strata_kernel_json_types_Expr_91450e05_ke5ed4614();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_39 = __f0;
t_40 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_41 = k_std_map_empty_0cbb3f3c();
t_42 = k_strata_kernel_json_types_Expr_91450e05_kd3101c5f();
t_43 = k_strata_kernel_json_types_RoleId_1a2b3752(v_39);
t_44 = k_std_map_insert_a965dc39_u(t_40, t_41, t_42, t_43);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_44)) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_45 = __f0;
t_46 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_47 = k_std_map_empty_0cbb3f3c();
t_48 = k_strata_kernel_json_types_Expr_91450e05_k3c40cd6f();
t_49 = k_strata_kernel_json_types_Expr_91450e05(v_45);
t_50 = k_std_map_insert_a965dc39_u(t_46, t_47, t_48, t_49);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_50)) };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_51 = __f0;
t_52 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_53 = k_std_map_empty_0cbb3f3c();
t_54 = k_strata_kernel_json_types_Expr_91450e05_k49087a62();
t_55 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_56 = k_strata_kernel_json_array_98bedeb1_u(t_55, v_51);
t_57 = k_std_map_insert_a965dc39_u(t_52, t_53, t_54, t_56);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_57)) };
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_58 = __f0;
t_59 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_60 = k_std_map_empty_0cbb3f3c();
t_61 = k_strata_kernel_json_types_Expr_91450e05_kf8d48e63();
t_62 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_63 = k_strata_kernel_json_array_98bedeb1_u(t_62, v_58);
t_64 = k_std_map_insert_a965dc39_u(t_59, t_60, t_61, t_63);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_64)) };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_65 = __f0;
v_66 = __f1;
v_67 = __f2;
t_68 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_69 = k_std_map_empty_0cbb3f3c();
t_70 = k_strata_kernel_json_types_Expr_91450e05_k9ca6ca7b();
t_71 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_72 = k_strata_kernel_json_types_CmpOp_88f73682(v_65);
t_73 = { let mut __t = t_71; let __v = t_72; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_74 = k_strata_kernel_json_types_Expr_91450e05(v_66);
t_75 = { let mut __t = t_73; let __v = t_74; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_76 = k_strata_kernel_json_types_Expr_91450e05(v_67);
t_77 = { let mut __t = t_75; let __v = t_76; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_78 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_77)) };
t_79 = k_std_map_insert_a965dc39_u(t_68, t_69, t_70, t_78);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_79)) };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_80 = __f0;
v_81 = __f1;
t_82 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_83 = k_std_map_empty_0cbb3f3c();
t_84 = k_strata_kernel_json_types_Expr_91450e05_k65dda3ea();
t_85 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_86 = k_strata_kernel_json_types_Expr_91450e05(v_80);
t_87 = { let mut __t = t_85; let __v = t_86; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_88 = k_strata_kernel_json_types_Expr_91450e05(v_81);
t_89 = { let mut __t = t_87; let __v = t_88; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_90 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_89)) };
t_91 = k_std_map_insert_a965dc39_u(t_82, t_83, t_84, t_90);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_91)) };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_92 = __f0;
t_93 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_94 = k_std_map_empty_0cbb3f3c();
t_95 = k_strata_kernel_json_types_Expr_91450e05_k4c0a48bb();
t_96 = k_strata_kernel_json_types_Expr_91450e05(v_92);
t_97 = k_std_map_insert_a965dc39_u(t_93, t_94, t_95, t_96);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_97)) };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_98 = __f0;
t_99 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_100 = k_std_map_empty_0cbb3f3c();
t_101 = k_strata_kernel_json_types_Expr_91450e05_k72b79056();
t_102 = k_strata_kernel_json_types_Expr_91450e05(v_98);
t_103 = k_std_map_insert_a965dc39_u(t_99, t_100, t_101, t_102);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_103)) };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_104 = __f0;
t_105 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_106 = k_std_map_empty_0cbb3f3c();
t_107 = k_strata_kernel_json_types_Expr_91450e05_k6228755f();
t_108 = k_strata_kernel_json_types_Expr_91450e05(v_104);
t_109 = k_std_map_insert_a965dc39_u(t_105, t_106, t_107, t_108);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_109)) };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_110 = __f0;
v_111 = __f1;
t_112 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_113 = k_std_map_empty_0cbb3f3c();
t_114 = k_strata_kernel_json_types_Expr_91450e05_k1d5eedd3();
t_115 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_116 = k_strata_kernel_json_types_Expr_91450e05(v_110);
t_117 = { let mut __t = t_115; let __v = t_116; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_118 = k_strata_kernel_json_types_Expr_91450e05(v_111);
t_119 = { let mut __t = t_117; let __v = t_118; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_120 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_119)) };
t_121 = k_std_map_insert_a965dc39_u(t_112, t_113, t_114, t_120);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_121)) };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_122 = __f0;
v_123 = __f1;
t_124 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_125 = k_std_map_empty_0cbb3f3c();
t_126 = k_strata_kernel_json_types_Expr_91450e05_k3d17a1d9();
t_127 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_128 = k_strata_kernel_json_types_Expr_91450e05(v_122);
t_129 = { let mut __t = t_127; let __v = t_128; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_130 = k_strata_kernel_json_types_Expr_91450e05(v_123);
t_131 = { let mut __t = t_129; let __v = t_130; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_132 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_131)) };
t_133 = k_std_map_insert_a965dc39_u(t_124, t_125, t_126, t_132);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_133)) };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_134 = __f0;
t_135 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_136 = k_std_map_empty_0cbb3f3c();
t_137 = k_strata_kernel_json_types_Expr_91450e05_k45566112();
t_138 = k_strata_kernel_json_types_Expr_91450e05(v_134);
t_139 = k_std_map_insert_a965dc39_u(t_135, t_136, t_137, t_138);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_139)) };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_140 = __f0;
t_141 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_142 = k_std_map_empty_0cbb3f3c();
t_143 = k_strata_kernel_json_types_Expr_91450e05_k4681ae4b();
t_144 = k_strata_kernel_json_types_Expr_91450e05(v_140);
t_145 = k_std_map_insert_a965dc39_u(t_141, t_142, t_143, t_144);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_145)) };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_146 = __f0;
t_147 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_148 = k_std_map_empty_0cbb3f3c();
t_149 = k_strata_kernel_json_types_Expr_91450e05_k369993d1();
t_150 = k_strata_kernel_json_types_Expr_91450e05(v_146);
t_151 = k_std_map_insert_a965dc39_u(t_147, t_148, t_149, t_150);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_151)) };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_152 = __f0;
v_153 = __f1;
v_154 = __f2;
v_155 = __f3;
t_156 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_157 = k_std_map_empty_0cbb3f3c();
t_158 = k_strata_kernel_json_types_Expr_91450e05_kee8ad79a();
t_159 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_160 = k_strata_kernel_json_types_Expr_91450e05(v_152);
t_161 = { let mut __t = t_159; let __v = t_160; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_162 = k_strata_kernel_json_types_Expr_91450e05(v_153);
t_163 = { let mut __t = t_161; let __v = t_162; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_164 = k_strata_kernel_json_types_Expr_91450e05(v_154);
t_165 = { let mut __t = t_163; let __v = t_164; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_166 = k_strata_kernel_json_types_Expr_91450e05(v_155);
t_167 = { let mut __t = t_165; let __v = t_166; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_168 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_167)) };
t_169 = k_std_map_insert_a965dc39_u(t_156, t_157, t_158, t_168);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_169)) };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_170 = __f0;
v_171 = __f1;
v_172 = __f2;
t_173 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_174 = k_std_map_empty_0cbb3f3c();
t_175 = k_strata_kernel_json_types_Expr_91450e05_ke2397eda();
t_176 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_177 = k_strata_kernel_json_types_Expr_91450e05(v_170);
t_178 = { let mut __t = t_176; let __v = t_177; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_179 = k_strata_kernel_json_types_Expr_91450e05(v_171);
t_180 = { let mut __t = t_178; let __v = t_179; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_181 = k_strata_kernel_json_types_Expr_91450e05(v_172);
t_182 = { let mut __t = t_180; let __v = t_181; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_183 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_182)) };
t_184 = k_std_map_insert_a965dc39_u(t_173, t_174, t_175, t_183);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_184)) };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_185 = __f0;
v_186 = __f1;
v_187 = __f2;
t_188 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_189 = k_std_map_empty_0cbb3f3c();
t_190 = k_strata_kernel_json_types_Expr_91450e05_kd1ac5e87();
t_191 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_192 = k_strata_kernel_json_types_ArithOp_14a2a37e(v_185);
t_193 = { let mut __t = t_191; let __v = t_192; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_194 = k_strata_kernel_json_types_Expr_91450e05(v_186);
t_195 = { let mut __t = t_193; let __v = t_194; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_196 = k_strata_kernel_json_types_Expr_91450e05(v_187);
t_197 = { let mut __t = t_195; let __v = t_196; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_198 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_197)) };
t_199 = k_std_map_insert_a965dc39_u(t_188, t_189, t_190, t_198);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_199)) };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_200 = __f0;
v_201 = __f1;
t_202 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_203 = k_std_map_empty_0cbb3f3c();
t_204 = k_strata_kernel_json_types_Expr_91450e05_k8a0258be();
t_205 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_206 = k_strata_kernel_json_types_Expr_91450e05(v_200);
t_207 = { let mut __t = t_205; let __v = t_206; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_208 = k_strata_kernel_json_types_Expr_91450e05(v_201);
t_209 = { let mut __t = t_207; let __v = t_208; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_210 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_209)) };
t_211 = k_std_map_insert_a965dc39_u(t_202, t_203, t_204, t_210);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_211)) };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_212 = __f0;
v_213 = __f1;
t_214 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_215 = k_std_map_empty_0cbb3f3c();
t_216 = k_strata_kernel_json_types_Expr_91450e05_k0b02f939();
t_217 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_218 = k_strata_kernel_json_types_DurationUnit_59f13873(v_212);
t_219 = { let mut __t = t_217; let __v = t_218; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_220 = k_strata_kernel_json_types_Expr_91450e05(v_213);
t_221 = { let mut __t = t_219; let __v = t_220; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_222 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_221)) };
t_223 = k_std_map_insert_a965dc39_u(t_214, t_215, t_216, t_222);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_223)) };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_224 = __f0;
v_225 = __f1;
t_226 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_227 = k_std_map_empty_0cbb3f3c();
t_228 = k_strata_kernel_json_types_Expr_91450e05_kfff2dfcb();
t_229 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_230 = k_strata_kernel_json_types_Expr_91450e05(v_224);
t_231 = { let mut __t = t_229; let __v = t_230; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_232 = k_strata_kernel_json_types_Expr_91450e05(v_225);
t_233 = { let mut __t = t_231; let __v = t_232; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_234 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_233)) };
t_235 = k_std_map_insert_a965dc39_u(t_226, t_227, t_228, t_234);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_235)) };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_236 = __f0;
t_237 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_238 = k_std_map_empty_0cbb3f3c();
t_239 = k_strata_kernel_json_types_Expr_91450e05_k0c3e1ef2();
t_240 = k_strata_kernel_json_types_Expr_91450e05(v_236);
t_241 = k_std_map_insert_a965dc39_u(t_237, t_238, t_239, t_240);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_241)) };
}
_ => {
__nm_trap();
}
}
}
return r_242;
}

fn k_strata_kernel_json_types_Expr_91450e05_k0b02f939__nm_init() -> Arc<String> {
return Arc::new(String::from("Duration"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k0b02f939() -> Arc<String> { __nm_konst(12592397944489338269u64, "k_strata_kernel_json_types_Expr_91450e05_k0b02f939", k_strata_kernel_json_types_Expr_91450e05_k0b02f939__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k0c3e1ef2__nm_init() -> Arc<String> {
return Arc::new(String::from("Text"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k0c3e1ef2() -> Arc<String> { __nm_konst(18246901754992900234u64, "k_strata_kernel_json_types_Expr_91450e05_k0c3e1ef2", k_strata_kernel_json_types_Expr_91450e05_k0c3e1ef2__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k1d5eedd3__nm_init() -> Arc<String> {
return Arc::new(String::from("Contains"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k1d5eedd3() -> Arc<String> { __nm_konst(3228865505442231236u64, "k_strata_kernel_json_types_Expr_91450e05_k1d5eedd3", k_strata_kernel_json_types_Expr_91450e05_k1d5eedd3__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k369993d1__nm_init() -> Arc<String> {
return Arc::new(String::from("IsEmoji"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k369993d1() -> Arc<String> { __nm_konst(4516325561416333939u64, "k_strata_kernel_json_types_Expr_91450e05_k369993d1", k_strata_kernel_json_types_Expr_91450e05_k369993d1__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k3c40cd6f__nm_init() -> Arc<String> {
return Arc::new(String::from("Not"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k3c40cd6f() -> Arc<String> { __nm_konst(4760388509766851336u64, "k_strata_kernel_json_types_Expr_91450e05_k3c40cd6f", k_strata_kernel_json_types_Expr_91450e05_k3c40cd6f__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k3d17a1d9__nm_init() -> Arc<String> {
return Arc::new(String::from("StartsWith"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k3d17a1d9() -> Arc<String> { __nm_konst(14838921719085807608u64, "k_strata_kernel_json_types_Expr_91450e05_k3d17a1d9", k_strata_kernel_json_types_Expr_91450e05_k3d17a1d9__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k45566112__nm_init() -> Arc<String> {
return Arc::new(String::from("IsSlug"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k45566112() -> Arc<String> { __nm_konst(18242542799520264474u64, "k_strata_kernel_json_types_Expr_91450e05_k45566112", k_strata_kernel_json_types_Expr_91450e05_k45566112__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k4681ae4b__nm_init() -> Arc<String> {
return Arc::new(String::from("Graphemes"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k4681ae4b() -> Arc<String> { __nm_konst(5727349688354184022u64, "k_strata_kernel_json_types_Expr_91450e05_k4681ae4b", k_strata_kernel_json_types_Expr_91450e05_k4681ae4b__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k490051a6__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Now")))) };
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k490051a6() -> Tstrata_types_Json { __nm_konst(10799406359509469165u64, "k_strata_kernel_json_types_Expr_91450e05_k490051a6", k_strata_kernel_json_types_Expr_91450e05_k490051a6__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k49087a62__nm_init() -> Arc<String> {
return Arc::new(String::from("And"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k49087a62() -> Arc<String> { __nm_konst(587817827304380066u64, "k_strata_kernel_json_types_Expr_91450e05_k49087a62", k_strata_kernel_json_types_Expr_91450e05_k49087a62__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k4c0a48bb__nm_init() -> Arc<String> {
return Arc::new(String::from("IsNull"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k4c0a48bb() -> Arc<String> { __nm_konst(1584522630883294351u64, "k_strata_kernel_json_types_Expr_91450e05_k4c0a48bb", k_strata_kernel_json_types_Expr_91450e05_k4c0a48bb__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k6228755f__nm_init() -> Arc<String> {
return Arc::new(String::from("Lower"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k6228755f() -> Arc<String> { __nm_konst(4903056832298118590u64, "k_strata_kernel_json_types_Expr_91450e05_k6228755f", k_strata_kernel_json_types_Expr_91450e05_k6228755f__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k65dda3ea__nm_init() -> Arc<String> {
return Arc::new(String::from("In"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k65dda3ea() -> Arc<String> { __nm_konst(3935179441683756363u64, "k_strata_kernel_json_types_Expr_91450e05_k65dda3ea", k_strata_kernel_json_types_Expr_91450e05_k65dda3ea__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k6caa6fbc__nm_init() -> Arc<String> {
return Arc::new(String::from("Lit"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k6caa6fbc() -> Arc<String> { __nm_konst(7230343856205005378u64, "k_strata_kernel_json_types_Expr_91450e05_k6caa6fbc", k_strata_kernel_json_types_Expr_91450e05_k6caa6fbc__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k72b79056__nm_init() -> Arc<String> {
return Arc::new(String::from("Len"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k72b79056() -> Arc<String> { __nm_konst(522389381053804665u64, "k_strata_kernel_json_types_Expr_91450e05_k72b79056", k_strata_kernel_json_types_Expr_91450e05_k72b79056__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k8a0258be__nm_init() -> Arc<String> {
return Arc::new(String::from("MsBetween"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k8a0258be() -> Arc<String> { __nm_konst(7650508395744784497u64, "k_strata_kernel_json_types_Expr_91450e05_k8a0258be", k_strata_kernel_json_types_Expr_91450e05_k8a0258be__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k9a4f495c__nm_init() -> Arc<Vec<Tstrata_types_Json>> {
return Arc::new(Vec::<Tstrata_types_Json>::new());
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k9a4f495c() -> Arc<Vec<Tstrata_types_Json>> { __nm_konst(17737887868895741955u64, "k_strata_kernel_json_types_Expr_91450e05_k9a4f495c", k_strata_kernel_json_types_Expr_91450e05_k9a4f495c__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k9ca6ca7b__nm_init() -> Arc<String> {
return Arc::new(String::from("Cmp"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k9ca6ca7b() -> Arc<String> { __nm_konst(13501190433493744281u64, "k_strata_kernel_json_types_Expr_91450e05_k9ca6ca7b", k_strata_kernel_json_types_Expr_91450e05_k9ca6ca7b__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_kd1ac5e87__nm_init() -> Arc<String> {
return Arc::new(String::from("Arith"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_kd1ac5e87() -> Arc<String> { __nm_konst(13226991860458434286u64, "k_strata_kernel_json_types_Expr_91450e05_kd1ac5e87", k_strata_kernel_json_types_Expr_91450e05_kd1ac5e87__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_kd3101c5f__nm_init() -> Arc<String> {
return Arc::new(String::from("HasRole"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_kd3101c5f() -> Arc<String> { __nm_konst(4790715178812743867u64, "k_strata_kernel_json_types_Expr_91450e05_kd3101c5f", k_strata_kernel_json_types_Expr_91450e05_kd3101c5f__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_ke2397eda__nm_init() -> Arc<String> {
return Arc::new(String::from("If"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_ke2397eda() -> Arc<String> { __nm_konst(1349657225609060948u64, "k_strata_kernel_json_types_Expr_91450e05_ke2397eda", k_strata_kernel_json_types_Expr_91450e05_ke2397eda__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_ke5ed4614__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Principal")))) };
}

pub fn k_strata_kernel_json_types_Expr_91450e05_ke5ed4614() -> Tstrata_types_Json { __nm_konst(9656497049374362437u64, "k_strata_kernel_json_types_Expr_91450e05_ke5ed4614", k_strata_kernel_json_types_Expr_91450e05_ke5ed4614__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_ke8538d9f__nm_init() -> Arc<String> {
return Arc::new(String::from("Var"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_ke8538d9f() -> Arc<String> { __nm_konst(9536637838846121870u64, "k_strata_kernel_json_types_Expr_91450e05_ke8538d9f", k_strata_kernel_json_types_Expr_91450e05_ke8538d9f__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_kea4e97a4__nm_init() -> Arc<String> {
return Arc::new(String::from("Param"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_kea4e97a4() -> Arc<String> { __nm_konst(7335993668339511310u64, "k_strata_kernel_json_types_Expr_91450e05_kea4e97a4", k_strata_kernel_json_types_Expr_91450e05_kea4e97a4__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_kecfeb701__nm_init() -> Arc<String> {
return Arc::new(String::from("Through"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_kecfeb701() -> Arc<String> { __nm_konst(7668191430640254469u64, "k_strata_kernel_json_types_Expr_91450e05_kecfeb701", k_strata_kernel_json_types_Expr_91450e05_kecfeb701__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_kee8ad79a__nm_init() -> Arc<String> {
return Arc::new(String::from("AncestorOf"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_kee8ad79a() -> Arc<String> { __nm_konst(14816730956906015710u64, "k_strata_kernel_json_types_Expr_91450e05_kee8ad79a", k_strata_kernel_json_types_Expr_91450e05_kee8ad79a__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_kf8d48e63__nm_init() -> Arc<String> {
return Arc::new(String::from("Or"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_kf8d48e63() -> Arc<String> { __nm_konst(3812554501349270874u64, "k_strata_kernel_json_types_Expr_91450e05_kf8d48e63", k_strata_kernel_json_types_Expr_91450e05_kf8d48e63__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_kfff2dfcb__nm_init() -> Arc<String> {
return Arc::new(String::from("Concat"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_kfff2dfcb() -> Arc<String> { __nm_konst(11094470767197745182u64, "k_strata_kernel_json_types_Expr_91450e05_kfff2dfcb", k_strata_kernel_json_types_Expr_91450e05_kfff2dfcb__nm_init) }

pub fn k_strata_kernel_json_types_FieldId_83f6a6f5(mut a0: Tstrata_types_FieldId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6(mut a0: Tstrata_types_FieldType) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut x_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_16: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_22: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_23: u64 = 0u64;
let mut v_24: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_27: Arc<String> = Arc::new(String::new());
let mut x_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_29: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_32: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_33: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_34: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_37: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<dyn Fn(Tstrata_types_RenditionDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RenditionDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RenditionDef) -> Tstrata_types_Json>);
let mut t_41: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_42: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_43: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_45: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_45 = k_strata_kernel_json_types_FieldType_82f7fbc6_kd093d7bc();
}
__nm_Tstrata_types_FieldType::C1 => {
r_45 = k_strata_kernel_json_types_FieldType_82f7fbc6_k19a89af5();
}
__nm_Tstrata_types_FieldType::C2 => {
r_45 = k_strata_kernel_json_types_FieldType_82f7fbc6_k354e75d8();
}
__nm_Tstrata_types_FieldType::C3 => {
r_45 = k_strata_kernel_json_types_FieldType_82f7fbc6_kea87e3b9();
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_3 = k_std_map_empty_0cbb3f3c();
t_4 = k_strata_kernel_json_types_FieldType_82f7fbc6_kf55c6b3f();
x_5 = k_std_map_empty_0cbb3f3c();
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = k_strata_kernel_json_types_FieldType_82f7fbc6_kbd021e93();
t_8 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_0);
x_9 = k_std_map_insert_a965dc39_u(t_6, x_5, t_7, t_8);
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_json_types_FieldType_82f7fbc6_kdeb2f19b();
t_12 = k_strata_kernel_json_types_OnDelete_bfabd859(v_1);
x_13 = k_std_map_insert_a965dc39_u(t_10, x_9, t_11, t_12);
t_14 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_13)) };
t_15 = k_std_map_insert_a965dc39_u(t_2, t_3, t_4, t_14);
r_45 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_15)) };
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_16 = __f0;
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_18 = k_std_map_empty_0cbb3f3c();
t_19 = k_strata_kernel_json_types_FieldType_82f7fbc6_k7fcef9c5();
t_20 = k_strata_kernel_json_types_FieldType_82f7fbc6(v_16);
t_21 = k_std_map_insert_a965dc39_u(t_17, t_18, t_19, t_20);
r_45 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_21)) };
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_22 = __f0;
v_23 = __f1;
v_24 = __f2;
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_26 = k_std_map_empty_0cbb3f3c();
t_27 = k_strata_kernel_json_types_FieldType_82f7fbc6_k33fc8043();
x_28 = k_std_map_empty_0cbb3f3c();
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_30 = k_strata_kernel_json_types_FieldType_82f7fbc6_k6e1c672f();
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_32 = k_strata_kernel_json_array_fdd6fec1_u(t_31, v_22);
x_33 = k_std_map_insert_a965dc39_u(t_29, x_28, t_30, t_32);
t_34 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_35 = k_strata_kernel_json_types_FieldType_82f7fbc6_k13258d64();
t_36 = k_strata_kernel_json_u64_08c95e84(v_23);
x_37 = k_std_map_insert_a965dc39_u(t_34, x_33, t_35, t_36);
t_38 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_39 = k_strata_kernel_json_types_FieldType_82f7fbc6_kb64d1965();
t_40 = { (Arc::new(move |_a0: Tstrata_types_RenditionDef| -> Tstrata_types_Json { k_strata_kernel_json_types_RenditionDef_f7f4a015(_a0) }) as Arc<dyn Fn(Tstrata_types_RenditionDef) -> Tstrata_types_Json>) };
t_41 = k_strata_kernel_json_array_5146b9ca_u(t_40, v_24);
x_42 = k_std_map_insert_a965dc39_u(t_38, x_37, t_39, t_41);
t_43 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_42)) };
t_44 = k_std_map_insert_a965dc39_u(t_25, t_26, t_27, t_43);
r_45 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_44)) };
}
__nm_Tstrata_types_FieldType::C7 => {
r_45 = k_strata_kernel_json_types_FieldType_82f7fbc6_kcb056b11();
}
_ => {
__nm_trap();
}
}
}
return r_45;
}

fn k_strata_kernel_json_types_FieldType_82f7fbc6_k13258d64__nm_init() -> Arc<String> {
return Arc::new(String::from("max_bytes"));
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6_k13258d64() -> Arc<String> { __nm_konst(3444815243759757670u64, "k_strata_kernel_json_types_FieldType_82f7fbc6_k13258d64", k_strata_kernel_json_types_FieldType_82f7fbc6_k13258d64__nm_init) }

fn k_strata_kernel_json_types_FieldType_82f7fbc6_k19a89af5__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Int")))) };
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6_k19a89af5() -> Tstrata_types_Json { __nm_konst(438214340542052475u64, "k_strata_kernel_json_types_FieldType_82f7fbc6_k19a89af5", k_strata_kernel_json_types_FieldType_82f7fbc6_k19a89af5__nm_init) }

fn k_strata_kernel_json_types_FieldType_82f7fbc6_k33fc8043__nm_init() -> Arc<String> {
return Arc::new(String::from("File"));
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6_k33fc8043() -> Arc<String> { __nm_konst(5499341653513499099u64, "k_strata_kernel_json_types_FieldType_82f7fbc6_k33fc8043", k_strata_kernel_json_types_FieldType_82f7fbc6_k33fc8043__nm_init) }

fn k_strata_kernel_json_types_FieldType_82f7fbc6_k354e75d8__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Bool")))) };
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6_k354e75d8() -> Tstrata_types_Json { __nm_konst(12956708322006914740u64, "k_strata_kernel_json_types_FieldType_82f7fbc6_k354e75d8", k_strata_kernel_json_types_FieldType_82f7fbc6_k354e75d8__nm_init) }

fn k_strata_kernel_json_types_FieldType_82f7fbc6_k6e1c672f__nm_init() -> Arc<String> {
return Arc::new(String::from("media_types"));
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6_k6e1c672f() -> Arc<String> { __nm_konst(17698802635604318783u64, "k_strata_kernel_json_types_FieldType_82f7fbc6_k6e1c672f", k_strata_kernel_json_types_FieldType_82f7fbc6_k6e1c672f__nm_init) }

fn k_strata_kernel_json_types_FieldType_82f7fbc6_k7fcef9c5__nm_init() -> Arc<String> {
return Arc::new(String::from("List"));
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6_k7fcef9c5() -> Arc<String> { __nm_konst(7186282260606101388u64, "k_strata_kernel_json_types_FieldType_82f7fbc6_k7fcef9c5", k_strata_kernel_json_types_FieldType_82f7fbc6_k7fcef9c5__nm_init) }

fn k_strata_kernel_json_types_FieldType_82f7fbc6_kb64d1965__nm_init() -> Arc<String> {
return Arc::new(String::from("renditions"));
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6_kb64d1965() -> Arc<String> { __nm_konst(7188251593011669795u64, "k_strata_kernel_json_types_FieldType_82f7fbc6_kb64d1965", k_strata_kernel_json_types_FieldType_82f7fbc6_kb64d1965__nm_init) }

fn k_strata_kernel_json_types_FieldType_82f7fbc6_kbd021e93__nm_init() -> Arc<String> {
return Arc::new(String::from("target"));
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6_kbd021e93() -> Arc<String> { __nm_konst(12373890305750874555u64, "k_strata_kernel_json_types_FieldType_82f7fbc6_kbd021e93", k_strata_kernel_json_types_FieldType_82f7fbc6_kbd021e93__nm_init) }

fn k_strata_kernel_json_types_FieldType_82f7fbc6_kcb056b11__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Language")))) };
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6_kcb056b11() -> Tstrata_types_Json { __nm_konst(7937432960054282957u64, "k_strata_kernel_json_types_FieldType_82f7fbc6_kcb056b11", k_strata_kernel_json_types_FieldType_82f7fbc6_kcb056b11__nm_init) }

fn k_strata_kernel_json_types_FieldType_82f7fbc6_kd093d7bc__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Str")))) };
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6_kd093d7bc() -> Tstrata_types_Json { __nm_konst(9384013484543603799u64, "k_strata_kernel_json_types_FieldType_82f7fbc6_kd093d7bc", k_strata_kernel_json_types_FieldType_82f7fbc6_kd093d7bc__nm_init) }

fn k_strata_kernel_json_types_FieldType_82f7fbc6_kdeb2f19b__nm_init() -> Arc<String> {
return Arc::new(String::from("on_delete"));
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6_kdeb2f19b() -> Arc<String> { __nm_konst(15440703901337665512u64, "k_strata_kernel_json_types_FieldType_82f7fbc6_kdeb2f19b", k_strata_kernel_json_types_FieldType_82f7fbc6_kdeb2f19b__nm_init) }

fn k_strata_kernel_json_types_FieldType_82f7fbc6_kea87e3b9__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Time")))) };
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6_kea87e3b9() -> Tstrata_types_Json { __nm_konst(11685797228310415143u64, "k_strata_kernel_json_types_FieldType_82f7fbc6_kea87e3b9", k_strata_kernel_json_types_FieldType_82f7fbc6_kea87e3b9__nm_init) }

fn k_strata_kernel_json_types_FieldType_82f7fbc6_kf55c6b3f__nm_init() -> Arc<String> {
return Arc::new(String::from("Ref"));
}

pub fn k_strata_kernel_json_types_FieldType_82f7fbc6_kf55c6b3f() -> Arc<String> { __nm_konst(6798690010384826771u64, "k_strata_kernel_json_types_FieldType_82f7fbc6_kf55c6b3f", k_strata_kernel_json_types_FieldType_82f7fbc6_kf55c6b3f__nm_init) }

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7(mut a0: Tstrata_types_HeldChange) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_1: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_14: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>);
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_23: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_24: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_27: Arc<String> = Arc::new(String::new());
let mut x_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_29: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_37: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_38: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_39: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_40: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_41: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_42: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_43: Arc<String> = Arc::new(String::new());
let mut x_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_52: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_53: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_54: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_55: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_56: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_57: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_58: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_59: Arc<String> = Arc::new(String::new());
let mut x_60: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_61: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_64: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_65: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_68: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_69: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_70: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_71: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_72: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_73: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_74: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_75: Arc<String> = Arc::new(String::new());
let mut x_76: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_77: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_80: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_81: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_84: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_85: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_86: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_87: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_88: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_89: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_90: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_91: Arc<String> = Arc::new(String::new());
let mut x_92: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_93: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_96: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_97: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_100: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_101: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_102: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_103: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_104: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_105: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_106: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_107: Arc<String> = Arc::new(String::new());
let mut x_108: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_109: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_112: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_113: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_116: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_117: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_118: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_119: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_120: Arc<String> = Arc::new(String::new());
let mut v_121: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_122: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_123: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_124: Arc<String> = Arc::new(String::new());
let mut x_125: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_126: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_129: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_130: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_133: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_134: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_137: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_138: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_139: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_140: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_141: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_142: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_143: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_144: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_145: u64 = 0u64;
let mut t_146: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_147: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_148: Arc<String> = Arc::new(String::new());
let mut x_149: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_150: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_153: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_154: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_157: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_158: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json>);
let mut t_161: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_162: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_163: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>);
let mut t_166: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_167: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_168: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_169: Arc<String> = Arc::new(String::new());
let mut t_170: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_171: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_172: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_173: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_174: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_std_map_empty_0cbb3f3c();
t_5 = k_strata_kernel_json_types_HeldChange_dcea72e7_kbbcefa1c();
x_6 = k_std_map_empty_0cbb3f3c();
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_types_HeldChange_dcea72e7_k0e82ff8c();
t_9 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(v_0);
x_10 = k_std_map_insert_a965dc39_u(t_7, x_6, t_8, t_9);
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_types_HeldChange_dcea72e7_k4afff4e1();
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_14 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_15 = k_strata_kernel_json_map_089c358e_u(t_13, t_14, v_1);
x_16 = k_std_map_insert_a965dc39_u(t_11, x_10, t_12, t_15);
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_18 = k_strata_kernel_json_types_HeldChange_dcea72e7_kce58f8c6();
t_19 = k_strata_kernel_json_str_a5e0b490(v_2);
x_20 = k_std_map_insert_a965dc39_u(t_17, x_16, t_18, t_19);
t_21 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_20)) };
t_22 = k_std_map_insert_a965dc39_u(t_3, t_4, t_5, t_21);
r_174 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_22)) };
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
v_23 = __f0;
v_24 = __f1;
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_26 = k_std_map_empty_0cbb3f3c();
t_27 = k_strata_kernel_json_types_HeldChange_dcea72e7_k19f117c2();
x_28 = k_std_map_empty_0cbb3f3c();
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_30 = k_strata_kernel_json_types_HeldChange_dcea72e7_k035be309();
t_31 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_23);
x_32 = k_std_map_insert_a965dc39_u(t_29, x_28, t_30, t_31);
t_33 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_34 = k_strata_kernel_json_types_HeldChange_dcea72e7_k843ec8f9();
t_35 = k_strata_kernel_json_types_RoleId_1a2b3752(v_24);
x_36 = k_std_map_insert_a965dc39_u(t_33, x_32, t_34, t_35);
t_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_36)) };
t_38 = k_std_map_insert_a965dc39_u(t_25, t_26, t_27, t_37);
r_174 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_38)) };
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
v_39 = __f0;
v_40 = __f1;
t_41 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_42 = k_std_map_empty_0cbb3f3c();
t_43 = k_strata_kernel_json_types_HeldChange_dcea72e7_ka2ef1194();
x_44 = k_std_map_empty_0cbb3f3c();
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_strata_kernel_json_types_HeldChange_dcea72e7_k035be309();
t_47 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_39);
x_48 = k_std_map_insert_a965dc39_u(t_45, x_44, t_46, t_47);
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_strata_kernel_json_types_HeldChange_dcea72e7_k843ec8f9();
t_51 = k_strata_kernel_json_types_RoleId_1a2b3752(v_40);
x_52 = k_std_map_insert_a965dc39_u(t_49, x_48, t_50, t_51);
t_53 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_52)) };
t_54 = k_std_map_insert_a965dc39_u(t_41, t_42, t_43, t_53);
r_174 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_54)) };
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
v_55 = __f0;
v_56 = __f1;
t_57 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_58 = k_std_map_empty_0cbb3f3c();
t_59 = k_strata_kernel_json_types_HeldChange_dcea72e7_k98bb29f9();
x_60 = k_std_map_empty_0cbb3f3c();
t_61 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_62 = k_strata_kernel_json_types_HeldChange_dcea72e7_k7f304176();
t_63 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_55);
x_64 = k_std_map_insert_a965dc39_u(t_61, x_60, t_62, t_63);
t_65 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_66 = k_strata_kernel_json_types_HeldChange_dcea72e7_k843ec8f9();
t_67 = k_strata_kernel_json_types_RoleId_1a2b3752(v_56);
x_68 = k_std_map_insert_a965dc39_u(t_65, x_64, t_66, t_67);
t_69 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_68)) };
t_70 = k_std_map_insert_a965dc39_u(t_57, t_58, t_59, t_69);
r_174 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_70)) };
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
v_71 = __f0;
v_72 = __f1;
t_73 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_74 = k_std_map_empty_0cbb3f3c();
t_75 = k_strata_kernel_json_types_HeldChange_dcea72e7_k9176dc5c();
x_76 = k_std_map_empty_0cbb3f3c();
t_77 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_78 = k_strata_kernel_json_types_HeldChange_dcea72e7_k7f304176();
t_79 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_71);
x_80 = k_std_map_insert_a965dc39_u(t_77, x_76, t_78, t_79);
t_81 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_82 = k_strata_kernel_json_types_HeldChange_dcea72e7_k843ec8f9();
t_83 = k_strata_kernel_json_types_RoleId_1a2b3752(v_72);
x_84 = k_std_map_insert_a965dc39_u(t_81, x_80, t_82, t_83);
t_85 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_84)) };
t_86 = k_std_map_insert_a965dc39_u(t_73, t_74, t_75, t_85);
r_174 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_86)) };
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
v_87 = __f0;
v_88 = __f1;
t_89 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_90 = k_std_map_empty_0cbb3f3c();
t_91 = k_strata_kernel_json_types_HeldChange_dcea72e7_k0075848d();
x_92 = k_std_map_empty_0cbb3f3c();
t_93 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_94 = k_strata_kernel_json_types_HeldChange_dcea72e7_k7f304176();
t_95 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_87);
x_96 = k_std_map_insert_a965dc39_u(t_93, x_92, t_94, t_95);
t_97 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_98 = k_strata_kernel_json_types_HeldChange_dcea72e7_k035be309();
t_99 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_88);
x_100 = k_std_map_insert_a965dc39_u(t_97, x_96, t_98, t_99);
t_101 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_100)) };
t_102 = k_std_map_insert_a965dc39_u(t_89, t_90, t_91, t_101);
r_174 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_102)) };
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
v_103 = __f0;
v_104 = __f1;
t_105 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_106 = k_std_map_empty_0cbb3f3c();
t_107 = k_strata_kernel_json_types_HeldChange_dcea72e7_keb5dd684();
x_108 = k_std_map_empty_0cbb3f3c();
t_109 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_110 = k_strata_kernel_json_types_HeldChange_dcea72e7_k7f304176();
t_111 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_103);
x_112 = k_std_map_insert_a965dc39_u(t_109, x_108, t_110, t_111);
t_113 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_114 = k_strata_kernel_json_types_HeldChange_dcea72e7_k035be309();
t_115 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_104);
x_116 = k_std_map_insert_a965dc39_u(t_113, x_112, t_114, t_115);
t_117 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_116)) };
t_118 = k_std_map_insert_a965dc39_u(t_105, t_106, t_107, t_117);
r_174 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_118)) };
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
v_119 = __f0;
v_120 = __f1;
v_121 = __f2;
t_122 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_123 = k_std_map_empty_0cbb3f3c();
t_124 = k_strata_kernel_json_types_HeldChange_dcea72e7_k12de358f();
x_125 = k_std_map_empty_0cbb3f3c();
t_126 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_127 = k_strata_kernel_json_types_HeldChange_dcea72e7_k32fd4d29();
t_128 = k_strata_kernel_json_types_InvitationId_50323595(v_119);
x_129 = k_std_map_insert_a965dc39_u(t_126, x_125, t_127, t_128);
t_130 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_131 = k_strata_kernel_json_types_HeldChange_dcea72e7_kaf668026();
t_132 = k_strata_kernel_json_str_a5e0b490(v_120);
x_133 = k_std_map_insert_a965dc39_u(t_130, x_129, t_131, t_132);
t_134 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_135 = k_strata_kernel_json_types_HeldChange_dcea72e7_k8802f237();
t_136 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_137 = k_strata_kernel_json_set_31bb4736_u(t_136, v_121);
x_138 = k_std_map_insert_a965dc39_u(t_134, x_133, t_135, t_137);
t_139 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_138)) };
t_140 = k_std_map_insert_a965dc39_u(t_122, t_123, t_124, t_139);
r_174 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_140)) };
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
v_141 = __f0;
v_142 = __f1;
v_143 = __f2;
v_144 = __f3;
v_145 = __f4;
t_146 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_147 = k_std_map_empty_0cbb3f3c();
t_148 = k_strata_kernel_json_types_HeldChange_dcea72e7_ka9920d78();
x_149 = k_std_map_empty_0cbb3f3c();
t_150 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_151 = k_strata_kernel_json_types_HeldChange_dcea72e7_kaf0c7366();
t_152 = k_strata_kernel_json_types_SettingId_1233f38a(v_141);
x_153 = k_std_map_insert_a965dc39_u(t_150, x_149, t_151, t_152);
t_154 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_155 = k_strata_kernel_json_types_HeldChange_dcea72e7_k36e76270();
t_156 = k_strata_kernel_json_types_SettingLevel_3fd15606(v_142);
x_157 = k_std_map_insert_a965dc39_u(t_154, x_153, t_155, t_156);
t_158 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_159 = k_strata_kernel_json_types_HeldChange_dcea72e7_k7f304176();
t_160 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Tstrata_types_Json { k_strata_kernel_json_types_TeamId_a4d4d83e(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json>) };
t_161 = k_strata_kernel_json_option_1b2c3a45_u(t_160, v_143);
x_162 = k_std_map_insert_a965dc39_u(t_158, x_157, t_159, t_161);
t_163 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_164 = k_strata_kernel_json_types_HeldChange_dcea72e7_k3c86b15a();
t_165 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_166 = k_strata_kernel_json_option_8fb20fcc_u(t_165, v_144);
x_167 = k_std_map_insert_a965dc39_u(t_163, x_162, t_164, t_166);
t_168 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_169 = k_strata_kernel_json_types_HeldChange_dcea72e7_k0a6c7b64();
t_170 = k_strata_kernel_json_u64_08c95e84(v_145);
x_171 = k_std_map_insert_a965dc39_u(t_168, x_167, t_169, t_170);
t_172 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_171)) };
t_173 = k_std_map_insert_a965dc39_u(t_146, t_147, t_148, t_172);
r_174 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_173)) };
}
_ => {
__nm_trap();
}
}
}
return r_174;
}

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k0075848d__nm_init() -> Arc<String> {
return Arc::new(String::from("AddTeamMember"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k0075848d() -> Arc<String> { __nm_konst(15286524046059176248u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k0075848d", k_strata_kernel_json_types_HeldChange_dcea72e7_k0075848d__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k035be309__nm_init() -> Arc<String> {
return Arc::new(String::from("principal"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k035be309() -> Arc<String> { __nm_konst(9619609333218880581u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k035be309", k_strata_kernel_json_types_HeldChange_dcea72e7_k035be309__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k0a6c7b64__nm_init() -> Arc<String> {
return Arc::new(String::from("expected_revision"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k0a6c7b64() -> Arc<String> { __nm_konst(7506872364393281599u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k0a6c7b64", k_strata_kernel_json_types_HeldChange_dcea72e7_k0a6c7b64__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k0e82ff8c__nm_init() -> Arc<String> {
return Arc::new(String::from("operation"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k0e82ff8c() -> Arc<String> { __nm_konst(13835814317221298756u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k0e82ff8c", k_strata_kernel_json_types_HeldChange_dcea72e7_k0e82ff8c__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k12de358f__nm_init() -> Arc<String> {
return Arc::new(String::from("CreateInvitation"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k12de358f() -> Arc<String> { __nm_konst(3970097839932699401u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k12de358f", k_strata_kernel_json_types_HeldChange_dcea72e7_k12de358f__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k19f117c2__nm_init() -> Arc<String> {
return Arc::new(String::from("AssignRole"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k19f117c2() -> Arc<String> { __nm_konst(9779844973235307283u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k19f117c2", k_strata_kernel_json_types_HeldChange_dcea72e7_k19f117c2__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k32fd4d29__nm_init() -> Arc<String> {
return Arc::new(String::from("invitation"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k32fd4d29() -> Arc<String> { __nm_konst(8072183335619402799u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k32fd4d29", k_strata_kernel_json_types_HeldChange_dcea72e7_k32fd4d29__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k36e76270__nm_init() -> Arc<String> {
return Arc::new(String::from("level"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k36e76270() -> Arc<String> { __nm_konst(16537901574640829346u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k36e76270", k_strata_kernel_json_types_HeldChange_dcea72e7_k36e76270__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k3c86b15a__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k3c86b15a() -> Arc<String> { __nm_konst(6867241905741560883u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k3c86b15a", k_strata_kernel_json_types_HeldChange_dcea72e7_k3c86b15a__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k4afff4e1__nm_init() -> Arc<String> {
return Arc::new(String::from("inputs"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k4afff4e1() -> Arc<String> { __nm_konst(15179213111088266618u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k4afff4e1", k_strata_kernel_json_types_HeldChange_dcea72e7_k4afff4e1__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k7f304176__nm_init() -> Arc<String> {
return Arc::new(String::from("team"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k7f304176() -> Arc<String> { __nm_konst(6382140632072630081u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k7f304176", k_strata_kernel_json_types_HeldChange_dcea72e7_k7f304176__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k843ec8f9__nm_init() -> Arc<String> {
return Arc::new(String::from("role"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k843ec8f9() -> Arc<String> { __nm_konst(12980568151214655143u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k843ec8f9", k_strata_kernel_json_types_HeldChange_dcea72e7_k843ec8f9__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k8802f237__nm_init() -> Arc<String> {
return Arc::new(String::from("roles"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k8802f237() -> Arc<String> { __nm_konst(7000456062515702128u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k8802f237", k_strata_kernel_json_types_HeldChange_dcea72e7_k8802f237__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k9176dc5c__nm_init() -> Arc<String> {
return Arc::new(String::from("RevokeTeamRole"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k9176dc5c() -> Arc<String> { __nm_konst(4500981715618421397u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k9176dc5c", k_strata_kernel_json_types_HeldChange_dcea72e7_k9176dc5c__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k98bb29f9__nm_init() -> Arc<String> {
return Arc::new(String::from("AssignTeamRole"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k98bb29f9() -> Arc<String> { __nm_konst(5688551725403179120u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k98bb29f9", k_strata_kernel_json_types_HeldChange_dcea72e7_k98bb29f9__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_ka2ef1194__nm_init() -> Arc<String> {
return Arc::new(String::from("RevokeRole"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_ka2ef1194() -> Arc<String> { __nm_konst(4143822802329874070u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_ka2ef1194", k_strata_kernel_json_types_HeldChange_dcea72e7_ka2ef1194__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_ka9920d78__nm_init() -> Arc<String> {
return Arc::new(String::from("WriteSetting"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_ka9920d78() -> Arc<String> { __nm_konst(14045159228251616019u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_ka9920d78", k_strata_kernel_json_types_HeldChange_dcea72e7_ka9920d78__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_kaf0c7366__nm_init() -> Arc<String> {
return Arc::new(String::from("setting"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_kaf0c7366() -> Arc<String> { __nm_konst(5828997325024058877u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_kaf0c7366", k_strata_kernel_json_types_HeldChange_dcea72e7_kaf0c7366__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_kaf668026__nm_init() -> Arc<String> {
return Arc::new(String::from("address"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_kaf668026() -> Arc<String> { __nm_konst(8231571008806864297u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_kaf668026", k_strata_kernel_json_types_HeldChange_dcea72e7_kaf668026__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_kbbcefa1c__nm_init() -> Arc<String> {
return Arc::new(String::from("InvokeOperation"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_kbbcefa1c() -> Arc<String> { __nm_konst(14571381611686644077u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_kbbcefa1c", k_strata_kernel_json_types_HeldChange_dcea72e7_kbbcefa1c__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_kce58f8c6__nm_init() -> Arc<String> {
return Arc::new(String::from("idempotency_key"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_kce58f8c6() -> Arc<String> { __nm_konst(1839981344862339230u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_kce58f8c6", k_strata_kernel_json_types_HeldChange_dcea72e7_kce58f8c6__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_keb5dd684__nm_init() -> Arc<String> {
return Arc::new(String::from("RemoveTeamMember"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_keb5dd684() -> Arc<String> { __nm_konst(10814584126048109347u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_keb5dd684", k_strata_kernel_json_types_HeldChange_dcea72e7_keb5dd684__nm_init) }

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
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_13: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k38adb3d8();
t_3 = k_strata_kernel_json_types_LedgerOwner_9fcaea3f(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k693193d5();
t_7 = k_strata_kernel_json_types_LedgerUnit_249374ef(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k1500d1cb();
t_11 = k_strata_kernel_json_types_LedgerAmount_1efd98bb(a0.f_2);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_11);
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19a690c6::C0 => {
r_17 = x_12;
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_types_LedgerLeg_ef2c6e83_kb2a88d96();
t_16 = k_strata_kernel_json_types_LedgerScope_03c7b463(v_13);
r_17 = k_std_map_insert_a965dc39_u(t_14, x_12, t_15, t_16);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_18)) };
}

fn k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k1500d1cb__nm_init() -> Arc<String> {
return Arc::new(String::from("amount"));
}

pub fn k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k1500d1cb() -> Arc<String> { __nm_konst(4056535407943883331u64, "k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k1500d1cb", k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k1500d1cb__nm_init) }

fn k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k38adb3d8__nm_init() -> Arc<String> {
return Arc::new(String::from("owner"));
}

pub fn k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k38adb3d8() -> Arc<String> { __nm_konst(313589295799652376u64, "k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k38adb3d8", k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k38adb3d8__nm_init) }

fn k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k693193d5__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k693193d5() -> Arc<String> { __nm_konst(1212961102905573434u64, "k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k693193d5", k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k693193d5__nm_init) }

fn k_strata_kernel_json_types_LedgerLeg_ef2c6e83_kb2a88d96__nm_init() -> Arc<String> {
return Arc::new(String::from("scope"));
}

pub fn k_strata_kernel_json_types_LedgerLeg_ef2c6e83_kb2a88d96() -> Arc<String> { __nm_konst(7262044876147265711u64, "k_strata_kernel_json_types_LedgerLeg_ef2c6e83_kb2a88d96", k_strata_kernel_json_types_LedgerLeg_ef2c6e83_kb2a88d96__nm_init) }

pub fn k_strata_kernel_json_types_LedgerOwner_9fcaea3f(mut a0: Tstrata_types_LedgerOwner) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_11: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut x_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_16: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_20: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
t_3 = k_strata_kernel_json_types_LedgerOwner_9fcaea3f_k2d0b0d4b();
x_4 = k_std_map_empty_0cbb3f3c();
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_LedgerOwner_9fcaea3f_k2d0b0d4b();
t_7 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_0);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
t_10 = k_std_map_insert_a965dc39_u(t_1, t_2, t_3, t_9);
r_22 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_10)) };
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_std_map_empty_0cbb3f3c();
t_14 = k_strata_kernel_json_types_LedgerOwner_9fcaea3f_k9516f0ca();
x_15 = k_std_map_empty_0cbb3f3c();
t_16 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_17 = k_strata_kernel_json_types_LedgerOwner_9fcaea3f_k9516f0ca();
t_18 = k_strata_kernel_json_types_LedgerPoolName_3dad6675(v_11);
x_19 = k_std_map_insert_a965dc39_u(t_16, x_15, t_17, t_18);
t_20 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_19)) };
t_21 = k_std_map_insert_a965dc39_u(t_12, t_13, t_14, t_20);
r_22 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_21)) };
}
_ => {
__nm_trap();
}
}
}
return r_22;
}

fn k_strata_kernel_json_types_LedgerOwner_9fcaea3f_k2d0b0d4b__nm_init() -> Arc<String> {
return Arc::new(String::from("principal"));
}

pub fn k_strata_kernel_json_types_LedgerOwner_9fcaea3f_k2d0b0d4b() -> Arc<String> { __nm_konst(18042005785927748184u64, "k_strata_kernel_json_types_LedgerOwner_9fcaea3f_k2d0b0d4b", k_strata_kernel_json_types_LedgerOwner_9fcaea3f_k2d0b0d4b__nm_init) }

fn k_strata_kernel_json_types_LedgerOwner_9fcaea3f_k9516f0ca__nm_init() -> Arc<String> {
return Arc::new(String::from("pool"));
}

pub fn k_strata_kernel_json_types_LedgerOwner_9fcaea3f_k9516f0ca() -> Arc<String> { __nm_konst(4584419960468205484u64, "k_strata_kernel_json_types_LedgerOwner_9fcaea3f_k9516f0ca", k_strata_kernel_json_types_LedgerOwner_9fcaea3f_k9516f0ca__nm_init) }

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
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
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
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("SetNull")))) };
}

pub fn k_strata_kernel_json_types_OnDelete_bfabd859_ka2af86b2() -> Tstrata_types_Json { __nm_konst(1971271227185371826u64, "k_strata_kernel_json_types_OnDelete_bfabd859_ka2af86b2", k_strata_kernel_json_types_OnDelete_bfabd859_ka2af86b2__nm_init) }

fn k_strata_kernel_json_types_OnDelete_bfabd859_kedbf8dc4__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Restrict")))) };
}

pub fn k_strata_kernel_json_types_OnDelete_bfabd859_kedbf8dc4() -> Tstrata_types_Json { __nm_konst(9292319815152333908u64, "k_strata_kernel_json_types_OnDelete_bfabd859_kedbf8dc4", k_strata_kernel_json_types_OnDelete_bfabd859_kedbf8dc4__nm_init) }

pub fn k_strata_kernel_json_types_OperationSettin_d76f5ae6(mut a0: Tstrata_types_OperationSettingLevel) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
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
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("tenant")))) };
}

pub fn k_strata_kernel_json_types_OperationSettin_d76f5ae6_k5075ca79() -> Tstrata_types_Json { __nm_konst(15860552469397126142u64, "k_strata_kernel_json_types_OperationSettin_d76f5ae6_k5075ca79", k_strata_kernel_json_types_OperationSettin_d76f5ae6_k5075ca79__nm_init) }

fn k_strata_kernel_json_types_OperationSettin_d76f5ae6_k92d0e3e5__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("person")))) };
}

pub fn k_strata_kernel_json_types_OperationSettin_d76f5ae6_k92d0e3e5() -> Tstrata_types_Json { __nm_konst(17206993829272025884u64, "k_strata_kernel_json_types_OperationSettin_d76f5ae6_k92d0e3e5", k_strata_kernel_json_types_OperationSettin_d76f5ae6_k92d0e3e5__nm_init) }

pub fn k_strata_kernel_json_types_PrincipalId_5e3136ca(mut a0: Tstrata_types_PrincipalId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_RecordId_5bd2d2d8(mut a0: Tstrata_types_RecordId) -> Tstrata_types_Json {
return k_strata_kernel_json_u64_08c95e84(a0.f_0);
}

pub fn k_strata_kernel_json_types_RenditionDef_f7f4a015(mut a0: Tstrata_types_RenditionDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_RenditionDef_f7f4a015_k22447c12();
t_3 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_RenditionDef_f7f4a015_ke578269d();
t_7 = k_strata_kernel_json_u32_b573195b(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_RenditionDef_f7f4a015_k0c29142c();
t_11 = k_strata_kernel_json_u32_b573195b(a0.f_2);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_11);
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_RenditionDef_f7f4a015_k31f8a554();
t_15 = k_strata_kernel_json_str_a5e0b490(a0.f_3);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, t_14, t_15);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
}

fn k_strata_kernel_json_types_RenditionDef_f7f4a015_k0c29142c__nm_init() -> Arc<String> {
return Arc::new(String::from("height"));
}

pub fn k_strata_kernel_json_types_RenditionDef_f7f4a015_k0c29142c() -> Arc<String> { __nm_konst(7966320968716756789u64, "k_strata_kernel_json_types_RenditionDef_f7f4a015_k0c29142c", k_strata_kernel_json_types_RenditionDef_f7f4a015_k0c29142c__nm_init) }

fn k_strata_kernel_json_types_RenditionDef_f7f4a015_k22447c12__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_kernel_json_types_RenditionDef_f7f4a015_k22447c12() -> Arc<String> { __nm_konst(9963348379620740112u64, "k_strata_kernel_json_types_RenditionDef_f7f4a015_k22447c12", k_strata_kernel_json_types_RenditionDef_f7f4a015_k22447c12__nm_init) }

fn k_strata_kernel_json_types_RenditionDef_f7f4a015_k31f8a554__nm_init() -> Arc<String> {
return Arc::new(String::from("format"));
}

pub fn k_strata_kernel_json_types_RenditionDef_f7f4a015_k31f8a554() -> Arc<String> { __nm_konst(8645284463834031019u64, "k_strata_kernel_json_types_RenditionDef_f7f4a015_k31f8a554", k_strata_kernel_json_types_RenditionDef_f7f4a015_k31f8a554__nm_init) }

fn k_strata_kernel_json_types_RenditionDef_f7f4a015_ke578269d__nm_init() -> Arc<String> {
return Arc::new(String::from("width"));
}

pub fn k_strata_kernel_json_types_RenditionDef_f7f4a015_ke578269d() -> Arc<String> { __nm_konst(14031042671034361394u64, "k_strata_kernel_json_types_RenditionDef_f7f4a015_ke578269d", k_strata_kernel_json_types_RenditionDef_f7f4a015_ke578269d__nm_init) }

pub fn k_strata_kernel_json_types_RoleId_1a2b3752(mut a0: Tstrata_types_RoleId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_Scope_465ae664(mut a0: Tstrata_types_Scope) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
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
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Old")))) };
}

pub fn k_strata_kernel_json_types_Scope_465ae664_k27df194d() -> Tstrata_types_Json { __nm_konst(15024019772620024325u64, "k_strata_kernel_json_types_Scope_465ae664_k27df194d", k_strata_kernel_json_types_Scope_465ae664_k27df194d__nm_init) }

fn k_strata_kernel_json_types_Scope_465ae664_k3464b5fe__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("New")))) };
}

pub fn k_strata_kernel_json_types_Scope_465ae664_k3464b5fe() -> Tstrata_types_Json { __nm_konst(10411178378148341415u64, "k_strata_kernel_json_types_Scope_465ae664_k3464b5fe", k_strata_kernel_json_types_Scope_465ae664_k3464b5fe__nm_init) }

fn k_strata_kernel_json_types_Scope_465ae664_k6f8dbd9a__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Record")))) };
}

pub fn k_strata_kernel_json_types_Scope_465ae664_k6f8dbd9a() -> Tstrata_types_Json { __nm_konst(14282365217795596491u64, "k_strata_kernel_json_types_Scope_465ae664_k6f8dbd9a", k_strata_kernel_json_types_Scope_465ae664_k6f8dbd9a__nm_init) }

pub fn k_strata_kernel_json_types_SettingId_1233f38a(mut a0: Tstrata_types_SettingId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_SettingLevel_3fd15606(mut a0: Tstrata_types_SettingLevel) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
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
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("platform")))) };
}

pub fn k_strata_kernel_json_types_SettingLevel_3fd15606_k204736d4() -> Tstrata_types_Json { __nm_konst(458844657604423156u64, "k_strata_kernel_json_types_SettingLevel_3fd15606_k204736d4", k_strata_kernel_json_types_SettingLevel_3fd15606_k204736d4__nm_init) }

fn k_strata_kernel_json_types_SettingLevel_3fd15606_k44c661c4__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("person")))) };
}

pub fn k_strata_kernel_json_types_SettingLevel_3fd15606_k44c661c4() -> Tstrata_types_Json { __nm_konst(1810254784287184017u64, "k_strata_kernel_json_types_SettingLevel_3fd15606_k44c661c4", k_strata_kernel_json_types_SettingLevel_3fd15606_k44c661c4__nm_init) }

fn k_strata_kernel_json_types_SettingLevel_3fd15606_k45650b75__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("tenant")))) };
}

pub fn k_strata_kernel_json_types_SettingLevel_3fd15606_k45650b75() -> Tstrata_types_Json { __nm_konst(13905002814980191519u64, "k_strata_kernel_json_types_SettingLevel_3fd15606_k45650b75", k_strata_kernel_json_types_SettingLevel_3fd15606_k45650b75__nm_init) }

fn k_strata_kernel_json_types_SettingLevel_3fd15606_k99ea920b__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("team")))) };
}

pub fn k_strata_kernel_json_types_SettingLevel_3fd15606_k99ea920b() -> Tstrata_types_Json { __nm_konst(11849404887839025970u64, "k_strata_kernel_json_types_SettingLevel_3fd15606_k99ea920b", k_strata_kernel_json_types_SettingLevel_3fd15606_k99ea920b__nm_init) }

pub fn k_strata_kernel_json_types_SummaryDecl_98a3dcd7(mut a0: Tstrata_types_SummaryDecl) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_6: u32 = 0u32;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_SummaryDecl_98a3dcd7_k74dd7c9f();
t_3 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_4 = k_strata_kernel_json_set_31bb4736_u(t_3, a0.f_0);
x_5 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_4);
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_10 = x_5;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_6 = __f0;
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_types_SummaryDecl_98a3dcd7_k6fb969a4();
t_9 = k_strata_kernel_json_u32_b573195b(v_6);
r_10 = k_std_map_insert_a965dc39_u(t_7, x_5, t_8, t_9);
}
_ => {
__nm_trap();
}
}
}
x_11 = r_10;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_11)) };
}

fn k_strata_kernel_json_types_SummaryDecl_98a3dcd7_k6fb969a4__nm_init() -> Arc<String> {
return Arc::new(String::from("fan_out"));
}

pub fn k_strata_kernel_json_types_SummaryDecl_98a3dcd7_k6fb969a4() -> Arc<String> { __nm_konst(11178977617317006390u64, "k_strata_kernel_json_types_SummaryDecl_98a3dcd7_k6fb969a4", k_strata_kernel_json_types_SummaryDecl_98a3dcd7_k6fb969a4__nm_init) }

fn k_strata_kernel_json_types_SummaryDecl_98a3dcd7_k74dd7c9f__nm_init() -> Arc<String> {
return Arc::new(String::from("audience"));
}

pub fn k_strata_kernel_json_types_SummaryDecl_98a3dcd7_k74dd7c9f() -> Arc<String> { __nm_konst(7479293914569144347u64, "k_strata_kernel_json_types_SummaryDecl_98a3dcd7_k74dd7c9f", k_strata_kernel_json_types_SummaryDecl_98a3dcd7_k74dd7c9f__nm_init) }

pub fn k_strata_kernel_json_types_TeamDef_841579b8(mut a0: Tstrata_types_TeamDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>);
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TeamDef_841579b8_kbdb7fd7c();
t_3 = k_strata_kernel_json_types_TeamId_a4d4d83e(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_TeamDef_841579b8_kd241addb();
t_7 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_TeamDef_841579b8_k1dc8c4ea();
t_11 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstrata_types_Json { k_strata_kernel_json_types_PrincipalId_5e3136ca(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>) };
t_12 = k_strata_kernel_json_set_ee4419bf_u(t_11, a0.f_2);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_12);
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_types_TeamDef_841579b8_kf83f9319();
t_16 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_17 = k_strata_kernel_json_set_31bb4736_u(t_16, a0.f_3);
x_18 = k_std_map_insert_a965dc39_u(t_14, x_13, t_15, t_17);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_18)) };
}

fn k_strata_kernel_json_types_TeamDef_841579b8_k1dc8c4ea__nm_init() -> Arc<String> {
return Arc::new(String::from("members"));
}

pub fn k_strata_kernel_json_types_TeamDef_841579b8_k1dc8c4ea() -> Arc<String> { __nm_konst(5394835530258742141u64, "k_strata_kernel_json_types_TeamDef_841579b8_k1dc8c4ea", k_strata_kernel_json_types_TeamDef_841579b8_k1dc8c4ea__nm_init) }

fn k_strata_kernel_json_types_TeamDef_841579b8_kbdb7fd7c__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_types_TeamDef_841579b8_kbdb7fd7c() -> Arc<String> { __nm_konst(13135282101530423287u64, "k_strata_kernel_json_types_TeamDef_841579b8_kbdb7fd7c", k_strata_kernel_json_types_TeamDef_841579b8_kbdb7fd7c__nm_init) }

fn k_strata_kernel_json_types_TeamDef_841579b8_kd241addb__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_types_TeamDef_841579b8_kd241addb() -> Arc<String> { __nm_konst(13649419401359424804u64, "k_strata_kernel_json_types_TeamDef_841579b8_kd241addb", k_strata_kernel_json_types_TeamDef_841579b8_kd241addb__nm_init) }

fn k_strata_kernel_json_types_TeamDef_841579b8_kf83f9319__nm_init() -> Arc<String> {
return Arc::new(String::from("roles"));
}

pub fn k_strata_kernel_json_types_TeamDef_841579b8_kf83f9319() -> Arc<String> { __nm_konst(10315273984921864527u64, "k_strata_kernel_json_types_TeamDef_841579b8_kf83f9319", k_strata_kernel_json_types_TeamDef_841579b8_kf83f9319__nm_init) }

pub fn k_strata_kernel_json_types_TeamId_a4d4d83e(mut a0: Tstrata_types_TeamId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_TenantId_1c4d85bb(mut a0: Tstrata_types_TenantId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_TenantOperation_200957cc(mut a0: Tstrata_types_TenantOperationInput) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TenantOperation_200957cc_k74fbad8e();
t_3 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_TenantOperation_200957cc_kdf9b9909();
t_7 = k_strata_kernel_json_types_FieldType_82f7fbc6(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_TenantOperation_200957cc_k34ca94ae();
t_11 = k_strata_kernel_json_bool_34b91b0e(a0.f_2);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_11);
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = x_12;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_types_TenantOperation_200957cc_kd5b4e9b0();
t_16 = k_strata_kernel_json_str_a5e0b490(v_13);
r_17 = k_std_map_insert_a965dc39_u(t_14, x_12, t_15, t_16);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_18)) };
}

fn k_strata_kernel_json_types_TenantOperation_200957cc_k34ca94ae__nm_init() -> Arc<String> {
return Arc::new(String::from("required"));
}

pub fn k_strata_kernel_json_types_TenantOperation_200957cc_k34ca94ae() -> Arc<String> { __nm_konst(11082094775992517652u64, "k_strata_kernel_json_types_TenantOperation_200957cc_k34ca94ae", k_strata_kernel_json_types_TenantOperation_200957cc_k34ca94ae__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_200957cc_k74fbad8e__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_kernel_json_types_TenantOperation_200957cc_k74fbad8e() -> Arc<String> { __nm_konst(12273253301057919466u64, "k_strata_kernel_json_types_TenantOperation_200957cc_k74fbad8e", k_strata_kernel_json_types_TenantOperation_200957cc_k74fbad8e__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_200957cc_kd5b4e9b0__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_types_TenantOperation_200957cc_kd5b4e9b0() -> Arc<String> { __nm_konst(15284114993830576642u64, "k_strata_kernel_json_types_TenantOperation_200957cc_kd5b4e9b0", k_strata_kernel_json_types_TenantOperation_200957cc_kd5b4e9b0__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_200957cc_kdf9b9909__nm_init() -> Arc<String> {
return Arc::new(String::from("ty"));
}

pub fn k_strata_kernel_json_types_TenantOperation_200957cc_kdf9b9909() -> Arc<String> { __nm_konst(9208828443944590962u64, "k_strata_kernel_json_types_TenantOperation_200957cc_kdf9b9909", k_strata_kernel_json_types_TenantOperation_200957cc_kdf9b9909__nm_init) }

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6(mut a0: Tstrata_types_TenantOperationStep) -> Tstrata_types_Json {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_18: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_23: Arc<String> = Arc::new(String::new());
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_26: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_29: Arc<String> = Arc::new(String::new());
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_34: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_38: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_42: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_46: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_47: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_49: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_50: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_51: Arc<String> = Arc::new(String::new());
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_55: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_56: Arc<String> = Arc::new(String::new());
let mut x_57: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_58: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_61: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_62: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_65: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_66: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_69: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_70: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_71: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_72: Arc<String> = Arc::new(String::new());
let mut v_73: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_74: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_75: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_76: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_77: Arc<String> = Arc::new(String::new());
let mut v_78: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_79: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_80: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut x_82: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_83: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_86: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_87: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_90: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_91: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_94: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_95: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_98: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_99: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_100: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_103: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_104: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_107: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_108: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_111: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_112: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_113: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_114: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_115: Arc<String> = Arc::new(String::new());
let mut v_116: Arc<String> = Arc::new(String::new());
let mut v_117: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_120: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_121: Arc<String> = Arc::new(String::new());
let mut x_122: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_123: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_126: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_127: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_130: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_131: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_134: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_135: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_138: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_139: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_140: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_141: Arc<String> = Arc::new(String::new());
let mut v_142: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_143: Arc<String> = Arc::new(String::new());
let mut v_144: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_145: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_146: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_147: Arc<String> = Arc::new(String::new());
let mut x_148: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_149: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_152: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_153: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationLeg| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Tstrata_types_Json>);
let mut t_156: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_157: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_158: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_161: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_162: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_165: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_166: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_167: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_168: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_169: Arc<String> = Arc::new(String::new());
let mut v_170: Arc<String> = Arc::new(String::new());
let mut v_171: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_174: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_175: Arc<String> = Arc::new(String::new());
let mut x_176: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_177: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_180: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_181: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_184: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_185: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_186: Arc<String> = Arc::new(String::new());
let mut t_187: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_188: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_189: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_190: Arc<String> = Arc::new(String::new());
let mut t_191: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_192: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_193: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_194: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_195: Arc<String> = Arc::new(String::new());
let mut v_196: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_197: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_198: Arc<String> = Arc::new(String::new());
let mut t_199: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_200: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_201: Arc<String> = Arc::new(String::new());
let mut x_202: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_203: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_206: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_207: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_208: Arc<String> = Arc::new(String::new());
let mut t_209: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_210: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_211: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_214: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_215: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_216: Arc<String> = Arc::new(String::new());
let mut t_217: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_218: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_219: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_220: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_221: Arc<String> = Arc::new(String::new());
let mut v_222: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_223: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_224: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_225: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_226: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_227: Arc<String> = Arc::new(String::new());
let mut x_228: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_229: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_230: Arc<String> = Arc::new(String::new());
let mut t_231: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_232: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_233: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_234: Arc<String> = Arc::new(String::new());
let mut t_235: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_236: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_237: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_238: Arc<String> = Arc::new(String::new());
let mut t_239: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>);
let mut t_240: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_241: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_242: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_243: Arc<String> = Arc::new(String::new());
let mut t_244: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>);
let mut t_245: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_246: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_247: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_248: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_249: Arc<String> = Arc::new(String::new());
let mut v_250: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_251: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_252: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_253: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_254: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_255: Arc<String> = Arc::new(String::new());
let mut x_256: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_257: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_258: Arc<String> = Arc::new(String::new());
let mut t_259: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_260: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_261: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_264: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_265: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_268: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_269: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_270: Arc<String> = Arc::new(String::new());
let mut t_271: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_272: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_273: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_274: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_275: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_std_map_empty_0cbb3f3c();
t_5 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_kfa2ed148();
x_6 = k_std_map_empty_0cbb3f3c();
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_9 = k_strata_kernel_json_str_a5e0b490(v_0);
x_10 = k_std_map_insert_a965dc39_u(t_7, x_6, t_8, t_9);
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2de36558();
t_13 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_1);
x_14 = k_std_map_insert_a965dc39_u(t_11, x_10, t_12, t_13);
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_kddff7cd0();
t_17 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_18 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_19 = k_strata_kernel_json_map_4ec21cea_u(t_17, t_18, v_2);
x_20 = k_std_map_insert_a965dc39_u(t_15, x_14, t_16, t_19);
t_21 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_20)) };
t_22 = k_std_map_insert_a965dc39_u(t_3, t_4, t_5, t_21);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_22)) };
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_23 = __f0;
v_24 = __f1;
v_25 = __f2;
v_26 = __f3;
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = k_std_map_empty_0cbb3f3c();
t_29 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_kaee2d172();
x_30 = k_std_map_empty_0cbb3f3c();
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_33 = k_strata_kernel_json_str_a5e0b490(v_23);
x_34 = k_std_map_insert_a965dc39_u(t_31, x_30, t_32, t_33);
t_35 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_36 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2de36558();
t_37 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_24);
x_38 = k_std_map_insert_a965dc39_u(t_35, x_34, t_36, t_37);
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_kcbd8d7df();
t_41 = k_strata_kernel_json_types_Expr_91450e05(v_25);
x_42 = k_std_map_insert_a965dc39_u(t_39, x_38, t_40, t_41);
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_kddff7cd0();
t_45 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_46 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_47 = k_strata_kernel_json_map_4ec21cea_u(t_45, t_46, v_26);
x_48 = k_std_map_insert_a965dc39_u(t_43, x_42, t_44, t_47);
t_49 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_48)) };
t_50 = k_std_map_insert_a965dc39_u(t_27, t_28, t_29, t_49);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_50)) };
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_51 = __f0;
v_52 = __f1;
v_53 = __f2;
t_54 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_55 = k_std_map_empty_0cbb3f3c();
t_56 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k083b6823();
x_57 = k_std_map_empty_0cbb3f3c();
t_58 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_59 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_60 = k_strata_kernel_json_str_a5e0b490(v_51);
x_61 = k_std_map_insert_a965dc39_u(t_58, x_57, t_59, t_60);
t_62 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_63 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2de36558();
t_64 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_52);
x_65 = k_std_map_insert_a965dc39_u(t_62, x_61, t_63, t_64);
t_66 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_67 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_kcbd8d7df();
t_68 = k_strata_kernel_json_types_Expr_91450e05(v_53);
x_69 = k_std_map_insert_a965dc39_u(t_66, x_65, t_67, t_68);
t_70 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_69)) };
t_71 = k_std_map_insert_a965dc39_u(t_54, t_55, t_56, t_70);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_71)) };
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_72 = __f0;
v_73 = __f1;
v_74 = __f2;
v_75 = __f3;
v_76 = __f4;
v_77 = __f5;
v_78 = __f6;
t_79 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_80 = k_std_map_empty_0cbb3f3c();
t_81 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_ka4e31e18();
x_82 = k_std_map_empty_0cbb3f3c();
t_83 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_84 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_85 = k_strata_kernel_json_str_a5e0b490(v_72);
x_86 = k_std_map_insert_a965dc39_u(t_83, x_82, t_84, t_85);
t_87 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_88 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k45292b23();
t_89 = k_strata_kernel_json_types_TenantOperation_d815211b(v_73);
x_90 = k_std_map_insert_a965dc39_u(t_87, x_86, t_88, t_89);
t_91 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_92 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke6cf7d30();
t_93 = k_strata_kernel_json_types_LedgerUnit_249374ef(v_74);
x_94 = k_std_map_insert_a965dc39_u(t_91, x_90, t_92, t_93);
t_95 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_96 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1290077f();
t_97 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_98 = k_strata_kernel_json_option_267e642b_u(t_97, v_75);
x_99 = k_std_map_insert_a965dc39_u(t_95, x_94, t_96, t_98);
t_100 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_101 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3ffa6273();
t_102 = k_strata_kernel_json_types_Expr_91450e05(v_76);
x_103 = k_std_map_insert_a965dc39_u(t_100, x_99, t_101, t_102);
t_104 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_105 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k309a904c();
t_106 = k_strata_kernel_json_str_a5e0b490(v_77);
x_107 = k_std_map_insert_a965dc39_u(t_104, x_103, t_105, t_106);
t_108 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_109 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k154018c3();
t_110 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_111 = k_strata_kernel_json_option_267e642b_u(t_110, v_78);
x_112 = k_std_map_insert_a965dc39_u(t_108, x_107, t_109, t_111);
t_113 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_112)) };
t_114 = k_std_map_insert_a965dc39_u(t_79, t_80, t_81, t_113);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_114)) };
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_115 = __f0;
v_116 = __f1;
v_117 = __f2;
v_118 = __f3;
t_119 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_120 = k_std_map_empty_0cbb3f3c();
t_121 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9210e9cf();
x_122 = k_std_map_empty_0cbb3f3c();
t_123 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_124 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_125 = k_strata_kernel_json_str_a5e0b490(v_115);
x_126 = k_std_map_insert_a965dc39_u(t_123, x_122, t_124, t_125);
t_127 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_128 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k01c94447();
t_129 = k_strata_kernel_json_str_a5e0b490(v_116);
x_130 = k_std_map_insert_a965dc39_u(t_127, x_126, t_128, t_129);
t_131 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_132 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k154018c3();
t_133 = k_strata_kernel_json_types_Expr_91450e05(v_117);
x_134 = k_std_map_insert_a965dc39_u(t_131, x_130, t_132, t_133);
t_135 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_136 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k309a904c();
t_137 = k_strata_kernel_json_str_a5e0b490(v_118);
x_138 = k_std_map_insert_a965dc39_u(t_135, x_134, t_136, t_137);
t_139 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_138)) };
t_140 = k_std_map_insert_a965dc39_u(t_119, t_120, t_121, t_139);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_140)) };
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_141 = __f0;
v_142 = __f1;
v_143 = __f2;
v_144 = __f3;
t_145 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_146 = k_std_map_empty_0cbb3f3c();
t_147 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k55541a1e();
x_148 = k_std_map_empty_0cbb3f3c();
t_149 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_150 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_151 = k_strata_kernel_json_str_a5e0b490(v_141);
x_152 = k_std_map_insert_a965dc39_u(t_149, x_148, t_150, t_151);
t_153 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_154 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k8ff9638e();
t_155 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationLeg| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_7b0a599d(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Tstrata_types_Json>) };
t_156 = k_strata_kernel_json_array_4687d4fb_u(t_155, v_142);
x_157 = k_std_map_insert_a965dc39_u(t_153, x_152, t_154, t_156);
t_158 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_159 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k309a904c();
t_160 = k_strata_kernel_json_str_a5e0b490(v_143);
x_161 = k_std_map_insert_a965dc39_u(t_158, x_157, t_159, t_160);
t_162 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_163 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k154018c3();
t_164 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_165 = k_strata_kernel_json_option_267e642b_u(t_164, v_144);
x_166 = k_std_map_insert_a965dc39_u(t_162, x_161, t_163, t_165);
t_167 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_166)) };
t_168 = k_std_map_insert_a965dc39_u(t_145, t_146, t_147, t_167);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_168)) };
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_169 = __f0;
v_170 = __f1;
v_171 = __f2;
v_172 = __f3;
t_173 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_174 = k_std_map_empty_0cbb3f3c();
t_175 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2c91b8cb();
x_176 = k_std_map_empty_0cbb3f3c();
t_177 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_178 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_179 = k_strata_kernel_json_str_a5e0b490(v_169);
x_180 = k_std_map_insert_a965dc39_u(t_177, x_176, t_178, t_179);
t_181 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_182 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k6a6ef995();
t_183 = k_strata_kernel_json_str_a5e0b490(v_170);
x_184 = k_std_map_insert_a965dc39_u(t_181, x_180, t_182, t_183);
t_185 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_186 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k154018c3();
t_187 = k_strata_kernel_json_types_Expr_91450e05(v_171);
x_188 = k_std_map_insert_a965dc39_u(t_185, x_184, t_186, t_187);
t_189 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_190 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k309a904c();
t_191 = k_strata_kernel_json_str_a5e0b490(v_172);
x_192 = k_std_map_insert_a965dc39_u(t_189, x_188, t_190, t_191);
t_193 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_192)) };
t_194 = k_std_map_insert_a965dc39_u(t_173, t_174, t_175, t_193);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_194)) };
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_195 = __f0;
v_196 = __f1;
v_197 = __f2;
v_198 = __f3;
t_199 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_200 = k_std_map_empty_0cbb3f3c();
t_201 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k4a4d4358();
x_202 = k_std_map_empty_0cbb3f3c();
t_203 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_204 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_205 = k_strata_kernel_json_str_a5e0b490(v_195);
x_206 = k_std_map_insert_a965dc39_u(t_203, x_202, t_204, t_205);
t_207 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_208 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2de36558();
t_209 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_196);
x_210 = k_std_map_insert_a965dc39_u(t_207, x_206, t_208, t_209);
t_211 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_212 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k23dbeac3();
t_213 = k_strata_kernel_json_types_Expr_91450e05(v_197);
x_214 = k_std_map_insert_a965dc39_u(t_211, x_210, t_212, t_213);
t_215 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_216 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9cb6a83b();
t_217 = k_strata_kernel_json_str_a5e0b490(v_198);
x_218 = k_std_map_insert_a965dc39_u(t_215, x_214, t_216, t_217);
t_219 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_218)) };
t_220 = k_std_map_insert_a965dc39_u(t_199, t_200, t_201, t_219);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_220)) };
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_221 = __f0;
v_222 = __f1;
v_223 = __f2;
v_224 = __f3;
t_225 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_226 = k_std_map_empty_0cbb3f3c();
t_227 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k60206b18();
x_228 = k_std_map_empty_0cbb3f3c();
t_229 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_230 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_231 = k_strata_kernel_json_str_a5e0b490(v_221);
x_232 = k_std_map_insert_a965dc39_u(t_229, x_228, t_230, t_231);
t_233 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_234 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k274afad2();
t_235 = k_strata_kernel_json_types_BranchTest_f5c6328b(v_222);
x_236 = k_std_map_insert_a965dc39_u(t_233, x_232, t_234, t_235);
t_237 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_238 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k90314bec();
t_239 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_40bf7fd6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>) };
t_240 = k_strata_kernel_json_array_1590090c_u(t_239, v_223);
x_241 = k_std_map_insert_a965dc39_u(t_237, x_236, t_238, t_240);
t_242 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_243 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1a80bd3f();
t_244 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_40bf7fd6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>) };
t_245 = k_strata_kernel_json_array_1590090c_u(t_244, v_224);
x_246 = k_std_map_insert_a965dc39_u(t_242, x_241, t_243, t_245);
t_247 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_246)) };
t_248 = k_std_map_insert_a965dc39_u(t_225, t_226, t_227, t_247);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_248)) };
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_249 = __f0;
v_250 = __f1;
v_251 = __f2;
v_252 = __f3;
t_253 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_254 = k_std_map_empty_0cbb3f3c();
t_255 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_kd66d0887();
x_256 = k_std_map_empty_0cbb3f3c();
t_257 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_258 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_259 = k_strata_kernel_json_str_a5e0b490(v_249);
x_260 = k_std_map_insert_a965dc39_u(t_257, x_256, t_258, t_259);
t_261 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_262 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k7d4601cb();
t_263 = k_strata_kernel_json_types_SettingId_1233f38a(v_250);
x_264 = k_std_map_insert_a965dc39_u(t_261, x_260, t_262, t_263);
t_265 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_266 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke677271f();
t_267 = k_strata_kernel_json_types_OperationSettin_d76f5ae6(v_251);
x_268 = k_std_map_insert_a965dc39_u(t_265, x_264, t_266, t_267);
t_269 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_270 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3066da05();
t_271 = k_strata_kernel_json_types_Expr_91450e05(v_252);
x_272 = k_std_map_insert_a965dc39_u(t_269, x_268, t_270, t_271);
t_273 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_272)) };
t_274 = k_std_map_insert_a965dc39_u(t_253, t_254, t_255, t_273);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_274)) };
}
_ => {
__nm_trap();
}
}
}
return r_275;
}

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k01c94447__nm_init() -> Arc<String> {
return Arc::new(String::from("posting"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k01c94447() -> Arc<String> { __nm_konst(8121699431677158298u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k01c94447", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k01c94447__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k083b6823__nm_init() -> Arc<String> {
return Arc::new(String::from("DeleteRecord"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k083b6823() -> Arc<String> { __nm_konst(9318369435847822337u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k083b6823", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k083b6823__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1290077f__nm_init() -> Arc<String> {
return Arc::new(String::from("scope"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1290077f() -> Arc<String> { __nm_konst(405642305584796327u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1290077f", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1290077f__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k154018c3__nm_init() -> Arc<String> {
return Arc::new(String::from("reference"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k154018c3() -> Arc<String> { __nm_konst(13831135017749894212u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k154018c3", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k154018c3__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1a80bd3f__nm_init() -> Arc<String> {
return Arc::new(String::from("unmatched"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1a80bd3f() -> Arc<String> { __nm_konst(13845371828913880374u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1a80bd3f", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1a80bd3f__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k23dbeac3__nm_init() -> Arc<String> {
return Arc::new(String::from("predicate"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k23dbeac3() -> Arc<String> { __nm_konst(8140459033247920520u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k23dbeac3", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k23dbeac3__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k274afad2__nm_init() -> Arc<String> {
return Arc::new(String::from("test"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k274afad2() -> Arc<String> { __nm_konst(14044627828216754726u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k274afad2", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k274afad2__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2c91b8cb__nm_init() -> Arc<String> {
return Arc::new(String::from("ReverseLedgerTransaction"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2c91b8cb() -> Arc<String> { __nm_konst(14864660954801400704u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2c91b8cb", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2c91b8cb__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2de36558__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2de36558() -> Arc<String> { __nm_konst(527383985231996259u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2de36558", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2de36558__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3066da05__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3066da05() -> Arc<String> { __nm_konst(8155388522996522151u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3066da05", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3066da05__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k309a904c__nm_init() -> Arc<String> {
return Arc::new(String::from("reason"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k309a904c() -> Arc<String> { __nm_konst(12453964633067638343u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k309a904c", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k309a904c__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7() -> Arc<String> { __nm_konst(3415443483834584991u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3ffa6273__nm_init() -> Arc<String> {
return Arc::new(String::from("amount"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3ffa6273() -> Arc<String> { __nm_konst(15787710313385561421u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3ffa6273", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3ffa6273__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k45292b23__nm_init() -> Arc<String> {
return Arc::new(String::from("owner"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k45292b23() -> Arc<String> { __nm_konst(7203410647193452026u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k45292b23", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k45292b23__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k4a4d4358__nm_init() -> Arc<String> {
return Arc::new(String::from("FindRecord"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k4a4d4358() -> Arc<String> { __nm_konst(7168683247331432663u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k4a4d4358", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k4a4d4358__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k55541a1e__nm_init() -> Arc<String> {
return Arc::new(String::from("PostLedgerTransaction"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k55541a1e() -> Arc<String> { __nm_konst(17918589018656230237u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k55541a1e", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k55541a1e__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k60206b18__nm_init() -> Arc<String> {
return Arc::new(String::from("Branch"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k60206b18() -> Arc<String> { __nm_konst(12530188504649044235u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k60206b18", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k60206b18__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k6a6ef995__nm_init() -> Arc<String> {
return Arc::new(String::from("transaction"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k6a6ef995() -> Arc<String> { __nm_konst(15973213074309948814u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k6a6ef995", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k6a6ef995__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k7d4601cb__nm_init() -> Arc<String> {
return Arc::new(String::from("setting"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k7d4601cb() -> Arc<String> { __nm_konst(1019854066535382873u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k7d4601cb", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k7d4601cb__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k8ff9638e__nm_init() -> Arc<String> {
return Arc::new(String::from("legs"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k8ff9638e() -> Arc<String> { __nm_konst(18346631705530883102u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k8ff9638e", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k8ff9638e__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k90314bec__nm_init() -> Arc<String> {
return Arc::new(String::from("matched"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k90314bec() -> Arc<String> { __nm_konst(6216470804787676682u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k90314bec", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k90314bec__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9210e9cf__nm_init() -> Arc<String> {
return Arc::new(String::from("ReverseLedger"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9210e9cf() -> Arc<String> { __nm_konst(15876710217494938402u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9210e9cf", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9210e9cf__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9cb6a83b__nm_init() -> Arc<String> {
return Arc::new(String::from("error"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9cb6a83b() -> Arc<String> { __nm_konst(5500332849024003313u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9cb6a83b", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9cb6a83b__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_ka4e31e18__nm_init() -> Arc<String> {
return Arc::new(String::from("PostLedger"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_ka4e31e18() -> Arc<String> { __nm_konst(10300585783617773231u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_ka4e31e18", k_strata_kernel_json_types_TenantOperation_40bf7fd6_ka4e31e18__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kaee2d172__nm_init() -> Arc<String> {
return Arc::new(String::from("UpdateRecord"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kaee2d172() -> Arc<String> { __nm_konst(14214757266036300000u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_kaee2d172", k_strata_kernel_json_types_TenantOperation_40bf7fd6_kaee2d172__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kcbd8d7df__nm_init() -> Arc<String> {
return Arc::new(String::from("record"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kcbd8d7df() -> Arc<String> { __nm_konst(7870671817612044487u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_kcbd8d7df", k_strata_kernel_json_types_TenantOperation_40bf7fd6_kcbd8d7df__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kd66d0887__nm_init() -> Arc<String> {
return Arc::new(String::from("WriteSetting"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kd66d0887() -> Arc<String> { __nm_konst(7925672470556592450u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_kd66d0887", k_strata_kernel_json_types_TenantOperation_40bf7fd6_kd66d0887__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kddff7cd0__nm_init() -> Arc<String> {
return Arc::new(String::from("fields"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kddff7cd0() -> Arc<String> { __nm_konst(7012895744920455234u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_kddff7cd0", k_strata_kernel_json_types_TenantOperation_40bf7fd6_kddff7cd0__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke677271f__nm_init() -> Arc<String> {
return Arc::new(String::from("level"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke677271f() -> Arc<String> { __nm_konst(9946376747938497333u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke677271f", k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke677271f__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke6cf7d30__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke6cf7d30() -> Arc<String> { __nm_konst(10161179733726208054u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke6cf7d30", k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke6cf7d30__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kfa2ed148__nm_init() -> Arc<String> {
return Arc::new(String::from("CreateRecord"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kfa2ed148() -> Arc<String> { __nm_konst(15820680818477170991u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_kfa2ed148", k_strata_kernel_json_types_TenantOperation_40bf7fd6_kfa2ed148__nm_init) }

pub fn k_strata_kernel_json_types_TenantOperation_4aa1e3d9(mut a0: Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k05558982();
t_3 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_TenantOperation_4aa1e3d9_kedb530c7();
t_7 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_13 = x_8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k6b9e23da();
t_12 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_9);
r_13 = k_std_map_insert_a965dc39_u(t_10, x_8, t_11, t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_14)) };
}

fn k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k05558982__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k05558982() -> Arc<String> { __nm_konst(18121286409053920614u64, "k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k05558982", k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k05558982__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k6b9e23da__nm_init() -> Arc<String> {
return Arc::new(String::from("self_action"));
}

pub fn k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k6b9e23da() -> Arc<String> { __nm_konst(8315348601593657463u64, "k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k6b9e23da", k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k6b9e23da__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_4aa1e3d9_kedb530c7__nm_init() -> Arc<String> {
return Arc::new(String::from("input"));
}

pub fn k_strata_kernel_json_types_TenantOperation_4aa1e3d9_kedb530c7() -> Arc<String> { __nm_konst(2935667422067070166u64, "k_strata_kernel_json_types_TenantOperation_4aa1e3d9_kedb530c7", k_strata_kernel_json_types_TenantOperation_4aa1e3d9_kedb530c7__nm_init) }

pub fn k_strata_kernel_json_types_TenantOperation_7b0a599d(mut a0: Tstrata_types_TenantOperationLeg) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TenantOperation_7b0a599d_ka9eea0fb();
t_3 = k_strata_kernel_json_types_TenantOperation_d815211b(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_TenantOperation_7b0a599d_kb0969ebc();
t_7 = k_strata_kernel_json_types_LedgerUnit_249374ef(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_13 = x_8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_json_types_TenantOperation_7b0a599d_kcb46e5a6();
t_12 = k_strata_kernel_json_types_Expr_91450e05(v_9);
r_13 = k_std_map_insert_a965dc39_u(t_10, x_8, t_11, t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_types_TenantOperation_7b0a599d_ke9e36b74();
t_17 = k_strata_kernel_json_types_Expr_91450e05(a0.f_3);
x_18 = k_std_map_insert_a965dc39_u(t_15, x_14, t_16, t_17);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_18)) };
}

fn k_strata_kernel_json_types_TenantOperation_7b0a599d_ka9eea0fb__nm_init() -> Arc<String> {
return Arc::new(String::from("owner"));
}

pub fn k_strata_kernel_json_types_TenantOperation_7b0a599d_ka9eea0fb() -> Arc<String> { __nm_konst(10017027334701231380u64, "k_strata_kernel_json_types_TenantOperation_7b0a599d_ka9eea0fb", k_strata_kernel_json_types_TenantOperation_7b0a599d_ka9eea0fb__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_7b0a599d_kb0969ebc__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_types_TenantOperation_7b0a599d_kb0969ebc() -> Arc<String> { __nm_konst(17978554597456593038u64, "k_strata_kernel_json_types_TenantOperation_7b0a599d_kb0969ebc", k_strata_kernel_json_types_TenantOperation_7b0a599d_kb0969ebc__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_7b0a599d_kcb46e5a6__nm_init() -> Arc<String> {
return Arc::new(String::from("scope"));
}

pub fn k_strata_kernel_json_types_TenantOperation_7b0a599d_kcb46e5a6() -> Arc<String> { __nm_konst(3245611349580145449u64, "k_strata_kernel_json_types_TenantOperation_7b0a599d_kcb46e5a6", k_strata_kernel_json_types_TenantOperation_7b0a599d_kcb46e5a6__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_7b0a599d_ke9e36b74__nm_init() -> Arc<String> {
return Arc::new(String::from("amount"));
}

pub fn k_strata_kernel_json_types_TenantOperation_7b0a599d_ke9e36b74() -> Arc<String> { __nm_konst(15513536826226481598u64, "k_strata_kernel_json_types_TenantOperation_7b0a599d_ke9e36b74", k_strata_kernel_json_types_TenantOperation_7b0a599d_ke9e36b74__nm_init) }

pub fn k_strata_kernel_json_types_TenantOperation_7d0fdbff(mut a0: Tstrata_types_TenantOperationId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f(mut a0: Tstrata_types_TenantOperationDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationInput| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json>);
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationSubject| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json>);
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationCondition| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Tstrata_types_Json>);
let mut t_26: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_28: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>);
let mut t_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_33: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut t_34: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_37: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_38: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb2d0a300();
t_3 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_TenantOperation_98c2ba6f_k5bb03d64();
t_7 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_TenantOperation_98c2ba6f_k28f68c80();
t_11 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_200957cc(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json>) };
t_12 = k_strata_kernel_json_array_cae96dfd_u(t_11, a0.f_2);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_12);
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_types_TenantOperation_98c2ba6f_kfcc641c7();
t_16 = k_strata_kernel_json_types_TenantOperation_bc33b4e1(a0.f_3);
x_17 = k_std_map_insert_a965dc39_u(t_14, x_13, t_15, t_16);
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_19 = k_strata_kernel_json_types_TenantOperation_98c2ba6f_k682e3be6();
t_20 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationSubject| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_4aa1e3d9(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json>) };
t_21 = k_strata_kernel_json_option_2f10ff15_u(t_20, a0.f_4);
x_22 = k_std_map_insert_a965dc39_u(t_18, x_17, t_19, t_21);
t_23 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_24 = k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb18cf686();
t_25 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationCondition| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_e1958ce0(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Tstrata_types_Json>) };
t_26 = k_strata_kernel_json_array_dc70fd3b_u(t_25, a0.f_5);
x_27 = k_std_map_insert_a965dc39_u(t_23, x_22, t_24, t_26);
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_29 = k_strata_kernel_json_types_TenantOperation_98c2ba6f_k3ede385f();
t_30 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_40bf7fd6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>) };
t_31 = k_strata_kernel_json_array_1590090c_u(t_30, a0.f_6);
x_32 = k_std_map_insert_a965dc39_u(t_28, x_27, t_29, t_31);
{ let __nm_s = a0.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2a84d40::C0 => {
r_37 = x_32;
}
__nm_Tstd_Option_f2a84d40::C1(__f0) => {
v_33 = __f0;
t_34 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_35 = k_strata_kernel_json_types_TenantOperation_98c2ba6f_ke4860325();
t_36 = k_strata_kernel_json_types_AgentPolicy_768f4c28(v_33);
r_37 = k_std_map_insert_a965dc39_u(t_34, x_32, t_35, t_36);
}
_ => {
__nm_trap();
}
}
}
x_38 = r_37;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_38)) };
}

fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_k28f68c80__nm_init() -> Arc<String> {
return Arc::new(String::from("inputs"));
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_k28f68c80() -> Arc<String> { __nm_konst(10378001540041421555u64, "k_strata_kernel_json_types_TenantOperation_98c2ba6f_k28f68c80", k_strata_kernel_json_types_TenantOperation_98c2ba6f_k28f68c80__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_k3ede385f__nm_init() -> Arc<String> {
return Arc::new(String::from("steps"));
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_k3ede385f() -> Arc<String> { __nm_konst(5140829949337465566u64, "k_strata_kernel_json_types_TenantOperation_98c2ba6f_k3ede385f", k_strata_kernel_json_types_TenantOperation_98c2ba6f_k3ede385f__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_k5bb03d64__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_k5bb03d64() -> Arc<String> { __nm_konst(9532912944204013867u64, "k_strata_kernel_json_types_TenantOperation_98c2ba6f_k5bb03d64", k_strata_kernel_json_types_TenantOperation_98c2ba6f_k5bb03d64__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_k682e3be6__nm_init() -> Arc<String> {
return Arc::new(String::from("subject"));
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_k682e3be6() -> Arc<String> { __nm_konst(11970354267389676797u64, "k_strata_kernel_json_types_TenantOperation_98c2ba6f_k682e3be6", k_strata_kernel_json_types_TenantOperation_98c2ba6f_k682e3be6__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb18cf686__nm_init() -> Arc<String> {
return Arc::new(String::from("conditions"));
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb18cf686() -> Arc<String> { __nm_konst(17028168472326390207u64, "k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb18cf686", k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb18cf686__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb2d0a300__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb2d0a300() -> Arc<String> { __nm_konst(18420757659581446168u64, "k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb2d0a300", k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb2d0a300__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_ke4860325__nm_init() -> Arc<String> {
return Arc::new(String::from("agent_policy"));
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_ke4860325() -> Arc<String> { __nm_konst(5112510313792652192u64, "k_strata_kernel_json_types_TenantOperation_98c2ba6f_ke4860325", k_strata_kernel_json_types_TenantOperation_98c2ba6f_ke4860325__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_kfcc641c7__nm_init() -> Arc<String> {
return Arc::new(String::from("invokers"));
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_kfcc641c7() -> Arc<String> { __nm_konst(9905197451299623207u64, "k_strata_kernel_json_types_TenantOperation_98c2ba6f_kfcc641c7", k_strata_kernel_json_types_TenantOperation_98c2ba6f_kfcc641c7__nm_init) }

pub fn k_strata_kernel_json_types_TenantOperation_bc33b4e1(mut a0: Tstrata_types_TenantOperationInvokers) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TenantOperation_bc33b4e1_k2f65c45d();
t_3 = k_strata_kernel_json_bool_34b91b0e(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_TenantOperation_bc33b4e1_k695aaf96();
t_7 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_8 = k_strata_kernel_json_set_31bb4736_u(t_7, a0.f_1);
x_9 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_8);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_9)) };
}

fn k_strata_kernel_json_types_TenantOperation_bc33b4e1_k2f65c45d__nm_init() -> Arc<String> {
return Arc::new(String::from("signed_in"));
}

pub fn k_strata_kernel_json_types_TenantOperation_bc33b4e1_k2f65c45d() -> Arc<String> { __nm_konst(8903437245112182192u64, "k_strata_kernel_json_types_TenantOperation_bc33b4e1_k2f65c45d", k_strata_kernel_json_types_TenantOperation_bc33b4e1_k2f65c45d__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_bc33b4e1_k695aaf96__nm_init() -> Arc<String> {
return Arc::new(String::from("roles"));
}

pub fn k_strata_kernel_json_types_TenantOperation_bc33b4e1_k695aaf96() -> Arc<String> { __nm_konst(18047087137153588137u64, "k_strata_kernel_json_types_TenantOperation_bc33b4e1_k695aaf96", k_strata_kernel_json_types_TenantOperation_bc33b4e1_k695aaf96__nm_init) }

pub fn k_strata_kernel_json_types_TenantOperation_d815211b(mut a0: Tstrata_types_TenantOperationPostingOwner) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut x_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_16: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_20: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationPostingOwner::C0 => {
r_22 = k_strata_kernel_json_types_TenantOperation_d815211b_k0437eb59();
}
__nm_Tstrata_types_TenantOperationPostingOwner::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
t_3 = k_strata_kernel_json_types_TenantOperation_d815211b_kaa9d95a9();
x_4 = k_std_map_empty_0cbb3f3c();
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_TenantOperation_d815211b_k28d1da58();
t_7 = k_strata_kernel_json_types_LedgerPoolName_3dad6675(v_0);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
t_10 = k_std_map_insert_a965dc39_u(t_1, t_2, t_3, t_9);
r_22 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_10)) };
}
__nm_Tstrata_types_TenantOperationPostingOwner::C2(__f0) => {
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_std_map_empty_0cbb3f3c();
t_14 = k_strata_kernel_json_types_TenantOperation_d815211b_kdef187b3();
x_15 = k_std_map_empty_0cbb3f3c();
t_16 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_17 = k_strata_kernel_json_types_TenantOperation_d815211b_kec7e30dc();
t_18 = k_strata_kernel_json_types_Expr_91450e05(v_11);
x_19 = k_std_map_insert_a965dc39_u(t_16, x_15, t_17, t_18);
t_20 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_19)) };
t_21 = k_std_map_insert_a965dc39_u(t_12, t_13, t_14, t_20);
r_22 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_21)) };
}
_ => {
__nm_trap();
}
}
}
return r_22;
}

fn k_strata_kernel_json_types_TenantOperation_d815211b_k0437eb59__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Invoker")))) };
}

pub fn k_strata_kernel_json_types_TenantOperation_d815211b_k0437eb59() -> Tstrata_types_Json { __nm_konst(1129300021874569077u64, "k_strata_kernel_json_types_TenantOperation_d815211b_k0437eb59", k_strata_kernel_json_types_TenantOperation_d815211b_k0437eb59__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_d815211b_k28d1da58__nm_init() -> Arc<String> {
return Arc::new(String::from("pool"));
}

pub fn k_strata_kernel_json_types_TenantOperation_d815211b_k28d1da58() -> Arc<String> { __nm_konst(8455275650816230600u64, "k_strata_kernel_json_types_TenantOperation_d815211b_k28d1da58", k_strata_kernel_json_types_TenantOperation_d815211b_k28d1da58__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_d815211b_kaa9d95a9__nm_init() -> Arc<String> {
return Arc::new(String::from("Pool"));
}

pub fn k_strata_kernel_json_types_TenantOperation_d815211b_kaa9d95a9() -> Arc<String> { __nm_konst(1743138073360794138u64, "k_strata_kernel_json_types_TenantOperation_d815211b_kaa9d95a9", k_strata_kernel_json_types_TenantOperation_d815211b_kaa9d95a9__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_d815211b_kdef187b3__nm_init() -> Arc<String> {
return Arc::new(String::from("Principal"));
}

pub fn k_strata_kernel_json_types_TenantOperation_d815211b_kdef187b3() -> Arc<String> { __nm_konst(8178150603304500184u64, "k_strata_kernel_json_types_TenantOperation_d815211b_kdef187b3", k_strata_kernel_json_types_TenantOperation_d815211b_kdef187b3__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_d815211b_kec7e30dc__nm_init() -> Arc<String> {
return Arc::new(String::from("principal"));
}

pub fn k_strata_kernel_json_types_TenantOperation_d815211b_kec7e30dc() -> Arc<String> { __nm_konst(1104424171181190116u64, "k_strata_kernel_json_types_TenantOperation_d815211b_kec7e30dc", k_strata_kernel_json_types_TenantOperation_d815211b_kec7e30dc__nm_init) }

pub fn k_strata_kernel_json_types_TenantOperation_e1958ce0(mut a0: Tstrata_types_TenantOperationCondition) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TenantOperation_e1958ce0_k46b144ea();
t_3 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_TenantOperation_e1958ce0_kebd264d2();
t_7 = k_strata_kernel_json_types_Expr_91450e05(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_TenantOperation_e1958ce0_kc640e06e();
t_11 = k_strata_kernel_json_str_a5e0b490(a0.f_2);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_11);
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_TenantOperation_e1958ce0_kc79515e1();
t_15 = k_strata_kernel_json_str_a5e0b490(a0.f_3);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, t_14, t_15);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
}

fn k_strata_kernel_json_types_TenantOperation_e1958ce0_k46b144ea__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_types_TenantOperation_e1958ce0_k46b144ea() -> Arc<String> { __nm_konst(1749246836259298258u64, "k_strata_kernel_json_types_TenantOperation_e1958ce0_k46b144ea", k_strata_kernel_json_types_TenantOperation_e1958ce0_k46b144ea__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_e1958ce0_kc640e06e__nm_init() -> Arc<String> {
return Arc::new(String::from("error"));
}

pub fn k_strata_kernel_json_types_TenantOperation_e1958ce0_kc640e06e() -> Arc<String> { __nm_konst(11691168132228906834u64, "k_strata_kernel_json_types_TenantOperation_e1958ce0_kc640e06e", k_strata_kernel_json_types_TenantOperation_e1958ce0_kc640e06e__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_e1958ce0_kc79515e1__nm_init() -> Arc<String> {
return Arc::new(String::from("message"));
}

pub fn k_strata_kernel_json_types_TenantOperation_e1958ce0_kc79515e1() -> Arc<String> { __nm_konst(15617002565469354678u64, "k_strata_kernel_json_types_TenantOperation_e1958ce0_kc79515e1", k_strata_kernel_json_types_TenantOperation_e1958ce0_kc79515e1__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_e1958ce0_kebd264d2__nm_init() -> Arc<String> {
return Arc::new(String::from("expr"));
}

pub fn k_strata_kernel_json_types_TenantOperation_e1958ce0_kebd264d2() -> Arc<String> { __nm_konst(17190505113628135559u64, "k_strata_kernel_json_types_TenantOperation_e1958ce0_kebd264d2", k_strata_kernel_json_types_TenantOperation_e1958ce0_kebd264d2__nm_init) }

pub fn k_strata_kernel_json_types_TimeBucketUnit_ea1ad152(mut a0: Tstrata_types_TimeBucketUnit) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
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
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("week")))) };
}

pub fn k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k084e19b0() -> Tstrata_types_Json { __nm_konst(18091997736527415035u64, "k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k084e19b0", k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k084e19b0__nm_init) }

fn k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k0ed0d240__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("month")))) };
}

pub fn k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k0ed0d240() -> Tstrata_types_Json { __nm_konst(4498277784773351780u64, "k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k0ed0d240", k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_k0ed0d240__nm_init) }

fn k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_kc81f3d0b__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("day")))) };
}

pub fn k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_kc81f3d0b() -> Tstrata_types_Json { __nm_konst(9837502001505697517u64, "k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_kc81f3d0b", k_strata_kernel_json_types_TimeBucketUnit_ea1ad152_kc81f3d0b__nm_init) }

pub fn k_strata_kernel_json_types_TimeBucket_add7b2ff(mut a0: Tstrata_types_TimeBucket) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_5: i64 = 0i64;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_11: u32 = 0u32;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TimeBucket_add7b2ff_kd26c1c24();
t_3 = k_strata_kernel_json_types_TimeBucketUnit_ea1ad152(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_960e8fd3::C0 => {
r_9 = x_4;
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_5 = __f0;
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = k_strata_kernel_json_types_TimeBucket_add7b2ff_k4de92592();
t_8 = k_strata_kernel_json_i64_7274323c(v_5);
r_9 = k_std_map_insert_a965dc39_u(t_6, x_4, t_7, t_8);
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_15 = x_10;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_strata_kernel_json_types_TimeBucket_add7b2ff_kd90b9a24();
t_14 = k_strata_kernel_json_u32_b573195b(v_11);
r_15 = k_std_map_insert_a965dc39_u(t_12, x_10, t_13, t_14);
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
}

fn k_strata_kernel_json_types_TimeBucket_add7b2ff_k4de92592__nm_init() -> Arc<String> {
return Arc::new(String::from("offset_minutes"));
}

pub fn k_strata_kernel_json_types_TimeBucket_add7b2ff_k4de92592() -> Arc<String> { __nm_konst(6911606874471347656u64, "k_strata_kernel_json_types_TimeBucket_add7b2ff_k4de92592", k_strata_kernel_json_types_TimeBucket_add7b2ff_k4de92592__nm_init) }

fn k_strata_kernel_json_types_TimeBucket_add7b2ff_kd26c1c24__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_types_TimeBucket_add7b2ff_kd26c1c24() -> Arc<String> { __nm_konst(17858360405502209226u64, "k_strata_kernel_json_types_TimeBucket_add7b2ff_kd26c1c24", k_strata_kernel_json_types_TimeBucket_add7b2ff_kd26c1c24__nm_init) }

fn k_strata_kernel_json_types_TimeBucket_add7b2ff_kd90b9a24__nm_init() -> Arc<String> {
return Arc::new(String::from("week_start"));
}

pub fn k_strata_kernel_json_types_TimeBucket_add7b2ff_kd90b9a24() -> Arc<String> { __nm_konst(17841727013972714575u64, "k_strata_kernel_json_types_TimeBucket_add7b2ff_kd90b9a24", k_strata_kernel_json_types_TimeBucket_add7b2ff_kd90b9a24__nm_init) }

pub fn k_strata_kernel_json_types_Timestamp_85bf3549(mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Json {
return k_strata_kernel_json_i64_7274323c(a0.f_0);
}

pub fn k_strata_kernel_json_types_Uuid_5d938ad9(mut a0: Tstrata_types_Uuid) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a0.f_0)) };
}

pub fn k_strata_kernel_json_types_Value_9f8198f0(mut a0: Tstrata_types_Value) -> Tstrata_types_Json {
let mut v_0: u8 = 0u8;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_6: i64 = 0i64;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_18: i64 = 0i64;
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_24: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_29: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_30: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>);
let mut t_35: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_37: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_37 = k_strata_kernel_json_types_Value_9f8198f0_kca769f5c();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
t_3 = k_strata_kernel_json_types_Value_9f8198f0_keaf42db6();
t_4 = k_strata_kernel_json_bool_34b91b0e(v_0);
t_5 = k_std_map_insert_a965dc39_u(t_1, t_2, t_3, t_4);
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_5)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_6 = __f0;
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_std_map_empty_0cbb3f3c();
t_9 = k_strata_kernel_json_types_Value_9f8198f0_k84cfdbee();
t_10 = k_strata_kernel_json_i64_7274323c(v_6);
t_11 = k_std_map_insert_a965dc39_u(t_7, t_8, t_9, t_10);
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_11)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_12 = __f0;
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_std_map_empty_0cbb3f3c();
t_15 = k_strata_kernel_json_types_Value_9f8198f0_kb1d7d1b8();
t_16 = k_strata_kernel_json_str_a5e0b490(v_12);
t_17 = k_std_map_insert_a965dc39_u(t_13, t_14, t_15, t_16);
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_17)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_18 = __f0;
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_20 = k_std_map_empty_0cbb3f3c();
t_21 = k_strata_kernel_json_types_Value_9f8198f0_k08511b51();
t_22 = k_strata_kernel_json_i64_7274323c(v_18);
t_23 = k_std_map_insert_a965dc39_u(t_19, t_20, t_21, t_22);
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_23)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_24 = __f0;
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_26 = k_std_map_empty_0cbb3f3c();
t_27 = k_strata_kernel_json_types_Value_9f8198f0_k838b62a8();
t_28 = k_strata_kernel_json_types_RecordId_5bd2d2d8(v_24);
t_29 = k_std_map_insert_a965dc39_u(t_25, t_26, t_27, t_28);
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_29)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_30 = __f0;
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = k_std_map_empty_0cbb3f3c();
t_33 = k_strata_kernel_json_types_Value_9f8198f0_k8641b4c6();
t_34 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_35 = k_strata_kernel_json_array_36516a42_u(t_34, v_30);
t_36 = k_std_map_insert_a965dc39_u(t_31, t_32, t_33, t_35);
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_36)) };
}
_ => {
__nm_trap();
}
}
}
return r_37;
}

fn k_strata_kernel_json_types_Value_9f8198f0_k08511b51__nm_init() -> Arc<String> {
return Arc::new(String::from("Time"));
}

pub fn k_strata_kernel_json_types_Value_9f8198f0_k08511b51() -> Arc<String> { __nm_konst(17953800033034490373u64, "k_strata_kernel_json_types_Value_9f8198f0_k08511b51", k_strata_kernel_json_types_Value_9f8198f0_k08511b51__nm_init) }

fn k_strata_kernel_json_types_Value_9f8198f0_k838b62a8__nm_init() -> Arc<String> {
return Arc::new(String::from("Ref"));
}

pub fn k_strata_kernel_json_types_Value_9f8198f0_k838b62a8() -> Arc<String> { __nm_konst(13598725164046961887u64, "k_strata_kernel_json_types_Value_9f8198f0_k838b62a8", k_strata_kernel_json_types_Value_9f8198f0_k838b62a8__nm_init) }

fn k_strata_kernel_json_types_Value_9f8198f0_k84cfdbee__nm_init() -> Arc<String> {
return Arc::new(String::from("Int"));
}

pub fn k_strata_kernel_json_types_Value_9f8198f0_k84cfdbee() -> Arc<String> { __nm_konst(17925467756865479120u64, "k_strata_kernel_json_types_Value_9f8198f0_k84cfdbee", k_strata_kernel_json_types_Value_9f8198f0_k84cfdbee__nm_init) }

fn k_strata_kernel_json_types_Value_9f8198f0_k8641b4c6__nm_init() -> Arc<String> {
return Arc::new(String::from("List"));
}

pub fn k_strata_kernel_json_types_Value_9f8198f0_k8641b4c6() -> Arc<String> { __nm_konst(3758182695493537822u64, "k_strata_kernel_json_types_Value_9f8198f0_k8641b4c6", k_strata_kernel_json_types_Value_9f8198f0_k8641b4c6__nm_init) }

fn k_strata_kernel_json_types_Value_9f8198f0_kb1d7d1b8__nm_init() -> Arc<String> {
return Arc::new(String::from("Str"));
}

pub fn k_strata_kernel_json_types_Value_9f8198f0_kb1d7d1b8() -> Arc<String> { __nm_konst(10476637654766495302u64, "k_strata_kernel_json_types_Value_9f8198f0_kb1d7d1b8", k_strata_kernel_json_types_Value_9f8198f0_kb1d7d1b8__nm_init) }

fn k_strata_kernel_json_types_Value_9f8198f0_kca769f5c__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Null")))) };
}

pub fn k_strata_kernel_json_types_Value_9f8198f0_kca769f5c() -> Tstrata_types_Json { __nm_konst(1498558773688712378u64, "k_strata_kernel_json_types_Value_9f8198f0_kca769f5c", k_strata_kernel_json_types_Value_9f8198f0_kca769f5c__nm_init) }

fn k_strata_kernel_json_types_Value_9f8198f0_keaf42db6__nm_init() -> Arc<String> {
return Arc::new(String::from("Bool"));
}

pub fn k_strata_kernel_json_types_Value_9f8198f0_keaf42db6() -> Arc<String> { __nm_konst(13476082795315104327u64, "k_strata_kernel_json_types_Value_9f8198f0_keaf42db6", k_strata_kernel_json_types_Value_9f8198f0_keaf42db6__nm_init) }

pub fn k_strata_kernel_json_u32_b573195b(mut a0: u32) -> Tstrata_types_Json {
let mut t_0: Big = Big::default();
let mut t_1: Arc<String> = Arc::new(String::new());
t_0 = __nm_bofu(((a0) as u128));
t_1 = __nm_bdec(t_0);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_1)) };
}

pub fn k_strata_kernel_json_u64_08c95e84(mut a0: u64) -> Tstrata_types_Json {
let mut t_0: Big = Big::default();
let mut t_1: Arc<String> = Arc::new(String::new());
t_0 = __nm_bofu(((a0) as u128));
t_1 = __nm_bdec(t_0);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_1)) };
}

