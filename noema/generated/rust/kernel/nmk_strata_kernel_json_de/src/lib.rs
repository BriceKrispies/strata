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
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_json_de_array_41429bb6_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fb6d630f>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_0b843d97 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut v_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut v_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut v_7: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Result_0b843d97 = Tstrata_types_Result_0b843d97::__nm_zero();
let mut t_9: Tstrata_types_Result_0b843d97 = Tstrata_types_Result_0b843d97::__nm_zero();
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut v_14: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_15: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_18: Arc<String> = Arc::new(String::new());
let mut r_19: Tstrata_types_Result_0b843d97 = Tstrata_types_Result_0b843d97::__nm_zero();
let mut v_20: Arc<String> = Arc::new(String::new());
let mut r_21: Tstrata_types_Result_0b843d97 = Tstrata_types_Result_0b843d97::__nm_zero();
let mut v_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut r_24: Tstrata_types_Result_0b843d97 = Tstrata_types_Result_0b843d97::__nm_zero();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
t_0 = k_strata_kernel_json_de_array_41429bb6_u_k8b498649();
r_24 = k_strata_kernel_json_de_invalid_49af1a4e_u(a1, t_0);
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_json_de_array_41429bb6_u_k8b498649();
r_24 = k_strata_kernel_json_de_invalid_49af1a4e_u(a1, t_2);
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_array_41429bb6_u_k8b498649();
r_24 = k_strata_kernel_json_de_invalid_49af1a4e_u(a1, t_4);
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_5 = __f0.clone();
t_6 = k_strata_kernel_json_de_array_41429bb6_u_k8b498649();
r_24 = k_strata_kernel_json_de_invalid_49af1a4e_u(a1, t_6);
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_array_41429bb6_u_kbd88ea64();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.array");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b843d97::C0(__f0) => {
v_14 = __f0;
t_15 = (&*(a0.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_16 = __f0;
t_17 = { let mut __t = v_14; let __v = v_16; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_19 = Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C0(t_17)) };
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_18 = __f0;
r_19 = Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_0b843d97::C1(__f0) => {
v_20 = __f0;
r_21 = Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
t_9 = r_21;
t_11 = (t_11).wrapping_add(1u64);
}
r_24 = t_9;
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_22 = __f0.clone();
t_23 = k_strata_kernel_json_de_array_41429bb6_u_k8b498649();
r_24 = k_strata_kernel_json_de_invalid_49af1a4e_u(a1, t_23);
}
_ => {
__nm_trap();
}
}
}
return r_24;
}

fn k_strata_kernel_json_de_array_41429bb6_u_k8b498649__nm_init() -> Arc<String> {
return Arc::new(String::from("a sequence"));
}

pub fn k_strata_kernel_json_de_array_41429bb6_u_k8b498649() -> Arc<String> { __nm_konst(6084631069907936469u64, "k_strata_kernel_json_de_array_41429bb6_u_k8b498649", k_strata_kernel_json_de_array_41429bb6_u_k8b498649__nm_init) }

pub fn k_strata_kernel_json_de_bool_96e37f39(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_f41683d1 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut v_1: u8 = 0u8;
let mut v_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut v_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut r_10: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
t_0 = k_strata_kernel_json_de_bool_96e37f39_kfe345795();
r_10 = k_strata_kernel_json_de_invalid_84724ead_u(a0, t_0);
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_1 = __f0.clone();
r_10 = Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C0(v_1)) };
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_2 = __f0.clone();
t_3 = k_strata_kernel_json_de_bool_96e37f39_kfe345795();
r_10 = k_strata_kernel_json_de_invalid_84724ead_u(a0, t_3);
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_4 = __f0.clone();
t_5 = k_strata_kernel_json_de_bool_96e37f39_kfe345795();
r_10 = k_strata_kernel_json_de_invalid_84724ead_u(a0, t_5);
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_6 = __f0.clone();
t_7 = k_strata_kernel_json_de_bool_96e37f39_kfe345795();
r_10 = k_strata_kernel_json_de_invalid_84724ead_u(a0, t_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_8 = __f0.clone();
t_9 = k_strata_kernel_json_de_bool_96e37f39_kfe345795();
r_10 = k_strata_kernel_json_de_invalid_84724ead_u(a0, t_9);
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

fn k_strata_kernel_json_de_bool_96e37f39_kfe345795__nm_init() -> Arc<String> {
return Arc::new(String::from("a boolean"));
}

pub fn k_strata_kernel_json_de_bool_96e37f39_kfe345795() -> Arc<String> { __nm_konst(10217334848272212456u64, "k_strata_kernel_json_de_bool_96e37f39_kfe345795", k_strata_kernel_json_de_bool_96e37f39_kfe345795__nm_init) }

pub fn k_strata_kernel_json_de_digits_f95934e7(mut a0: Arc<String>) -> Tstd_Option_fe180200 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut x_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut r_8: Arc<String> = Arc::new(String::new());
let mut x_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_11: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_12: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_13: u32 = 0u32;
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut x_17: Big = Big::default();
let mut v_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut r_28: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut r_29: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut r_30: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut x_31: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut v_35: Big = Big::default();
let mut r_36: Big = Big::default();
let mut r_37: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut r_38: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
t_0 = k_strata_kernel_json_de_digits_f95934e7_kf5296183();
x_1 = k_std_str_starts_with_27c40306_u(a0.clone(), t_0);
if (x_1) != 0 {
t_2 = Big::S(1i64);
t_3 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_4 = Big::S(1i64);
t_5 = __nm_bsub(t_3, t_4);
t_6 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_2.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), t_2.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), t_2.clone()), t_5.clone())))))))) != 0 {
__nm_fail("strata.kernel.json.de.digits", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_7 = (((__nm_btos(t_2.clone())) as u64)).wrapping_add(((__nm_btos(t_5.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_2.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_7)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.digits", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
r_8 = __nm_sslice(&*{a0}, ((__nm_btos(t_2)) as u64), ((__nm_btos(t_5)) as u64));
} else {
r_8 = a0;
}
x_9 = r_8;
t_10 = k_std_str_chars_34ebed42(x_9.clone());
t_11 = k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.digits");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
x_17 = k_std_char_code_b1b749bb(t_13);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
r_30 = k_strata_kernel_json_de_digits_f95934e7_k585292fc();
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
v_18 = __f0;
t_19 = Big::S(48i64);
t_20 = __nm_blt(x_17.clone(), t_19);
if (t_20) != 0 {
r_29 = k_strata_kernel_json_de_digits_f95934e7_k585292fc();
} else {
t_21 = Big::S(57i64);
t_22 = __nm_blt(t_21, x_17.clone());
if (t_22) != 0 {
r_28 = k_strata_kernel_json_de_digits_f95934e7_k585292fc();
} else {
t_23 = Big::S(10i64);
t_24 = __nm_bmul(v_18, t_23);
t_25 = Big::S(48i64);
t_26 = __nm_bsub(x_17, t_25);
t_27 = __nm_badd(t_24, t_26);
r_28 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_27)) };
}
r_29 = r_28;
}
r_30 = r_29;
}
_ => {
__nm_trap();
}
}
}
t_12 = r_30;
t_14 = (t_14).wrapping_add(1u64);
}
x_31 = t_12;
t_32 = __nm_bofu(((__nm_sblen(&*{x_9})) as u128));
t_33 = Big::S(0i64);
t_34 = __nm_beq(t_32, t_33);
if (t_34) != 0 {
r_38 = k_strata_kernel_json_de_digits_f95934e7_k585292fc();
} else {
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
r_37 = k_strata_kernel_json_de_digits_f95934e7_k585292fc();
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
v_35 = __f0;
if (x_1) != 0 {
r_36 = __nm_bneg(v_35);
} else {
r_36 = v_35;
}
r_37 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(r_36)) };
}
_ => {
__nm_trap();
}
}
}
r_38 = r_37;
}
return r_38;
}

fn k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7__nm_init() -> Tstd_Option_fe180200 {
let mut t_0: Big = Big::default();
t_0 = Big::S(0i64);
return Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_0)) };
}

pub fn k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7() -> Tstd_Option_fe180200 { __nm_konst(4767207979346903744u64, "k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7", k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7__nm_init) }

fn k_strata_kernel_json_de_digits_f95934e7_k585292fc__nm_init() -> Tstd_Option_fe180200 {
return Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
}

pub fn k_strata_kernel_json_de_digits_f95934e7_k585292fc() -> Tstd_Option_fe180200 { __nm_konst(15676023325414375907u64, "k_strata_kernel_json_de_digits_f95934e7_k585292fc", k_strata_kernel_json_de_digits_f95934e7_k585292fc__nm_init) }

fn k_strata_kernel_json_de_digits_f95934e7_kf5296183__nm_init() -> Arc<String> {
return Arc::new(String::from("-"));
}

pub fn k_strata_kernel_json_de_digits_f95934e7_kf5296183() -> Arc<String> { __nm_konst(8088984042418690541u64, "k_strata_kernel_json_de_digits_f95934e7_kf5296183", k_strata_kernel_json_de_digits_f95934e7_kf5296183__nm_init) }

pub fn k_strata_kernel_json_de_i64_43d11b9f(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_4dad7280 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Tstrata_types_Result_c9d0406d = Tstrata_types_Result_c9d0406d::__nm_zero();
let mut v_4: Big = Big::default();
let mut t_5: i64 = 0i64;
let mut v_6: Arc<String> = Arc::new(String::new());
let mut r_7: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
t_0 = k_strata_kernel_json_de_i64_43d11b9f_kec420154();
t_1 = Big::S(-9223372036854775808i64);
t_2 = Big::S(9223372036854775807i64);
t_3 = k_strata_kernel_json_de_int_in_510dcb2c_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c9d0406d::C0(__f0) => {
v_4 = __f0;
if (((__nm_blt(v_4.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), v_4.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.i64", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_5 = ((__nm_btos(v_4)) as i64);
r_7 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C0(t_5)) };
}
__nm_Tstrata_types_Result_c9d0406d::C1(__f0) => {
v_6 = __f0;
r_7 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(v_6)) };
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

fn k_strata_kernel_json_de_i64_43d11b9f_kec420154__nm_init() -> Arc<String> {
return Arc::new(String::from("i64"));
}

pub fn k_strata_kernel_json_de_i64_43d11b9f_kec420154() -> Arc<String> { __nm_konst(4222760959476481016u64, "k_strata_kernel_json_de_i64_43d11b9f_kec420154", k_strata_kernel_json_de_i64_43d11b9f_kec420154__nm_init) }

pub fn k_strata_kernel_json_de_int_in_510dcb2c_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>, mut a2: Big, mut a3: Big) -> Tstrata_types_Result_c9d0406d {
let mut v_0: u8 = 0u8;
let mut v_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut v_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: u8 = 0u8;
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut r_21: Tstrata_types_Result_c9d0406d = Tstrata_types_Result_c9d0406d::__nm_zero();
let mut r_22: Tstrata_types_Result_c9d0406d = Tstrata_types_Result_c9d0406d::__nm_zero();
let mut r_23: Tstrata_types_Result_c9d0406d = Tstrata_types_Result_c9d0406d::__nm_zero();
let mut v_24: Arc<String> = Arc::new(String::new());
let mut v_25: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_27: Tstrata_types_Result_c9d0406d = Tstrata_types_Result_c9d0406d::__nm_zero();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_27 = k_strata_kernel_json_de_invalid_02255516_u(a0, a1);
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_0 = __f0.clone();
r_27 = k_strata_kernel_json_de_invalid_02255516_u(a0, a1);
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_json_de_digits_f95934e7(v_1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
t_3 = k_strata_kernel_json_de_int_in_510dcb2c_u_kcedef7ca();
t_4 = __nm_cat(t_3, &*{v_1});
t_5 = k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026();
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = __nm_cat(t_6, &*{a1});
r_23 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_7)) };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
v_8 = __f0;
t_9 = __nm_blt(v_8.clone(), a2);
if (t_9) != 0 {
t_10 = k_strata_kernel_json_de_int_in_510dcb2c_u_k3f8a378d();
t_11 = __nm_cat(t_10, &*{v_1});
t_12 = k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = __nm_cat(t_13, &*{a1});
r_22 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_14)) };
} else {
t_15 = __nm_blt(a3, v_8.clone());
if (t_15) != 0 {
t_16 = k_strata_kernel_json_de_int_in_510dcb2c_u_k3f8a378d();
t_17 = __nm_cat(t_16, &*{v_1});
t_18 = k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026();
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = __nm_cat(t_19, &*{a1});
r_21 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_20)) };
} else {
r_21 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C0(v_8)) };
}
r_22 = r_21;
}
r_23 = r_22;
}
_ => {
__nm_trap();
}
}
}
r_27 = r_23;
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_24 = __f0.clone();
r_27 = k_strata_kernel_json_de_invalid_02255516_u(a0, a1);
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_25 = __f0.clone();
r_27 = k_strata_kernel_json_de_invalid_02255516_u(a0, a1);
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_26 = __f0.clone();
r_27 = k_strata_kernel_json_de_invalid_02255516_u(a0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

fn k_strata_kernel_json_de_int_in_510dcb2c_u_k3f8a378d__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid value: integer `"));
}

pub fn k_strata_kernel_json_de_int_in_510dcb2c_u_k3f8a378d() -> Arc<String> { __nm_konst(11235791131933335032u64, "k_strata_kernel_json_de_int_in_510dcb2c_u_k3f8a378d", k_strata_kernel_json_de_int_in_510dcb2c_u_k3f8a378d__nm_init) }

fn k_strata_kernel_json_de_int_in_510dcb2c_u_kcedef7ca__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: floating point `"));
}

pub fn k_strata_kernel_json_de_int_in_510dcb2c_u_kcedef7ca() -> Arc<String> { __nm_konst(15922979714911002320u64, "k_strata_kernel_json_de_int_in_510dcb2c_u_kcedef7ca", k_strata_kernel_json_de_int_in_510dcb2c_u_kcedef7ca__nm_init) }

fn k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected "));
}

pub fn k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026() -> Arc<String> { __nm_konst(6110381554457584074u64, "k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026", k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026__nm_init) }

pub fn k_strata_kernel_json_de_invalid_019033de_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_bf59562b {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_json_de_invalid_019033de_u_k59f81895();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_019033de_u_k375f1af1();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_019033de_u_k375f1af1__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_019033de_u_k375f1af1() -> Arc<String> { __nm_konst(2898117485897846472u64, "k_strata_kernel_json_de_invalid_019033de_u_k375f1af1", k_strata_kernel_json_de_invalid_019033de_u_k375f1af1__nm_init) }

fn k_strata_kernel_json_de_invalid_019033de_u_k59f81895__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_019033de_u_k59f81895() -> Arc<String> { __nm_konst(10068107149417669492u64, "k_strata_kernel_json_de_invalid_019033de_u_k59f81895", k_strata_kernel_json_de_invalid_019033de_u_k59f81895__nm_init) }

pub fn k_strata_kernel_json_de_invalid_02255516_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_c9d0406d {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_json_de_invalid_02255516_u_kb6823eb7();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_02255516_u_k516d32f5();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_02255516_u_k516d32f5__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_02255516_u_k516d32f5() -> Arc<String> { __nm_konst(2048348477218165336u64, "k_strata_kernel_json_de_invalid_02255516_u_k516d32f5", k_strata_kernel_json_de_invalid_02255516_u_k516d32f5__nm_init) }

fn k_strata_kernel_json_de_invalid_02255516_u_kb6823eb7__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_02255516_u_kb6823eb7() -> Arc<String> { __nm_konst(12121973067386888581u64, "k_strata_kernel_json_de_invalid_02255516_u_kb6823eb7", k_strata_kernel_json_de_invalid_02255516_u_kb6823eb7__nm_init) }

pub fn k_strata_kernel_json_de_invalid_49af1a4e_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_0b843d97 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_json_de_invalid_49af1a4e_u_k6cf5bc51();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_49af1a4e_u_kefb1bec4();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_49af1a4e_u_k6cf5bc51__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_49af1a4e_u_k6cf5bc51() -> Arc<String> { __nm_konst(586017320271341143u64, "k_strata_kernel_json_de_invalid_49af1a4e_u_k6cf5bc51", k_strata_kernel_json_de_invalid_49af1a4e_u_k6cf5bc51__nm_init) }

fn k_strata_kernel_json_de_invalid_49af1a4e_u_kefb1bec4__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_49af1a4e_u_kefb1bec4() -> Arc<String> { __nm_konst(10658569543605892598u64, "k_strata_kernel_json_de_invalid_49af1a4e_u_kefb1bec4", k_strata_kernel_json_de_invalid_49af1a4e_u_kefb1bec4__nm_init) }

pub fn k_strata_kernel_json_de_invalid_84724ead_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f41683d1 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_json_de_invalid_84724ead_u_kec8666c0();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_84724ead_u_k3dee40a0();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_84724ead_u_k3dee40a0__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_84724ead_u_k3dee40a0() -> Arc<String> { __nm_konst(11756336009351882056u64, "k_strata_kernel_json_de_invalid_84724ead_u_k3dee40a0", k_strata_kernel_json_de_invalid_84724ead_u_k3dee40a0__nm_init) }

fn k_strata_kernel_json_de_invalid_84724ead_u_kec8666c0__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_84724ead_u_kec8666c0() -> Arc<String> { __nm_konst(6794407084674574481u64, "k_strata_kernel_json_de_invalid_84724ead_u_kec8666c0", k_strata_kernel_json_de_invalid_84724ead_u_kec8666c0__nm_init) }

pub fn k_strata_kernel_json_de_invalid_d25104b3_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_fb6d630f {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_json_de_invalid_d25104b3_u_k6dc127f3();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_d25104b3_u_k769bac39();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_d25104b3_u_k6dc127f3__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_d25104b3_u_k6dc127f3() -> Arc<String> { __nm_konst(14055713227191119394u64, "k_strata_kernel_json_de_invalid_d25104b3_u_k6dc127f3", k_strata_kernel_json_de_invalid_d25104b3_u_k6dc127f3__nm_init) }

fn k_strata_kernel_json_de_invalid_d25104b3_u_k769bac39__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_d25104b3_u_k769bac39() -> Arc<String> { __nm_konst(3387681949892964934u64, "k_strata_kernel_json_de_invalid_d25104b3_u_k769bac39", k_strata_kernel_json_de_invalid_d25104b3_u_k769bac39__nm_init) }

pub fn k_strata_kernel_json_de_str_172dcb3a(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_bf59562b {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut v_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut v_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut r_10: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
t_0 = k_strata_kernel_json_de_str_172dcb3a_k56f74746();
r_10 = k_strata_kernel_json_de_invalid_019033de_u(a0, t_0);
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_json_de_str_172dcb3a_k56f74746();
r_10 = k_strata_kernel_json_de_invalid_019033de_u(a0, t_2);
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_str_172dcb3a_k56f74746();
r_10 = k_strata_kernel_json_de_invalid_019033de_u(a0, t_4);
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_5 = __f0.clone();
r_10 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_5)) };
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_6 = __f0.clone();
t_7 = k_strata_kernel_json_de_str_172dcb3a_k56f74746();
r_10 = k_strata_kernel_json_de_invalid_019033de_u(a0, t_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_8 = __f0.clone();
t_9 = k_strata_kernel_json_de_str_172dcb3a_k56f74746();
r_10 = k_strata_kernel_json_de_invalid_019033de_u(a0, t_9);
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

fn k_strata_kernel_json_de_str_172dcb3a_k56f74746__nm_init() -> Arc<String> {
return Arc::new(String::from("a string"));
}

pub fn k_strata_kernel_json_de_str_172dcb3a_k56f74746() -> Arc<String> { __nm_konst(2434009307693942619u64, "k_strata_kernel_json_de_str_172dcb3a_k56f74746", k_strata_kernel_json_de_str_172dcb3a_k56f74746__nm_init) }

pub fn k_strata_kernel_json_de_types_RecordId_0407b064(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_79d3f3e4 {
let mut t_0: Tstrata_types_Result_e6c1e447 = Tstrata_types_Result_e6c1e447::__nm_zero();
let mut v_1: u64 = 0u64;
let mut t_2: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_3: Arc<String> = Arc::new(String::new());
let mut r_4: Tstrata_types_Result_79d3f3e4 = Tstrata_types_Result_79d3f3e4::__nm_zero();
t_0 = k_strata_kernel_json_de_u64_9b9d55e9(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e6c1e447::C0(__f0) => {
v_1 = __f0;
t_2 = Tstrata_types_RecordId { f_0: v_1 };
r_4 = Tstrata_types_Result_79d3f3e4 { v: Arc::new(__nm_Tstrata_types_Result_79d3f3e4::C0(t_2)) };
}
__nm_Tstrata_types_Result_e6c1e447::C1(__f0) => {
v_3 = __f0;
r_4 = Tstrata_types_Result_79d3f3e4 { v: Arc::new(__nm_Tstrata_types_Result_79d3f3e4::C1(v_3)) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_fb6d630f {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut v_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut v_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut x_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: u8 = 0u8;
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: u8 = 0u8;
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: u8 = 0u8;
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: u8 = 0u8;
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: u8 = 0u8;
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: u8 = 0u8;
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: u8 = 0u8;
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut r_25: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_26: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_27: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_28: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_29: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_30: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_31: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_32: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut v_34: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut t_38: Arc<Vec<Tstd_Tuple2_10f8778a>> = Arc::new(Vec::new());
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Tstd_Tuple2_10f8778a = Tstd_Tuple2_10f8778a::__nm_zero();
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: u8 = 0u8;
let mut v_44: u8 = 0u8;
let mut t_45: Arc<String> = Arc::new(String::new());
let mut v_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut v_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut v_50: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut v_52: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_53: Arc<String> = Arc::new(String::new());
let mut r_54: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: u8 = 0u8;
let mut t_57: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut v_58: u8 = 0u8;
let mut t_59: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_60: Arc<String> = Arc::new(String::new());
let mut r_61: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: u8 = 0u8;
let mut t_64: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut v_65: i64 = 0i64;
let mut t_66: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_67: Arc<String> = Arc::new(String::new());
let mut r_68: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: u8 = 0u8;
let mut t_71: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_72: Arc<String> = Arc::new(String::new());
let mut t_73: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_74: Arc<String> = Arc::new(String::new());
let mut r_75: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: u8 = 0u8;
let mut t_78: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut v_79: i64 = 0i64;
let mut t_80: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_81: Arc<String> = Arc::new(String::new());
let mut r_82: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: u8 = 0u8;
let mut t_85: Tstrata_types_Result_79d3f3e4 = Tstrata_types_Result_79d3f3e4::__nm_zero();
let mut v_86: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_87: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_88: Arc<String> = Arc::new(String::new());
let mut r_89: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: u8 = 0u8;
let mut t_92: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fb6d630f> = (Arc::new(|_p0: Tstrata_types_Json| -> Tstrata_types_Result_fb6d630f { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fb6d630f>);
let mut t_93: Tstrata_types_Result_0b843d97 = Tstrata_types_Result_0b843d97::__nm_zero();
let mut v_94: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_95: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_96: Arc<String> = Arc::new(String::new());
let mut r_97: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut r_102: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_103: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_104: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_105: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_106: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_107: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_108: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_109: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_110: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
t_0 = k_strata_kernel_json_de_types_Value_ac36a9ea_k6a00d809();
r_110 = k_strata_kernel_json_de_invalid_d25104b3_u(a0, t_0);
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_json_de_types_Value_ac36a9ea_k6a00d809();
r_110 = k_strata_kernel_json_de_invalid_d25104b3_u(a0, t_2);
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_types_Value_ac36a9ea_k6a00d809();
r_110 = k_strata_kernel_json_de_invalid_d25104b3_u(a0, t_4);
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_5 = __f0.clone();
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_Value_ac36a9ea_k1cace8a1();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_31 = k_strata_kernel_json_de_types_Value_ac36a9ea_k4fbd2fa6();
} else {
t_9 = k_strata_kernel_json_de_types_Value_ac36a9ea_k5eb63cc1();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_30 = k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a();
} else {
t_11 = k_strata_kernel_json_de_types_Value_ac36a9ea_k49508cf9();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_29 = k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a();
} else {
t_13 = k_strata_kernel_json_de_types_Value_ac36a9ea_k0c1841ca();
t_14 = __nm_seq(&*{x_6.clone()}, &*{t_13});
if (t_14) != 0 {
r_28 = k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a();
} else {
t_15 = k_strata_kernel_json_de_types_Value_ac36a9ea_k83c10fe1();
t_16 = __nm_seq(&*{x_6.clone()}, &*{t_15});
if (t_16) != 0 {
r_27 = k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a();
} else {
t_17 = k_strata_kernel_json_de_types_Value_ac36a9ea_k16e0f4a6();
t_18 = __nm_seq(&*{x_6.clone()}, &*{t_17});
if (t_18) != 0 {
r_26 = k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a();
} else {
t_19 = k_strata_kernel_json_de_types_Value_ac36a9ea_k260ad174();
t_20 = __nm_seq(&*{x_6.clone()}, &*{t_19});
if (t_20) != 0 {
r_25 = k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a();
} else {
t_21 = k_strata_kernel_json_de_types_Value_ac36a9ea_k82fccd9f();
t_22 = __nm_cat(t_21, &*{x_6});
t_23 = k_strata_kernel_json_de_types_Value_ac36a9ea_kacd0b3aa();
t_24 = __nm_cat(t_22, &*{t_23});
r_25 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_24)) };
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
r_110 = r_31;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_32 = __f0.clone();
t_33 = k_strata_kernel_json_de_types_Value_ac36a9ea_k6a00d809();
r_110 = k_strata_kernel_json_de_invalid_d25104b3_u(a0, t_33);
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_34 = __f0.clone();
t_35 = k_std_map_size_a9803e75(v_34.clone());
t_36 = Big::S(1i64);
t_37 = __nm_beq(t_35, t_36);
if (t_37) != 0 {
t_38 = k_std_map_entries_cdcfb600(v_34);
t_39 = Big::S(0i64);
t_40 = __nm_bofu((((t_38.len() as u64)) as u128));
if (((__nm_blt(t_39.clone(), Big::S(0i64))) | (__nm_ble(t_40, t_39.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.Value", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_41 = {t_38}[__nm_ix(((__nm_btos(t_39)) as u64))].clone();
t_42 = k_strata_kernel_json_de_types_Value_ac36a9ea_k1cace8a1();
t_43 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_42});
if (t_43) != 0 {
{ let __nm_s = t_41.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_54 = k_strata_kernel_json_de_types_Value_ac36a9ea_k4fbd2fa6();
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_44 = __f0.clone();
t_45 = k_strata_kernel_json_de_types_Value_ac36a9ea_k9a1d8218();
r_54 = k_strata_kernel_json_de_invalid_d25104b3_u(t_41.f_1, t_45);
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_46 = __f0.clone();
t_47 = k_strata_kernel_json_de_types_Value_ac36a9ea_k9a1d8218();
r_54 = k_strata_kernel_json_de_invalid_d25104b3_u(t_41.f_1, t_47);
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_48 = __f0.clone();
t_49 = k_strata_kernel_json_de_types_Value_ac36a9ea_k9a1d8218();
r_54 = k_strata_kernel_json_de_invalid_d25104b3_u(t_41.f_1, t_49);
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_50 = __f0.clone();
t_51 = k_strata_kernel_json_de_types_Value_ac36a9ea_k9a1d8218();
r_54 = k_strata_kernel_json_de_invalid_d25104b3_u(t_41.f_1, t_51);
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_52 = __f0.clone();
t_53 = k_strata_kernel_json_de_types_Value_ac36a9ea_k9a1d8218();
r_54 = k_strata_kernel_json_de_invalid_d25104b3_u(t_41.f_1, t_53);
}
_ => {
__nm_trap();
}
}
}
r_108 = r_54;
} else {
t_55 = k_strata_kernel_json_de_types_Value_ac36a9ea_k5eb63cc1();
t_56 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_55});
if (t_56) != 0 {
t_57 = k_strata_kernel_json_de_bool_96e37f39(t_41.f_1);
{ let __nm_s = t_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
v_58 = __f0;
t_59 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(v_58)) };
r_61 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_59)) };
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
v_60 = __f0;
r_61 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_60)) };
}
_ => {
__nm_trap();
}
}
}
r_107 = r_61;
} else {
t_62 = k_strata_kernel_json_de_types_Value_ac36a9ea_k49508cf9();
t_63 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_62});
if (t_63) != 0 {
t_64 = k_strata_kernel_json_de_i64_43d11b9f(t_41.f_1);
{ let __nm_s = t_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4dad7280::C0(__f0) => {
v_65 = __f0;
t_66 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_65)) };
r_68 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_66)) };
}
__nm_Tstrata_types_Result_4dad7280::C1(__f0) => {
v_67 = __f0;
r_68 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_67)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_68;
} else {
t_69 = k_strata_kernel_json_de_types_Value_ac36a9ea_k0c1841ca();
t_70 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_69});
if (t_70) != 0 {
t_71 = k_strata_kernel_json_de_str_172dcb3a(t_41.f_1);
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_72 = __f0;
t_73 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_72)) };
r_75 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_73)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_74 = __f0;
r_75 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_74)) };
}
_ => {
__nm_trap();
}
}
}
r_105 = r_75;
} else {
t_76 = k_strata_kernel_json_de_types_Value_ac36a9ea_k83c10fe1();
t_77 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_76});
if (t_77) != 0 {
t_78 = k_strata_kernel_json_de_i64_43d11b9f(t_41.f_1);
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4dad7280::C0(__f0) => {
v_79 = __f0;
t_80 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_79)) };
r_82 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_80)) };
}
__nm_Tstrata_types_Result_4dad7280::C1(__f0) => {
v_81 = __f0;
r_82 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_81)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_82;
} else {
t_83 = k_strata_kernel_json_de_types_Value_ac36a9ea_k16e0f4a6();
t_84 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_83});
if (t_84) != 0 {
t_85 = k_strata_kernel_json_de_types_RecordId_0407b064(t_41.f_1);
{ let __nm_s = t_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_79d3f3e4::C0(__f0) => {
v_86 = __f0;
t_87 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_86)) };
r_89 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_87)) };
}
__nm_Tstrata_types_Result_79d3f3e4::C1(__f0) => {
v_88 = __f0;
r_89 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_88)) };
}
_ => {
__nm_trap();
}
}
}
r_103 = r_89;
} else {
t_90 = k_strata_kernel_json_de_types_Value_ac36a9ea_k260ad174();
t_91 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_90});
if (t_91) != 0 {
t_92 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fb6d630f { k_strata_kernel_json_de_types_Value_ac36a9ea(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fb6d630f>) };
t_93 = k_strata_kernel_json_de_array_41429bb6_u(t_92, t_41.f_1);
{ let __nm_s = t_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b843d97::C0(__f0) => {
v_94 = __f0;
t_95 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(v_94)) };
r_97 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_95)) };
}
__nm_Tstrata_types_Result_0b843d97::C1(__f0) => {
v_96 = __f0;
r_97 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_96)) };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_97;
} else {
t_98 = k_strata_kernel_json_de_types_Value_ac36a9ea_k82fccd9f();
t_99 = __nm_cat(t_98, &*{t_41.f_0});
t_100 = k_strata_kernel_json_de_types_Value_ac36a9ea_kacd0b3aa();
t_101 = __nm_cat(t_99, &*{t_100});
r_102 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_101)) };
}
r_103 = r_102;
}
r_104 = r_103;
}
r_105 = r_104;
}
r_106 = r_105;
}
r_107 = r_106;
}
r_108 = r_107;
}
r_109 = r_108;
} else {
r_109 = k_strata_kernel_json_de_types_Value_ac36a9ea_kc645e817();
}
r_110 = r_109;
}
_ => {
__nm_trap();
}
}
}
return r_110;
}

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k0c1841ca__nm_init() -> Arc<String> {
return Arc::new(String::from("Str"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k0c1841ca() -> Arc<String> { __nm_konst(17383562942393876628u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k0c1841ca", k_strata_kernel_json_de_types_Value_ac36a9ea_k0c1841ca__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k16e0f4a6__nm_init() -> Arc<String> {
return Arc::new(String::from("Ref"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k16e0f4a6() -> Arc<String> { __nm_konst(14150009308756284818u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k16e0f4a6", k_strata_kernel_json_de_types_Value_ac36a9ea_k16e0f4a6__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k1cace8a1__nm_init() -> Arc<String> {
return Arc::new(String::from("Null"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k1cace8a1() -> Arc<String> { __nm_konst(11159783602398655734u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k1cace8a1", k_strata_kernel_json_de_types_Value_ac36a9ea_k1cace8a1__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k260ad174__nm_init() -> Arc<String> {
return Arc::new(String::from("List"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k260ad174() -> Arc<String> { __nm_konst(3939253470010579730u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k260ad174", k_strata_kernel_json_de_types_Value_ac36a9ea_k260ad174__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k49508cf9__nm_init() -> Arc<String> {
return Arc::new(String::from("Int"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k49508cf9() -> Arc<String> { __nm_konst(2277352768610538390u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k49508cf9", k_strata_kernel_json_de_types_Value_ac36a9ea_k49508cf9__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k4fbd2fa6__nm_init() -> Tstrata_types_Result_fb6d630f {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k4fbd2fa6() -> Tstrata_types_Result_fb6d630f { __nm_konst(18312708381477712760u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k4fbd2fa6", k_strata_kernel_json_de_types_Value_ac36a9ea_k4fbd2fa6__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k5eb63cc1__nm_init() -> Arc<String> {
return Arc::new(String::from("Bool"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k5eb63cc1() -> Arc<String> { __nm_konst(16687994307633511110u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k5eb63cc1", k_strata_kernel_json_de_types_Value_ac36a9ea_k5eb63cc1__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k6a00d809__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k6a00d809() -> Arc<String> { __nm_konst(12452614486980714348u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k6a00d809", k_strata_kernel_json_de_types_Value_ac36a9ea_k6a00d809__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k82fccd9f__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k82fccd9f() -> Arc<String> { __nm_konst(16577188784046322179u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k82fccd9f", k_strata_kernel_json_de_types_Value_ac36a9ea_k82fccd9f__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k83c10fe1__nm_init() -> Arc<String> {
return Arc::new(String::from("Time"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k83c10fe1() -> Arc<String> { __nm_konst(272204008697611620u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k83c10fe1", k_strata_kernel_json_de_types_Value_ac36a9ea_k83c10fe1__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k9a1d8218__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k9a1d8218() -> Arc<String> { __nm_konst(16183893852892221862u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k9a1d8218", k_strata_kernel_json_de_types_Value_ac36a9ea_k9a1d8218__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_kacd0b3aa__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `Null`, `Bool`, `Int`, `Str`, `Time`, `Ref`, `List`"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_kacd0b3aa() -> Arc<String> { __nm_konst(15523993931414277657u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_kacd0b3aa", k_strata_kernel_json_de_types_Value_ac36a9ea_kacd0b3aa__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_kc645e817__nm_init() -> Tstrata_types_Result_fb6d630f {
return Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_kc645e817() -> Tstrata_types_Result_fb6d630f { __nm_konst(14753763243402454039u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_kc645e817", k_strata_kernel_json_de_types_Value_ac36a9ea_kc645e817__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a__nm_init() -> Tstrata_types_Result_fb6d630f {
return Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(Arc::new(String::from("invalid type: unit variant, expected newtype variant")))) };
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a() -> Tstrata_types_Result_fb6d630f { __nm_konst(9417880130601541350u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a", k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a__nm_init) }

pub fn k_strata_kernel_json_de_u64_9b9d55e9(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_e6c1e447 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Tstrata_types_Result_c9d0406d = Tstrata_types_Result_c9d0406d::__nm_zero();
let mut v_4: Big = Big::default();
let mut t_5: u64 = 0u64;
let mut v_6: Arc<String> = Arc::new(String::new());
let mut r_7: Tstrata_types_Result_e6c1e447 = Tstrata_types_Result_e6c1e447::__nm_zero();
t_0 = k_strata_kernel_json_de_u64_9b9d55e9_ke263ebdc();
t_1 = Big::S(0i64);
t_2 = k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99();
t_3 = k_strata_kernel_json_de_int_in_510dcb2c_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c9d0406d::C0(__f0) => {
v_4 = __f0;
if (((__nm_blt(v_4.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), v_4.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.u64", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_5 = ((__nm_btos(v_4)) as u64);
r_7 = Tstrata_types_Result_e6c1e447 { v: Arc::new(__nm_Tstrata_types_Result_e6c1e447::C0(t_5)) };
}
__nm_Tstrata_types_Result_c9d0406d::C1(__f0) => {
v_6 = __f0;
r_7 = Tstrata_types_Result_e6c1e447 { v: Arc::new(__nm_Tstrata_types_Result_e6c1e447::C1(v_6)) };
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

fn k_strata_kernel_json_de_u64_9b9d55e9_ke263ebdc__nm_init() -> Arc<String> {
return Arc::new(String::from("u64"));
}

pub fn k_strata_kernel_json_de_u64_9b9d55e9_ke263ebdc() -> Arc<String> { __nm_konst(3825031607750154488u64, "k_strata_kernel_json_de_u64_9b9d55e9_ke263ebdc", k_strata_kernel_json_de_u64_9b9d55e9_ke263ebdc__nm_init) }

fn k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99__nm_init() -> Big {
return __nm_blit("18446744073709551615");
}

pub fn k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99() -> Big { __nm_konst(13648737306515279346u64, "k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99", k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99__nm_init) }

pub fn k_strata_kernel_json_de_unexpected_c6831017(mut a0: Tstrata_types_Json) -> Arc<String> {
let mut v_0: u8 = 0u8;
let mut r_1: Arc<String> = Arc::new(String::new());
let mut v_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut v_9: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_11: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_11 = k_strata_kernel_json_de_unexpected_c6831017_ka393c7cc();
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_0 = __f0;
if (v_0) != 0 {
r_1 = k_strata_kernel_json_de_unexpected_c6831017_k63c24b64();
} else {
r_1 = k_strata_kernel_json_de_unexpected_c6831017_kdf0c528b();
}
r_11 = r_1;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_2 = __f0;
t_3 = k_strata_kernel_json_de_unexpected_c6831017_k870735b5();
t_4 = __nm_cat(t_3, &*{v_2});
t_5 = k_strata_kernel_json_de_unexpected_c6831017_k3c55273c();
r_11 = __nm_cat(t_4, &*{t_5});
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_6 = __f0;
t_7 = k_strata_kernel_json_de_unexpected_c6831017_k0430f682();
t_8 = k_strata_kernel_debug_str_366768f8(v_6);
r_11 = __nm_cat(t_7, &*{t_8});
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_9 = __f0;
r_11 = k_strata_kernel_json_de_unexpected_c6831017_ke1b9fa86();
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_10 = __f0;
r_11 = k_strata_kernel_json_de_unexpected_c6831017_k44b67a46();
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

fn k_strata_kernel_json_de_unexpected_c6831017_k0430f682__nm_init() -> Arc<String> {
return Arc::new(String::from("string "));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_k0430f682() -> Arc<String> { __nm_konst(9211717752552426670u64, "k_strata_kernel_json_de_unexpected_c6831017_k0430f682", k_strata_kernel_json_de_unexpected_c6831017_k0430f682__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_k3c55273c__nm_init() -> Arc<String> {
return Arc::new(String::from("`"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_k3c55273c() -> Arc<String> { __nm_konst(17363268235066852173u64, "k_strata_kernel_json_de_unexpected_c6831017_k3c55273c", k_strata_kernel_json_de_unexpected_c6831017_k3c55273c__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_k44b67a46__nm_init() -> Arc<String> {
return Arc::new(String::from("map"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_k44b67a46() -> Arc<String> { __nm_konst(12185511739221615340u64, "k_strata_kernel_json_de_unexpected_c6831017_k44b67a46", k_strata_kernel_json_de_unexpected_c6831017_k44b67a46__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_k63c24b64__nm_init() -> Arc<String> {
return Arc::new(String::from("boolean `true`"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_k63c24b64() -> Arc<String> { __nm_konst(5657529847133680717u64, "k_strata_kernel_json_de_unexpected_c6831017_k63c24b64", k_strata_kernel_json_de_unexpected_c6831017_k63c24b64__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_k870735b5__nm_init() -> Arc<String> {
return Arc::new(String::from("integer `"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_k870735b5() -> Arc<String> { __nm_konst(9702171233208173098u64, "k_strata_kernel_json_de_unexpected_c6831017_k870735b5", k_strata_kernel_json_de_unexpected_c6831017_k870735b5__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_ka393c7cc__nm_init() -> Arc<String> {
return Arc::new(String::from("null"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_ka393c7cc() -> Arc<String> { __nm_konst(2257658340238572193u64, "k_strata_kernel_json_de_unexpected_c6831017_ka393c7cc", k_strata_kernel_json_de_unexpected_c6831017_ka393c7cc__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_kdf0c528b__nm_init() -> Arc<String> {
return Arc::new(String::from("boolean `false`"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_kdf0c528b() -> Arc<String> { __nm_konst(10319533493851956167u64, "k_strata_kernel_json_de_unexpected_c6831017_kdf0c528b", k_strata_kernel_json_de_unexpected_c6831017_kdf0c528b__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_ke1b9fa86__nm_init() -> Arc<String> {
return Arc::new(String::from("sequence"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_ke1b9fa86() -> Arc<String> { __nm_konst(5398152563278108852u64, "k_strata_kernel_json_de_unexpected_c6831017_ke1b9fa86", k_strata_kernel_json_de_unexpected_c6831017_ke1b9fa86__nm_init) }

