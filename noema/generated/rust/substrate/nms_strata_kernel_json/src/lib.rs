#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_model::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

pub fn k_strata_kernel_json_bool_34b91b0e(mut a0: u8) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(a0)) };
}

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

pub fn k_strata_kernel_json_de_invalid_bdcbb93d_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_d45d6f07 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_json_de_invalid_bdcbb93d_u_k2da13adf();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_bdcbb93d_u_k789a8aa7();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(t_5)) };
}

fn k_strata_kernel_json_de_invalid_bdcbb93d_u_k2da13adf__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: "));
}

pub fn k_strata_kernel_json_de_invalid_bdcbb93d_u_k2da13adf() -> Arc<String> { __nm_konst(15612489391160215053u64, "k_strata_kernel_json_de_invalid_bdcbb93d_u_k2da13adf", k_strata_kernel_json_de_invalid_bdcbb93d_u_k2da13adf__nm_init) }

fn k_strata_kernel_json_de_invalid_bdcbb93d_u_k789a8aa7__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_json_de_invalid_bdcbb93d_u_k789a8aa7() -> Arc<String> { __nm_konst(2622946995269960126u64, "k_strata_kernel_json_de_invalid_bdcbb93d_u_k789a8aa7", k_strata_kernel_json_de_invalid_bdcbb93d_u_k789a8aa7__nm_init) }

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

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_d45d6f07 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut v_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut v_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut v_7: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut x_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_14: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut x_15: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_22: Tstrata_types_Result_79d3f3e4 = Tstrata_types_Result_79d3f3e4::__nm_zero();
let mut x_23: Tstrata_types_Result_79d3f3e4 = Tstrata_types_Result_79d3f3e4::__nm_zero();
let mut v_24: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_25: Big = Big::default();
let mut t_26: u8 = 0u8;
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut r_33: Tstrata_types_Result_d45d6f07 = Tstrata_types_Result_d45d6f07::__nm_zero();
let mut v_34: Arc<String> = Arc::new(String::new());
let mut r_35: Tstrata_types_Result_d45d6f07 = Tstrata_types_Result_d45d6f07::__nm_zero();
let mut v_36: Arc<String> = Arc::new(String::new());
let mut r_37: Tstrata_types_Result_d45d6f07 = Tstrata_types_Result_d45d6f07::__nm_zero();
let mut v_38: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut v_42: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_43: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_44: Tstd_Option_fdc9bb68 = Tstd_Option_fdc9bb68::__nm_zero();
let mut x_45: Tstd_Option_fdc9bb68 = Tstd_Option_fdc9bb68::__nm_zero();
let mut t_46: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut v_49: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_50: Tstrata_types_Result_79d3f3e4 = Tstrata_types_Result_79d3f3e4::__nm_zero();
let mut r_51: Tstd_Option_9a3a06b6 = Tstd_Option_9a3a06b6::__nm_zero();
let mut x_52: Tstd_Option_9a3a06b6 = Tstd_Option_9a3a06b6::__nm_zero();
let mut x_53: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut v_54: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_55: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut r_59: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut r_60: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut x_61: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut v_62: Tstrata_types_Result_79d3f3e4 = Tstrata_types_Result_79d3f3e4::__nm_zero();
let mut v_63: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut r_67: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut r_68: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut x_69: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_70: Tstd_Option_28373926 = Tstd_Option_28373926::__nm_zero();
let mut t_71: Tstd_Option_28373926 = Tstd_Option_28373926::__nm_zero();
let mut t_72: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_73: u64 = 0u64;
let mut t_74: u64 = 0u64;
let mut v_76: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_77: u8 = 0u8;
let mut r_78: Tstd_Option_28373926 = Tstd_Option_28373926::__nm_zero();
let mut r_79: Tstd_Option_28373926 = Tstd_Option_28373926::__nm_zero();
let mut v_80: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_81: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_82: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_83: Tstrata_types_Result_79d3f3e4 = Tstrata_types_Result_79d3f3e4::__nm_zero();
let mut r_84: Tstrata_types_Result_79d3f3e4 = Tstrata_types_Result_79d3f3e4::__nm_zero();
let mut v_85: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_86: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut v_87: Arc<String> = Arc::new(String::new());
let mut r_88: Tstrata_types_Result_d45d6f07 = Tstrata_types_Result_d45d6f07::__nm_zero();
let mut v_89: Arc<String> = Arc::new(String::new());
let mut r_90: Tstrata_types_Result_d45d6f07 = Tstrata_types_Result_d45d6f07::__nm_zero();
let mut v_91: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut r_92: Tstrata_types_Result_d45d6f07 = Tstrata_types_Result_d45d6f07::__nm_zero();
let mut r_93: Tstrata_types_Result_d45d6f07 = Tstrata_types_Result_d45d6f07::__nm_zero();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
t_0 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf3ff4e8d();
r_93 = k_strata_kernel_json_de_invalid_bdcbb93d_u(a0, t_0);
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf3ff4e8d();
r_93 = k_strata_kernel_json_de_invalid_bdcbb93d_u(a0, t_2);
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf3ff4e8d();
r_93 = k_strata_kernel_json_de_invalid_bdcbb93d_u(a0, t_4);
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_5 = __f0.clone();
t_6 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf3ff4e8d();
r_93 = k_strata_kernel_json_de_invalid_bdcbb93d_u(a0, t_6);
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_7 = __f0.clone();
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.IndexPosition", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_Value_ac36a9ea(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_kb55b94d5();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_16 = __f0;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.IndexPosition", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = {v_7}[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_types_RecordId_0407b064(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5707f4d1();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_79d3f3e4::C0(__f0) => {
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
t_27 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k6ed081b2();
t_28 = __nm_bdec(x_8);
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7c8f3bff();
t_31 = __nm_cat(t_29, &*{t_30});
r_33 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(t_31)) };
} else {
t_32 = Tstrata_types_IndexPosition { f_0: v_16, f_1: v_24 };
r_33 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C0(t_32)) };
}
r_35 = r_33;
}
__nm_Tstrata_types_Result_79d3f3e4::C1(__f0) => {
v_34 = __f0;
r_35 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(v_34)) };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_35;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_36 = __f0;
r_37 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(v_36)) };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_37;
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_38 = __f0.clone();
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf24cbb7a();
t_41 = k_std_map_get_a108ffd7_u(t_39, v_38.clone(), t_40);
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_44 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k51380343();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_42 = __f0;
t_43 = k_strata_kernel_json_de_types_Value_ac36a9ea(v_42);
r_44 = Tstd_Option_fdc9bb68 { v: Arc::new(__nm_Tstd_Option_fdc9bb68::C1(t_43)) };
}
_ => {
__nm_trap();
}
}
}
x_45 = r_44;
t_46 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_47 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k27cf2bf0();
t_48 = k_std_map_get_a108ffd7_u(t_46, v_38, t_47);
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_51 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5509a547();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_49 = __f0;
t_50 = k_strata_kernel_json_de_types_RecordId_0407b064(v_49);
r_51 = Tstd_Option_9a3a06b6 { v: Arc::new(__nm_Tstd_Option_9a3a06b6::C1(t_50)) };
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
x_53 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k66c436b8();
{ let __nm_s = x_45.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fdc9bb68::C0 => {
r_60 = x_53;
}
__nm_Tstd_Option_fdc9bb68::C1(__f0) => {
v_54 = __f0.clone();
{ let __nm_s = v_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_55 = __f0;
r_59 = x_53;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_56 = __f0;
t_57 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf24cbb7a();
t_58 = Tstd_Tuple2_c93ae201 { f_0: t_57, f_1: v_56 };
r_59 = { let mut __t = x_53; let __v = t_58; __nm_push("strata.kernel.json.de.types.IndexPosition", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_60 = r_59;
}
_ => {
__nm_trap();
}
}
}
x_61 = r_60;
{ let __nm_s = x_52.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9a3a06b6::C0 => {
r_68 = x_61;
}
__nm_Tstd_Option_9a3a06b6::C1(__f0) => {
v_62 = __f0.clone();
{ let __nm_s = v_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_79d3f3e4::C0(__f0) => {
v_63 = __f0;
r_67 = x_61;
}
__nm_Tstrata_types_Result_79d3f3e4::C1(__f0) => {
v_64 = __f0;
t_65 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k27cf2bf0();
t_66 = Tstd_Tuple2_c93ae201 { f_0: t_65, f_1: v_64 };
r_67 = { let mut __t = x_61; let __v = t_66; __nm_push("strata.kernel.json.de.types.IndexPosition", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_67;
}
_ => {
__nm_trap();
}
}
}
x_69 = r_68;
t_70 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_kddf649d0();
t_71 = t_70;
t_73 = 0u64;
t_74 = (x_69.len() as u64);
'l_L_75: loop {
__nm_tick("strata.kernel.json.de.types.IndexPosition");
if ((((t_73) >= (t_74)) as u8)) != 0 {
break 'l_L_75;
} else {
}
t_72 = x_69[__nm_ix(t_73)].clone();
{ let __nm_s = t_71.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_79 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_72)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
v_76 = __f0.clone();
t_77 = __nm_slt(&*{t_72.f_0.clone()}, &*{v_76.f_0});
if (t_77) != 0 {
r_78 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_72)) };
} else {
r_78 = t_71;
}
r_79 = r_78;
}
_ => {
__nm_trap();
}
}
}
t_71 = r_79;
t_73 = (t_73).wrapping_add(1u64);
}
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
{ let __nm_s = x_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fdc9bb68::C0 => {
r_81 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_kd82821da();
}
__nm_Tstd_Option_fdc9bb68::C1(__f0) => {
v_80 = __f0;
r_81 = v_80;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_82 = __f0;
{ let __nm_s = x_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9a3a06b6::C0 => {
r_84 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7bbafe84();
}
__nm_Tstd_Option_9a3a06b6::C1(__f0) => {
v_83 = __f0;
r_84 = v_83;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_79d3f3e4::C0(__f0) => {
v_85 = __f0;
t_86 = Tstrata_types_IndexPosition { f_0: v_82, f_1: v_85 };
r_88 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C0(t_86)) };
}
__nm_Tstrata_types_Result_79d3f3e4::C1(__f0) => {
v_87 = __f0;
r_88 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(v_87)) };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_89 = __f0;
r_90 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(v_89)) };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_90;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
v_91 = __f0;
r_92 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(v_91.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_92;
}
_ => {
__nm_trap();
}
}
}
return r_93;
}

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k27cf2bf0__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k27cf2bf0() -> Arc<String> { __nm_konst(2647878577837813789u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_k27cf2bf0", k_strata_kernel_json_de_types_IndexPositio_97e2a326_k27cf2bf0__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k51380343__nm_init() -> Tstd_Option_fdc9bb68 {
return Tstd_Option_fdc9bb68 { v: Arc::new(__nm_Tstd_Option_fdc9bb68::C0) };
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k51380343() -> Tstd_Option_fdc9bb68 { __nm_konst(11990024295343660032u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_k51380343", k_strata_kernel_json_de_types_IndexPositio_97e2a326_k51380343__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5509a547__nm_init() -> Tstd_Option_9a3a06b6 {
return Tstd_Option_9a3a06b6 { v: Arc::new(__nm_Tstd_Option_9a3a06b6::C0) };
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5509a547() -> Tstd_Option_9a3a06b6 { __nm_konst(3395681795470335838u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5509a547", k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5509a547__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5707f4d1__nm_init() -> Tstrata_types_Result_79d3f3e4 {
return Tstrata_types_Result_79d3f3e4 { v: Arc::new(__nm_Tstrata_types_Result_79d3f3e4::C1(Arc::new(String::from("invalid length 1, expected struct IndexPosition with 2 elements")))) };
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5707f4d1() -> Tstrata_types_Result_79d3f3e4 { __nm_konst(9452961452794879065u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5707f4d1", k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5707f4d1__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k66c436b8__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k66c436b8() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(1557247756210955279u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_k66c436b8", k_strata_kernel_json_de_types_IndexPositio_97e2a326_k66c436b8__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k6ed081b2__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k6ed081b2() -> Arc<String> { __nm_konst(16214585298471158047u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_k6ed081b2", k_strata_kernel_json_de_types_IndexPositio_97e2a326_k6ed081b2__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7bbafe84__nm_init() -> Tstrata_types_Result_79d3f3e4 {
return Tstrata_types_Result_79d3f3e4 { v: Arc::new(__nm_Tstrata_types_Result_79d3f3e4::C1(Arc::new(String::from("missing field `id`")))) };
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7bbafe84() -> Tstrata_types_Result_79d3f3e4 { __nm_konst(4419209951422770633u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7bbafe84", k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7bbafe84__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7c8f3bff__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7c8f3bff() -> Arc<String> { __nm_konst(11551221652154800787u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7c8f3bff", k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7c8f3bff__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kb55b94d5__nm_init() -> Tstrata_types_Result_fb6d630f {
return Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(Arc::new(String::from("invalid length 0, expected struct IndexPosition with 2 elements")))) };
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kb55b94d5() -> Tstrata_types_Result_fb6d630f { __nm_konst(17650321566633751880u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_kb55b94d5", k_strata_kernel_json_de_types_IndexPositio_97e2a326_kb55b94d5__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kd82821da__nm_init() -> Tstrata_types_Result_fb6d630f {
return Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(Arc::new(String::from("missing field `value`")))) };
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kd82821da() -> Tstrata_types_Result_fb6d630f { __nm_konst(10000898994418461108u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_kd82821da", k_strata_kernel_json_de_types_IndexPositio_97e2a326_kd82821da__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kddf649d0__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kddf649d0() -> Tstd_Option_28373926 { __nm_konst(18442125099293703594u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_kddf649d0", k_strata_kernel_json_de_types_IndexPositio_97e2a326_kddf649d0__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf24cbb7a__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf24cbb7a() -> Arc<String> { __nm_konst(8088424711895582219u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf24cbb7a", k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf24cbb7a__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf3ff4e8d__nm_init() -> Arc<String> {
return Arc::new(String::from("struct IndexPosition"));
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf3ff4e8d() -> Arc<String> { __nm_konst(9970609499362309629u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf3ff4e8d", k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf3ff4e8d__nm_init) }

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

pub fn k_strata_kernel_json_map_d0e81648_u(mut a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>, mut a2: Tstd_Map_f7883c28) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_6e086e87(a2);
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

fn k_strata_kernel_json_str_array_24b5415f_u_k252b1fed__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_json_str_array_24b5415f_u_k252b1fed() -> Arc<String> { __nm_konst(13674457428643263698u64, "k_strata_kernel_json_str_array_24b5415f_u_k252b1fed", k_strata_kernel_json_str_array_24b5415f_u_k252b1fed__nm_init) }

fn k_strata_kernel_json_str_array_24b5415f_u_k8945dc55__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_json_str_array_24b5415f_u_k8945dc55() -> Arc<String> { __nm_konst(17770551716989033328u64, "k_strata_kernel_json_str_array_24b5415f_u_k8945dc55", k_strata_kernel_json_str_array_24b5415f_u_k8945dc55__nm_init) }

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

pub fn k_strata_kernel_json_str_array_b756dcfb_u(mut a0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_Expr>>) -> Arc<String> {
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
t_4 = k_strata_kernel_json_str_array_b756dcfb_u_ke808e881();
t_5 = k_strata_kernel_json_str_array_b756dcfb_u_kf4c0a3cb();
return k_strata_kernel_json_str_join_b483ab00_u(t_0, t_4, t_5);
}

fn k_strata_kernel_json_str_array_b756dcfb_u_ke808e881__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_json_str_array_b756dcfb_u_ke808e881() -> Arc<String> { __nm_konst(721896411235117907u64, "k_strata_kernel_json_str_array_b756dcfb_u_ke808e881", k_strata_kernel_json_str_array_b756dcfb_u_ke808e881__nm_init) }

fn k_strata_kernel_json_str_array_b756dcfb_u_kf4c0a3cb__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_json_str_array_b756dcfb_u_kf4c0a3cb() -> Arc<String> { __nm_konst(10802097080457303668u64, "k_strata_kernel_json_str_array_b756dcfb_u_kf4c0a3cb", k_strata_kernel_json_str_array_b756dcfb_u_kf4c0a3cb__nm_init) }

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

pub fn k_strata_kernel_json_str_types_ArithOp_d390be46(mut a0: Tstrata_types_ArithOp) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArithOp::C0 => {
r_0 = k_strata_kernel_json_str_types_ArithOp_d390be46_keb7bf19f();
}
__nm_Tstrata_types_ArithOp::C1 => {
r_0 = k_strata_kernel_json_str_types_ArithOp_d390be46_kfeb2545b();
}
__nm_Tstrata_types_ArithOp::C2 => {
r_0 = k_strata_kernel_json_str_types_ArithOp_d390be46_k8c16b4de();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_str_types_ArithOp_d390be46_k8c16b4de__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Mul\""));
}

pub fn k_strata_kernel_json_str_types_ArithOp_d390be46_k8c16b4de() -> Arc<String> { __nm_konst(18005105844944355118u64, "k_strata_kernel_json_str_types_ArithOp_d390be46_k8c16b4de", k_strata_kernel_json_str_types_ArithOp_d390be46_k8c16b4de__nm_init) }

fn k_strata_kernel_json_str_types_ArithOp_d390be46_keb7bf19f__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Add\""));
}

pub fn k_strata_kernel_json_str_types_ArithOp_d390be46_keb7bf19f() -> Arc<String> { __nm_konst(12235436851670998276u64, "k_strata_kernel_json_str_types_ArithOp_d390be46_keb7bf19f", k_strata_kernel_json_str_types_ArithOp_d390be46_keb7bf19f__nm_init) }

fn k_strata_kernel_json_str_types_ArithOp_d390be46_kfeb2545b__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Sub\""));
}

pub fn k_strata_kernel_json_str_types_ArithOp_d390be46_kfeb2545b() -> Arc<String> { __nm_konst(18001772768366675570u64, "k_strata_kernel_json_str_types_ArithOp_d390be46_kfeb2545b", k_strata_kernel_json_str_types_ArithOp_d390be46_kfeb2545b__nm_init) }

pub fn k_strata_kernel_json_str_types_CmpOp_87f9ff76(mut a0: Tstrata_types_CmpOp) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
r_0 = k_strata_kernel_json_str_types_CmpOp_87f9ff76_kcd1fdf1b();
}
__nm_Tstrata_types_CmpOp::C1 => {
r_0 = k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7a82924f();
}
__nm_Tstrata_types_CmpOp::C2 => {
r_0 = k_strata_kernel_json_str_types_CmpOp_87f9ff76_k3be41a79();
}
__nm_Tstrata_types_CmpOp::C3 => {
r_0 = k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7f42e651();
}
__nm_Tstrata_types_CmpOp::C4 => {
r_0 = k_strata_kernel_json_str_types_CmpOp_87f9ff76_k67c13a3b();
}
__nm_Tstrata_types_CmpOp::C5 => {
r_0 = k_strata_kernel_json_str_types_CmpOp_87f9ff76_k6c08df44();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k3be41a79__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Lt\""));
}

pub fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k3be41a79() -> Arc<String> { __nm_konst(1192612564410519195u64, "k_strata_kernel_json_str_types_CmpOp_87f9ff76_k3be41a79", k_strata_kernel_json_str_types_CmpOp_87f9ff76_k3be41a79__nm_init) }

fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k67c13a3b__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Gt\""));
}

pub fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k67c13a3b() -> Arc<String> { __nm_konst(5646799455576112196u64, "k_strata_kernel_json_str_types_CmpOp_87f9ff76_k67c13a3b", k_strata_kernel_json_str_types_CmpOp_87f9ff76_k67c13a3b__nm_init) }

fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k6c08df44__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Ge\""));
}

pub fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k6c08df44() -> Arc<String> { __nm_konst(4849426535874406409u64, "k_strata_kernel_json_str_types_CmpOp_87f9ff76_k6c08df44", k_strata_kernel_json_str_types_CmpOp_87f9ff76_k6c08df44__nm_init) }

fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7a82924f__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Ne\""));
}

pub fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7a82924f() -> Arc<String> { __nm_konst(2687782867960996786u64, "k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7a82924f", k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7a82924f__nm_init) }

fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7f42e651__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Le\""));
}

pub fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7f42e651() -> Arc<String> { __nm_konst(5522956751979835734u64, "k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7f42e651", k_strata_kernel_json_str_types_CmpOp_87f9ff76_k7f42e651__nm_init) }

fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_kcd1fdf1b__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Eq\""));
}

pub fn k_strata_kernel_json_str_types_CmpOp_87f9ff76_kcd1fdf1b() -> Arc<String> { __nm_konst(2684853937392741010u64, "k_strata_kernel_json_str_types_CmpOp_87f9ff76_kcd1fdf1b", k_strata_kernel_json_str_types_CmpOp_87f9ff76_kcd1fdf1b__nm_init) }

pub fn k_strata_kernel_json_str_types_DurationUni_94ecd93f(mut a0: Tstrata_types_DurationUnit) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DurationUnit::C0 => {
r_0 = k_strata_kernel_json_str_types_DurationUni_94ecd93f_k54c4a276();
}
__nm_Tstrata_types_DurationUnit::C1 => {
r_0 = k_strata_kernel_json_str_types_DurationUni_94ecd93f_k572553dd();
}
__nm_Tstrata_types_DurationUnit::C2 => {
r_0 = k_strata_kernel_json_str_types_DurationUni_94ecd93f_k301f8439();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_str_types_DurationUni_94ecd93f_k301f8439__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Minutes\""));
}

pub fn k_strata_kernel_json_str_types_DurationUni_94ecd93f_k301f8439() -> Arc<String> { __nm_konst(10888116198492897697u64, "k_strata_kernel_json_str_types_DurationUni_94ecd93f_k301f8439", k_strata_kernel_json_str_types_DurationUni_94ecd93f_k301f8439__nm_init) }

fn k_strata_kernel_json_str_types_DurationUni_94ecd93f_k54c4a276__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Days\""));
}

pub fn k_strata_kernel_json_str_types_DurationUni_94ecd93f_k54c4a276() -> Arc<String> { __nm_konst(9693204565511150733u64, "k_strata_kernel_json_str_types_DurationUni_94ecd93f_k54c4a276", k_strata_kernel_json_str_types_DurationUni_94ecd93f_k54c4a276__nm_init) }

fn k_strata_kernel_json_str_types_DurationUni_94ecd93f_k572553dd__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Hours\""));
}

pub fn k_strata_kernel_json_str_types_DurationUni_94ecd93f_k572553dd() -> Arc<String> { __nm_konst(9432997769324844508u64, "k_strata_kernel_json_str_types_DurationUni_94ecd93f_k572553dd", k_strata_kernel_json_str_types_DurationUni_94ecd93f_k572553dd__nm_init) }

pub fn k_strata_kernel_json_str_types_Expr_b38783a3(mut a0: Tstrata_types_Expr) -> Arc<String> {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_11: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut v_19: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_20: Arc<String> = Arc::new(String::new());
let mut v_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_26: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_29: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut v_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut v_43: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut v_53: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>);
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut v_59: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>);
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut v_65: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut v_81: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_82: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut v_94: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut v_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_123: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut v_135: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut v_140: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut v_145: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut v_150: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_151: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_152: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_153: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: Arc<String> = Arc::new(String::new());
let mut t_168: Arc<String> = Arc::new(String::new());
let mut v_169: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_170: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_171: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_180: Arc<String> = Arc::new(String::new());
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Arc<String> = Arc::new(String::new());
let mut v_185: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_186: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_187: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_188: Arc<String> = Arc::new(String::new());
let mut t_189: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_190: Arc<String> = Arc::new(String::new());
let mut t_191: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_192: Arc<String> = Arc::new(String::new());
let mut t_193: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_194: Arc<String> = Arc::new(String::new());
let mut t_195: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Arc<String> = Arc::new(String::new());
let mut t_200: Arc<String> = Arc::new(String::new());
let mut v_201: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_202: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut t_206: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_207: Arc<String> = Arc::new(String::new());
let mut t_208: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_209: Arc<String> = Arc::new(String::new());
let mut t_210: Arc<String> = Arc::new(String::new());
let mut t_211: Arc<String> = Arc::new(String::new());
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: Arc<String> = Arc::new(String::new());
let mut v_214: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_215: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_216: Arc<String> = Arc::new(String::new());
let mut t_217: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_218: Arc<String> = Arc::new(String::new());
let mut t_219: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_220: Arc<String> = Arc::new(String::new());
let mut t_221: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_222: Arc<String> = Arc::new(String::new());
let mut t_223: Arc<String> = Arc::new(String::new());
let mut t_224: Arc<String> = Arc::new(String::new());
let mut t_225: Arc<String> = Arc::new(String::new());
let mut t_226: Arc<String> = Arc::new(String::new());
let mut v_227: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_228: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_229: Arc<String> = Arc::new(String::new());
let mut t_230: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_231: Arc<String> = Arc::new(String::new());
let mut t_232: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_233: Arc<String> = Arc::new(String::new());
let mut t_234: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_235: Arc<String> = Arc::new(String::new());
let mut t_236: Arc<String> = Arc::new(String::new());
let mut t_237: Arc<String> = Arc::new(String::new());
let mut t_238: Arc<String> = Arc::new(String::new());
let mut t_239: Arc<String> = Arc::new(String::new());
let mut v_240: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_241: Arc<String> = Arc::new(String::new());
let mut t_242: Arc<String> = Arc::new(String::new());
let mut t_243: Arc<String> = Arc::new(String::new());
let mut t_244: Arc<String> = Arc::new(String::new());
let mut r_245: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_json_str_types_Expr_b38783a3_k94660cf8();
t_2 = k_strata_kernel_json_str_types_Value_7f808bc4(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
t_7 = k_strata_kernel_json_str_types_Expr_b38783a3_kf5c30f5b();
t_8 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_9 = k_strata_kernel_json_str_types_Scope_ed26290c(v_5);
t_10 = { let mut __t = t_8; let __v = t_9; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_12 = k_strata_kernel_json_str_via_633b9aef_u(t_11, v_6);
t_13 = { let mut __t = t_10; let __v = t_12; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_14 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_15 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_16 = k_strata_kernel_json_str_join_b483ab00_u(t_13, t_14, t_15);
t_17 = __nm_cat(t_7, &*{t_16});
t_18 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_17, &*{t_18});
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_19 = __f0;
v_20 = __f1;
v_21 = __f2;
t_22 = k_strata_kernel_json_str_types_Expr_b38783a3_k745aeb17();
t_23 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_24 = k_strata_kernel_json_str_types_Scope_ed26290c(v_19);
t_25 = { let mut __t = t_23; let __v = t_24; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_27 = k_strata_kernel_json_str_via_633b9aef_u(t_26, v_20);
t_28 = { let mut __t = t_25; let __v = t_27; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_30 = k_strata_kernel_json_str_via_633b9aef_u(t_29, v_21);
t_31 = { let mut __t = t_28; let __v = t_30; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_32 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_33 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_34 = k_strata_kernel_json_str_join_b483ab00_u(t_31, t_32, t_33);
t_35 = __nm_cat(t_22, &*{t_34});
t_36 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_35, &*{t_36});
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_37 = __f0;
t_38 = k_strata_kernel_json_str_types_Expr_b38783a3_k239e952e();
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_40 = k_strata_kernel_json_str_via_633b9aef_u(t_39, v_37);
t_41 = __nm_cat(t_38, &*{t_40});
t_42 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_41, &*{t_42});
}
__nm_Tstrata_types_Expr::C4 => {
r_245 = k_strata_kernel_json_str_types_Expr_b38783a3_k6615bb62();
}
__nm_Tstrata_types_Expr::C5 => {
r_245 = k_strata_kernel_json_str_types_Expr_b38783a3_ke7d01b8f();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_43 = __f0;
t_44 = k_strata_kernel_json_str_types_Expr_b38783a3_k7467b199();
t_45 = k_strata_kernel_json_str_types_RoleId_23b87417(v_43);
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_46, &*{t_47});
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_48 = __f0;
t_49 = k_strata_kernel_json_str_types_Expr_b38783a3_k1c5b5d82();
t_50 = k_strata_kernel_json_str_types_Expr_b38783a3(v_48);
t_51 = __nm_cat(t_49, &*{t_50});
t_52 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_51, &*{t_52});
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_53 = __f0;
t_54 = k_strata_kernel_json_str_types_Expr_b38783a3_kfb822437();
t_55 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_json_str_types_Expr_b38783a3(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_56 = k_strata_kernel_json_str_array_b756dcfb_u(t_55, v_53);
t_57 = __nm_cat(t_54, &*{t_56});
t_58 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_57, &*{t_58});
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_59 = __f0;
t_60 = k_strata_kernel_json_str_types_Expr_b38783a3_kf0e18b08();
t_61 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_json_str_types_Expr_b38783a3(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_62 = k_strata_kernel_json_str_array_b756dcfb_u(t_61, v_59);
t_63 = __nm_cat(t_60, &*{t_62});
t_64 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_63, &*{t_64});
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_65 = __f0;
v_66 = __f1;
v_67 = __f2;
t_68 = k_strata_kernel_json_str_types_Expr_b38783a3_k9e398f1f();
t_69 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_70 = k_strata_kernel_json_str_types_CmpOp_87f9ff76(v_65);
t_71 = { let mut __t = t_69; let __v = t_70; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_72 = k_strata_kernel_json_str_types_Expr_b38783a3(v_66);
t_73 = { let mut __t = t_71; let __v = t_72; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_74 = k_strata_kernel_json_str_types_Expr_b38783a3(v_67);
t_75 = { let mut __t = t_73; let __v = t_74; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_76 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_77 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_78 = k_strata_kernel_json_str_join_b483ab00_u(t_75, t_76, t_77);
t_79 = __nm_cat(t_68, &*{t_78});
t_80 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_79, &*{t_80});
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_81 = __f0;
v_82 = __f1;
t_83 = k_strata_kernel_json_str_types_Expr_b38783a3_kfa1cfd48();
t_84 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_85 = k_strata_kernel_json_str_types_Expr_b38783a3(v_81);
t_86 = { let mut __t = t_84; let __v = t_85; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_87 = k_strata_kernel_json_str_types_Expr_b38783a3(v_82);
t_88 = { let mut __t = t_86; let __v = t_87; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_89 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_90 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_91 = k_strata_kernel_json_str_join_b483ab00_u(t_88, t_89, t_90);
t_92 = __nm_cat(t_83, &*{t_91});
t_93 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_92, &*{t_93});
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_94 = __f0;
t_95 = k_strata_kernel_json_str_types_Expr_b38783a3_k682185e9();
t_96 = k_strata_kernel_json_str_types_Expr_b38783a3(v_94);
t_97 = __nm_cat(t_95, &*{t_96});
t_98 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_97, &*{t_98});
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_99 = __f0;
t_100 = k_strata_kernel_json_str_types_Expr_b38783a3_kc8519baf();
t_101 = k_strata_kernel_json_str_types_Expr_b38783a3(v_99);
t_102 = __nm_cat(t_100, &*{t_101});
t_103 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_102, &*{t_103});
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_104 = __f0;
t_105 = k_strata_kernel_json_str_types_Expr_b38783a3_kdcb02a5c();
t_106 = k_strata_kernel_json_str_types_Expr_b38783a3(v_104);
t_107 = __nm_cat(t_105, &*{t_106});
t_108 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_107, &*{t_108});
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_109 = __f0;
v_110 = __f1;
t_111 = k_strata_kernel_json_str_types_Expr_b38783a3_kd66a0c6b();
t_112 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_113 = k_strata_kernel_json_str_types_Expr_b38783a3(v_109);
t_114 = { let mut __t = t_112; let __v = t_113; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_115 = k_strata_kernel_json_str_types_Expr_b38783a3(v_110);
t_116 = { let mut __t = t_114; let __v = t_115; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_117 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_118 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_119 = k_strata_kernel_json_str_join_b483ab00_u(t_116, t_117, t_118);
t_120 = __nm_cat(t_111, &*{t_119});
t_121 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_120, &*{t_121});
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_122 = __f0;
v_123 = __f1;
t_124 = k_strata_kernel_json_str_types_Expr_b38783a3_k0ff7c60e();
t_125 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_126 = k_strata_kernel_json_str_types_Expr_b38783a3(v_122);
t_127 = { let mut __t = t_125; let __v = t_126; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_128 = k_strata_kernel_json_str_types_Expr_b38783a3(v_123);
t_129 = { let mut __t = t_127; let __v = t_128; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_130 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_131 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_132 = k_strata_kernel_json_str_join_b483ab00_u(t_129, t_130, t_131);
t_133 = __nm_cat(t_124, &*{t_132});
t_134 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_133, &*{t_134});
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_135 = __f0;
t_136 = k_strata_kernel_json_str_types_Expr_b38783a3_kdfe3dd82();
t_137 = k_strata_kernel_json_str_types_Expr_b38783a3(v_135);
t_138 = __nm_cat(t_136, &*{t_137});
t_139 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_138, &*{t_139});
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_140 = __f0;
t_141 = k_strata_kernel_json_str_types_Expr_b38783a3_ke44654c2();
t_142 = k_strata_kernel_json_str_types_Expr_b38783a3(v_140);
t_143 = __nm_cat(t_141, &*{t_142});
t_144 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_143, &*{t_144});
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_145 = __f0;
t_146 = k_strata_kernel_json_str_types_Expr_b38783a3_kb5bdf964();
t_147 = k_strata_kernel_json_str_types_Expr_b38783a3(v_145);
t_148 = __nm_cat(t_146, &*{t_147});
t_149 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_148, &*{t_149});
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_150 = __f0;
v_151 = __f1;
v_152 = __f2;
v_153 = __f3;
t_154 = k_strata_kernel_json_str_types_Expr_b38783a3_kb3cf1f8d();
t_155 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_156 = k_strata_kernel_json_str_types_Expr_b38783a3(v_150);
t_157 = { let mut __t = t_155; let __v = t_156; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_158 = k_strata_kernel_json_str_types_Expr_b38783a3(v_151);
t_159 = { let mut __t = t_157; let __v = t_158; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_160 = k_strata_kernel_json_str_types_Expr_b38783a3(v_152);
t_161 = { let mut __t = t_159; let __v = t_160; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_162 = k_strata_kernel_json_str_types_Expr_b38783a3(v_153);
t_163 = { let mut __t = t_161; let __v = t_162; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_164 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_165 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_166 = k_strata_kernel_json_str_join_b483ab00_u(t_163, t_164, t_165);
t_167 = __nm_cat(t_154, &*{t_166});
t_168 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_167, &*{t_168});
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_169 = __f0;
v_170 = __f1;
v_171 = __f2;
t_172 = k_strata_kernel_json_str_types_Expr_b38783a3_k0e4b09f2();
t_173 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_174 = k_strata_kernel_json_str_types_Expr_b38783a3(v_169);
t_175 = { let mut __t = t_173; let __v = t_174; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_176 = k_strata_kernel_json_str_types_Expr_b38783a3(v_170);
t_177 = { let mut __t = t_175; let __v = t_176; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_178 = k_strata_kernel_json_str_types_Expr_b38783a3(v_171);
t_179 = { let mut __t = t_177; let __v = t_178; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_180 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_181 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_182 = k_strata_kernel_json_str_join_b483ab00_u(t_179, t_180, t_181);
t_183 = __nm_cat(t_172, &*{t_182});
t_184 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_183, &*{t_184});
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_185 = __f0;
v_186 = __f1;
v_187 = __f2;
t_188 = k_strata_kernel_json_str_types_Expr_b38783a3_k4ef659ec();
t_189 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_190 = k_strata_kernel_json_str_types_ArithOp_d390be46(v_185);
t_191 = { let mut __t = t_189; let __v = t_190; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_192 = k_strata_kernel_json_str_types_Expr_b38783a3(v_186);
t_193 = { let mut __t = t_191; let __v = t_192; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_194 = k_strata_kernel_json_str_types_Expr_b38783a3(v_187);
t_195 = { let mut __t = t_193; let __v = t_194; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_196 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_197 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_198 = k_strata_kernel_json_str_join_b483ab00_u(t_195, t_196, t_197);
t_199 = __nm_cat(t_188, &*{t_198});
t_200 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_199, &*{t_200});
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_201 = __f0;
v_202 = __f1;
t_203 = k_strata_kernel_json_str_types_Expr_b38783a3_kd7b92192();
t_204 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_205 = k_strata_kernel_json_str_types_Expr_b38783a3(v_201);
t_206 = { let mut __t = t_204; let __v = t_205; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_207 = k_strata_kernel_json_str_types_Expr_b38783a3(v_202);
t_208 = { let mut __t = t_206; let __v = t_207; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_209 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_210 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_211 = k_strata_kernel_json_str_join_b483ab00_u(t_208, t_209, t_210);
t_212 = __nm_cat(t_203, &*{t_211});
t_213 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_212, &*{t_213});
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_214 = __f0;
v_215 = __f1;
t_216 = k_strata_kernel_json_str_types_Expr_b38783a3_kf5b8a6d0();
t_217 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_218 = k_strata_kernel_json_str_types_DurationUni_94ecd93f(v_214);
t_219 = { let mut __t = t_217; let __v = t_218; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_220 = k_strata_kernel_json_str_types_Expr_b38783a3(v_215);
t_221 = { let mut __t = t_219; let __v = t_220; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_222 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_223 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_224 = k_strata_kernel_json_str_join_b483ab00_u(t_221, t_222, t_223);
t_225 = __nm_cat(t_216, &*{t_224});
t_226 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_225, &*{t_226});
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_227 = __f0;
v_228 = __f1;
t_229 = k_strata_kernel_json_str_types_Expr_b38783a3_k5185e6f4();
t_230 = k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c();
t_231 = k_strata_kernel_json_str_types_Expr_b38783a3(v_227);
t_232 = { let mut __t = t_230; let __v = t_231; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_233 = k_strata_kernel_json_str_types_Expr_b38783a3(v_228);
t_234 = { let mut __t = t_232; let __v = t_233; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_235 = k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1();
t_236 = k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294();
t_237 = k_strata_kernel_json_str_join_b483ab00_u(t_234, t_235, t_236);
t_238 = __nm_cat(t_229, &*{t_237});
t_239 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_238, &*{t_239});
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_240 = __f0;
t_241 = k_strata_kernel_json_str_types_Expr_b38783a3_k96bb2a32();
t_242 = k_strata_kernel_json_str_types_Expr_b38783a3(v_240);
t_243 = __nm_cat(t_241, &*{t_242});
t_244 = k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58();
r_245 = __nm_cat(t_243, &*{t_244});
}
_ => {
__nm_trap();
}
}
}
return r_245;
}

fn k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c() -> Arc<Vec<Arc<String>>> { __nm_konst(4620725948087169758u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c", k_strata_kernel_json_str_types_Expr_b38783a3_k08b4816c__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k0e4b09f2__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"If\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k0e4b09f2() -> Arc<String> { __nm_konst(17625757758401483651u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k0e4b09f2", k_strata_kernel_json_str_types_Expr_b38783a3_k0e4b09f2__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k0ff7c60e__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"StartsWith\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k0ff7c60e() -> Arc<String> { __nm_konst(2419209979778693760u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k0ff7c60e", k_strata_kernel_json_str_types_Expr_b38783a3_k0ff7c60e__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k1c5b5d82__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Not\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k1c5b5d82() -> Arc<String> { __nm_konst(15580855969563679572u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k1c5b5d82", k_strata_kernel_json_str_types_Expr_b38783a3_k1c5b5d82__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k239e952e__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Param\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k239e952e() -> Arc<String> { __nm_konst(3782655917471604250u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k239e952e", k_strata_kernel_json_str_types_Expr_b38783a3_k239e952e__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k4ef659ec__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Arith\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k4ef659ec() -> Arc<String> { __nm_konst(4083013399761198250u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k4ef659ec", k_strata_kernel_json_str_types_Expr_b38783a3_k4ef659ec__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k5185e6f4__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Concat\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k5185e6f4() -> Arc<String> { __nm_konst(4808789871343795849u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k5185e6f4", k_strata_kernel_json_str_types_Expr_b38783a3_k5185e6f4__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k6615bb62__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Now\""));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k6615bb62() -> Arc<String> { __nm_konst(9469635906662568744u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k6615bb62", k_strata_kernel_json_str_types_Expr_b38783a3_k6615bb62__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k682185e9__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"IsNull\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k682185e9() -> Arc<String> { __nm_konst(9678364488019651913u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k682185e9", k_strata_kernel_json_str_types_Expr_b38783a3_k682185e9__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k745aeb17__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Through\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k745aeb17() -> Arc<String> { __nm_konst(3029992494511275084u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k745aeb17", k_strata_kernel_json_str_types_Expr_b38783a3_k745aeb17__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k7467b199__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"HasRole\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k7467b199() -> Arc<String> { __nm_konst(7917285980887141320u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k7467b199", k_strata_kernel_json_str_types_Expr_b38783a3_k7467b199__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k94660cf8__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Lit\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k94660cf8() -> Arc<String> { __nm_konst(1344344098500060456u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k94660cf8", k_strata_kernel_json_str_types_Expr_b38783a3_k94660cf8__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1() -> Arc<String> { __nm_konst(14717038799041285720u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1", k_strata_kernel_json_str_types_Expr_b38783a3_k95ed37a1__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k96bb2a32__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Text\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k96bb2a32() -> Arc<String> { __nm_konst(12065071361606019062u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k96bb2a32", k_strata_kernel_json_str_types_Expr_b38783a3_k96bb2a32__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_k9e398f1f__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Cmp\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_k9e398f1f() -> Arc<String> { __nm_konst(2938792859510468277u64, "k_strata_kernel_json_str_types_Expr_b38783a3_k9e398f1f", k_strata_kernel_json_str_types_Expr_b38783a3_k9e398f1f__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kb3cf1f8d__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"AncestorOf\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kb3cf1f8d() -> Arc<String> { __nm_konst(11184701607513675251u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kb3cf1f8d", k_strata_kernel_json_str_types_Expr_b38783a3_kb3cf1f8d__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kb5bdf964__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"IsEmoji\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kb5bdf964() -> Arc<String> { __nm_konst(15295871437556318387u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kb5bdf964", k_strata_kernel_json_str_types_Expr_b38783a3_kb5bdf964__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kc8519baf__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Len\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kc8519baf() -> Arc<String> { __nm_konst(15562471201783924484u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kc8519baf", k_strata_kernel_json_str_types_Expr_b38783a3_kc8519baf__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kd66a0c6b__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Contains\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kd66a0c6b() -> Arc<String> { __nm_konst(5387960548961483241u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kd66a0c6b", k_strata_kernel_json_str_types_Expr_b38783a3_kd66a0c6b__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kd7b92192__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"MsBetween\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kd7b92192() -> Arc<String> { __nm_konst(11798756952132330283u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kd7b92192", k_strata_kernel_json_str_types_Expr_b38783a3_kd7b92192__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kdcb02a5c__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Lower\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kdcb02a5c() -> Arc<String> { __nm_konst(15547563599393463034u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kdcb02a5c", k_strata_kernel_json_str_types_Expr_b38783a3_kdcb02a5c__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kdfe3dd82__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"IsSlug\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kdfe3dd82() -> Arc<String> { __nm_konst(4178630464390093117u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kdfe3dd82", k_strata_kernel_json_str_types_Expr_b38783a3_kdfe3dd82__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58() -> Arc<String> { __nm_konst(14217471729944923224u64, "k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58", k_strata_kernel_json_str_types_Expr_b38783a3_ke36b6a58__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_ke44654c2__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Graphemes\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_ke44654c2() -> Arc<String> { __nm_konst(3934143100781974769u64, "k_strata_kernel_json_str_types_Expr_b38783a3_ke44654c2", k_strata_kernel_json_str_types_Expr_b38783a3_ke44654c2__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_ke7d01b8f__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Principal\""));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_ke7d01b8f() -> Arc<String> { __nm_konst(1310716546797432033u64, "k_strata_kernel_json_str_types_Expr_b38783a3_ke7d01b8f", k_strata_kernel_json_str_types_Expr_b38783a3_ke7d01b8f__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kf0e18b08__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Or\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kf0e18b08() -> Arc<String> { __nm_konst(3937670910522909867u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kf0e18b08", k_strata_kernel_json_str_types_Expr_b38783a3_kf0e18b08__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kf5b8a6d0__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Duration\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kf5b8a6d0() -> Arc<String> { __nm_konst(1456218913348237010u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kf5b8a6d0", k_strata_kernel_json_str_types_Expr_b38783a3_kf5b8a6d0__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kf5c30f5b__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"Var\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kf5c30f5b() -> Arc<String> { __nm_konst(1883646053616442944u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kf5c30f5b", k_strata_kernel_json_str_types_Expr_b38783a3_kf5c30f5b__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294() -> Arc<String> { __nm_konst(17801879797717495061u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294", k_strata_kernel_json_str_types_Expr_b38783a3_kf9618294__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kfa1cfd48__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"In\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kfa1cfd48() -> Arc<String> { __nm_konst(12405074475893256990u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kfa1cfd48", k_strata_kernel_json_str_types_Expr_b38783a3_kfa1cfd48__nm_init) }

fn k_strata_kernel_json_str_types_Expr_b38783a3_kfb822437__nm_init() -> Arc<String> {
return Arc::new(String::from("{\"And\":"));
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3_kfb822437() -> Arc<String> { __nm_konst(13665678982408591457u64, "k_strata_kernel_json_str_types_Expr_b38783a3_kfb822437", k_strata_kernel_json_str_types_Expr_b38783a3_kfb822437__nm_init) }

pub fn k_strata_kernel_json_str_types_IndexPositi_cd796eea(mut a0: Tstrata_types_IndexPosition) -> Arc<String> {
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
let mut t_10: Arc<String> = Arc::new(String::new());
x_0 = k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1791c923();
t_1 = k_strata_kernel_json_str_types_IndexPositi_cd796eea_kb5039e82();
t_2 = k_strata_kernel_json_str_types_Value_7f808bc4(a0.f_0);
t_3 = __nm_cat(t_1, &*{t_2});
x_4 = { let mut __t = x_0; let __v = t_3; __nm_push("strata.kernel.json.str.types.IndexPosition", &mut __t, __v); __t };
t_5 = k_strata_kernel_json_str_types_IndexPositi_cd796eea_k69fecf2a();
t_6 = k_strata_kernel_json_str_types_RecordId_d5579923(a0.f_1);
t_7 = __nm_cat(t_5, &*{t_6});
x_8 = { let mut __t = x_4; let __v = t_7; __nm_push("strata.kernel.json.str.types.IndexPosition", &mut __t, __v); __t };
t_9 = k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1c8bc576();
t_10 = k_strata_kernel_json_str_types_IndexPositi_cd796eea_k94a64fd1();
return k_strata_kernel_json_str_join_b483ab00_u(x_8, t_9, t_10);
}

fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1791c923__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1791c923() -> Arc<Vec<Arc<String>>> { __nm_konst(1111700065804287754u64, "k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1791c923", k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1791c923__nm_init) }

fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1c8bc576__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1c8bc576() -> Arc<String> { __nm_konst(15045250937419920571u64, "k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1c8bc576", k_strata_kernel_json_str_types_IndexPositi_cd796eea_k1c8bc576__nm_init) }

fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_k69fecf2a__nm_init() -> Arc<String> {
return Arc::new(String::from("\"id\":"));
}

pub fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_k69fecf2a() -> Arc<String> { __nm_konst(16365383117495102972u64, "k_strata_kernel_json_str_types_IndexPositi_cd796eea_k69fecf2a", k_strata_kernel_json_str_types_IndexPositi_cd796eea_k69fecf2a__nm_init) }

fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_k94a64fd1__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_k94a64fd1() -> Arc<String> { __nm_konst(4511220816180988854u64, "k_strata_kernel_json_str_types_IndexPositi_cd796eea_k94a64fd1", k_strata_kernel_json_str_types_IndexPositi_cd796eea_k94a64fd1__nm_init) }

fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_kb5039e82__nm_init() -> Arc<String> {
return Arc::new(String::from("\"value\":"));
}

pub fn k_strata_kernel_json_str_types_IndexPositi_cd796eea_kb5039e82() -> Arc<String> { __nm_konst(6234545448146643823u64, "k_strata_kernel_json_str_types_IndexPositi_cd796eea_kb5039e82", k_strata_kernel_json_str_types_IndexPositi_cd796eea_kb5039e82__nm_init) }

pub fn k_strata_kernel_json_str_types_RecordId_d5579923(mut a0: Tstrata_types_RecordId) -> Arc<String> {
let mut t_0: Arc<dyn Fn(u64) -> Tstrata_types_Json> = (Arc::new(|_p0: u64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>);
t_0 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
return k_strata_kernel_json_str_via_557ae7ec_u(t_0, a0.f_0);
}

pub fn k_strata_kernel_json_str_types_RoleId_23b87417(mut a0: Tstrata_types_RoleId) -> Arc<String> {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
return k_strata_kernel_json_str_via_633b9aef_u(t_0, a0.f_0);
}

pub fn k_strata_kernel_json_str_types_Scope_ed26290c(mut a0: Tstrata_types_Scope) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_0 = k_strata_kernel_json_str_types_Scope_ed26290c_k18426dcf();
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = k_strata_kernel_json_str_types_Scope_ed26290c_k782b21a1();
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = k_strata_kernel_json_str_types_Scope_ed26290c_kd88edbe7();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_str_types_Scope_ed26290c_k18426dcf__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Record\""));
}

pub fn k_strata_kernel_json_str_types_Scope_ed26290c_k18426dcf() -> Arc<String> { __nm_konst(11085668876977081702u64, "k_strata_kernel_json_str_types_Scope_ed26290c_k18426dcf", k_strata_kernel_json_str_types_Scope_ed26290c_k18426dcf__nm_init) }

fn k_strata_kernel_json_str_types_Scope_ed26290c_k782b21a1__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Old\""));
}

pub fn k_strata_kernel_json_str_types_Scope_ed26290c_k782b21a1() -> Arc<String> { __nm_konst(7608664506575819231u64, "k_strata_kernel_json_str_types_Scope_ed26290c_k782b21a1", k_strata_kernel_json_str_types_Scope_ed26290c_k782b21a1__nm_init) }

fn k_strata_kernel_json_str_types_Scope_ed26290c_kd88edbe7__nm_init() -> Arc<String> {
return Arc::new(String::from("\"New\""));
}

pub fn k_strata_kernel_json_str_types_Scope_ed26290c_kd88edbe7() -> Arc<String> { __nm_konst(15186659397304381128u64, "k_strata_kernel_json_str_types_Scope_ed26290c_kd88edbe7", k_strata_kernel_json_str_types_Scope_ed26290c_kd88edbe7__nm_init) }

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

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb(mut a0: Tstrata_types_EntityKind) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EntityKind::C0 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_kb15f3b38();
}
__nm_Tstrata_types_EntityKind::C1 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k0840fddc();
}
__nm_Tstrata_types_EntityKind::C2 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k5d5c98e7();
}
__nm_Tstrata_types_EntityKind::C3 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_ka9e7efec();
}
__nm_Tstrata_types_EntityKind::C4 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_ke8711736();
}
__nm_Tstrata_types_EntityKind::C5 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k884e402c();
}
__nm_Tstrata_types_EntityKind::C6 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_ke0c7e1d9();
}
__nm_Tstrata_types_EntityKind::C7 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_kb8c84ffa();
}
__nm_Tstrata_types_EntityKind::C8 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k970c0767();
}
__nm_Tstrata_types_EntityKind::C9 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_keba15940();
}
__nm_Tstrata_types_EntityKind::C10 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_kb6ea43b7();
}
__nm_Tstrata_types_EntityKind::C11 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k3aaf0763();
}
__nm_Tstrata_types_EntityKind::C12 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k5219931f();
}
__nm_Tstrata_types_EntityKind::C13 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k305e05db();
}
__nm_Tstrata_types_EntityKind::C14 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_kfd041081();
}
__nm_Tstrata_types_EntityKind::C15 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k07b22bf1();
}
__nm_Tstrata_types_EntityKind::C16 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k702696e4();
}
__nm_Tstrata_types_EntityKind::C17 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k5f01c1a8();
}
__nm_Tstrata_types_EntityKind::C18 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k43c770bc();
}
__nm_Tstrata_types_EntityKind::C19 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k37b2a990();
}
__nm_Tstrata_types_EntityKind::C20 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k6c928e98();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k07b22bf1__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("trigger")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k07b22bf1() -> Tstrata_types_Json { __nm_konst(6832825809948879907u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k07b22bf1", k_strata_kernel_json_types_EntityKind_855dc9bb_k07b22bf1__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k0840fddc__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("role")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k0840fddc() -> Tstrata_types_Json { __nm_konst(1527471904893506416u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k0840fddc", k_strata_kernel_json_types_EntityKind_855dc9bb_k0840fddc__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k305e05db__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("notice-template")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k305e05db() -> Tstrata_types_Json { __nm_konst(2712711270994771197u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k305e05db", k_strata_kernel_json_types_EntityKind_855dc9bb_k305e05db__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k37b2a990__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("hold-rule")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k37b2a990() -> Tstrata_types_Json { __nm_konst(6142132636150577130u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k37b2a990", k_strata_kernel_json_types_EntityKind_855dc9bb_k37b2a990__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k3aaf0763__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("ledger-limit")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k3aaf0763() -> Tstrata_types_Json { __nm_konst(7140097895932040627u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k3aaf0763", k_strata_kernel_json_types_EntityKind_855dc9bb_k3aaf0763__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k43c770bc__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("ui-element")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k43c770bc() -> Tstrata_types_Json { __nm_konst(6248126185077931933u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k43c770bc", k_strata_kernel_json_types_EntityKind_855dc9bb_k43c770bc__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k5219931f__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("mail-template")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k5219931f() -> Tstrata_types_Json { __nm_konst(253598931160031285u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k5219931f", k_strata_kernel_json_types_EntityKind_855dc9bb_k5219931f__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k5d5c98e7__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("capability")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k5d5c98e7() -> Tstrata_types_Json { __nm_konst(14931886570869422048u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k5d5c98e7", k_strata_kernel_json_types_EntityKind_855dc9bb_k5d5c98e7__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k5f01c1a8__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("operation")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k5f01c1a8() -> Tstrata_types_Json { __nm_konst(17472086193006502547u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k5f01c1a8", k_strata_kernel_json_types_EntityKind_855dc9bb_k5f01c1a8__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k6c928e98__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("separation")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k6c928e98() -> Tstrata_types_Json { __nm_konst(14102005346472690003u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k6c928e98", k_strata_kernel_json_types_EntityKind_855dc9bb_k6c928e98__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k702696e4__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("automation")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k702696e4() -> Tstrata_types_Json { __nm_konst(15023806210011040713u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k702696e4", k_strata_kernel_json_types_EntityKind_855dc9bb_k702696e4__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k884e402c__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("query")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k884e402c() -> Tstrata_types_Json { __nm_konst(7836581115957808459u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k884e402c", k_strata_kernel_json_types_EntityKind_855dc9bb_k884e402c__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k970c0767__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("setting")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k970c0767() -> Tstrata_types_Json { __nm_konst(1783761264701572147u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k970c0767", k_strata_kernel_json_types_EntityKind_855dc9bb_k970c0767__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_ka9e7efec__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("policy")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_ka9e7efec() -> Tstrata_types_Json { __nm_konst(6657577714015350081u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_ka9e7efec", k_strata_kernel_json_types_EntityKind_855dc9bb_ka9e7efec__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_kb15f3b38__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("object")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_kb15f3b38() -> Tstrata_types_Json { __nm_konst(1866143561158714301u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_kb15f3b38", k_strata_kernel_json_types_EntityKind_855dc9bb_kb15f3b38__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_kb6ea43b7__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("ledger-pool")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_kb6ea43b7() -> Tstrata_types_Json { __nm_konst(16146309926865276288u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_kb6ea43b7", k_strata_kernel_json_types_EntityKind_855dc9bb_kb6ea43b7__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_kb8c84ffa__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("segment")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_kb8c84ffa() -> Tstrata_types_Json { __nm_konst(11002684689843080237u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_kb8c84ffa", k_strata_kernel_json_types_EntityKind_855dc9bb_kb8c84ffa__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_ke0c7e1d9__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("view")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_ke0c7e1d9() -> Tstrata_types_Json { __nm_konst(18062560636324981976u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_ke0c7e1d9", k_strata_kernel_json_types_EntityKind_855dc9bb_ke0c7e1d9__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_ke8711736__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("workflow")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_ke8711736() -> Tstrata_types_Json { __nm_konst(6123433692808771002u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_ke8711736", k_strata_kernel_json_types_EntityKind_855dc9bb_ke8711736__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_keba15940__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("ledger-unit")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_keba15940() -> Tstrata_types_Json { __nm_konst(5370502159944844153u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_keba15940", k_strata_kernel_json_types_EntityKind_855dc9bb_keba15940__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_kfd041081__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("token")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_kfd041081() -> Tstrata_types_Json { __nm_konst(17774150356757887855u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_kfd041081", k_strata_kernel_json_types_EntityKind_855dc9bb_kfd041081__nm_init) }

pub fn k_strata_kernel_json_types_TenantOperation_7d0fdbff(mut a0: Tstrata_types_TenantOperationId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c(mut a0: Tstrata_types_UiAction) -> Tstrata_types_Json {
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
let mut v_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_28: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_41: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_45: Tstrata_types_UiWhenRefused = Tstrata_types_UiWhenRefused::__nm_zero();
let mut t_46: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_49: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_50: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_UiAction_c921e25c_k179e7700();
t_3 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_UiAction_c921e25c_kceeec073();
t_7 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_UiAction_c921e25c_k167c918b();
t_11 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(a0.f_2);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_11);
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = x_12;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_types_UiAction_c921e25c_k58db4e25();
t_16 = k_strata_kernel_json_str_a5e0b490(v_13);
r_17 = k_std_map_insert_a965dc39_u(t_14, x_12, t_15, t_16);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_23 = x_18;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_19 = __f0;
t_20 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_21 = k_strata_kernel_json_types_UiAction_c921e25c_ke0776a8a();
t_22 = k_strata_kernel_json_str_a5e0b490(v_19);
r_23 = k_std_map_insert_a965dc39_u(t_20, x_18, t_21, t_22);
}
_ => {
__nm_trap();
}
}
}
x_24 = r_23;
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_26 = k_strata_kernel_json_types_UiAction_c921e25c_kca61c903();
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_29 = k_strata_kernel_json_map_d0e81648_u(t_27, t_28, a0.f_5);
x_30 = k_std_map_insert_a965dc39_u(t_25, x_24, t_26, t_29);
{ let __nm_s = a0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_35 = x_30;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_31 = __f0;
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_33 = k_strata_kernel_json_types_UiAction_c921e25c_kc751725b();
t_34 = k_strata_kernel_json_str_a5e0b490(v_31);
r_35 = k_std_map_insert_a965dc39_u(t_32, x_30, t_33, t_34);
}
_ => {
__nm_trap();
}
}
}
x_36 = r_35;
t_37 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_json_types_UiAction_c921e25c_k43fc000b();
t_39 = k_strata_kernel_json_types_UiOutcome_c6855db9(a0.f_7);
x_40 = k_std_map_insert_a965dc39_u(t_37, x_36, t_38, t_39);
t_41 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_42 = k_strata_kernel_json_types_UiAction_c921e25c_k736ffe46();
t_43 = k_strata_kernel_json_types_UiErrorDisplay_97699ecb(a0.f_8);
x_44 = k_std_map_insert_a965dc39_u(t_41, x_40, t_42, t_43);
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3624ff86::C0 => {
r_49 = x_44;
}
__nm_Tstd_Option_3624ff86::C1(__f0) => {
v_45 = __f0;
t_46 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_47 = k_strata_kernel_json_types_UiAction_c921e25c_k57bd7d5f();
t_48 = k_strata_kernel_json_types_UiWhenRefused_851389c3(v_45);
r_49 = k_std_map_insert_a965dc39_u(t_46, x_44, t_47, t_48);
}
_ => {
__nm_trap();
}
}
}
x_50 = r_49;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_50)) };
}

fn k_strata_kernel_json_types_UiAction_c921e25c_k167c918b__nm_init() -> Arc<String> {
return Arc::new(String::from("operation"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_k167c918b() -> Arc<String> { __nm_konst(791136033820077701u64, "k_strata_kernel_json_types_UiAction_c921e25c_k167c918b", k_strata_kernel_json_types_UiAction_c921e25c_k167c918b__nm_init) }

fn k_strata_kernel_json_types_UiAction_c921e25c_k179e7700__nm_init() -> Arc<String> {
return Arc::new(String::from("screen"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_k179e7700() -> Arc<String> { __nm_konst(16739568955672745613u64, "k_strata_kernel_json_types_UiAction_c921e25c_k179e7700", k_strata_kernel_json_types_UiAction_c921e25c_k179e7700__nm_init) }

fn k_strata_kernel_json_types_UiAction_c921e25c_k43fc000b__nm_init() -> Arc<String> {
return Arc::new(String::from("on_success"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_k43fc000b() -> Arc<String> { __nm_konst(11302764775797817736u64, "k_strata_kernel_json_types_UiAction_c921e25c_k43fc000b", k_strata_kernel_json_types_UiAction_c921e25c_k43fc000b__nm_init) }

fn k_strata_kernel_json_types_UiAction_c921e25c_k57bd7d5f__nm_init() -> Arc<String> {
return Arc::new(String::from("when_refused"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_k57bd7d5f() -> Arc<String> { __nm_konst(15433460206152190049u64, "k_strata_kernel_json_types_UiAction_c921e25c_k57bd7d5f", k_strata_kernel_json_types_UiAction_c921e25c_k57bd7d5f__nm_init) }

fn k_strata_kernel_json_types_UiAction_c921e25c_k58db4e25__nm_init() -> Arc<String> {
return Arc::new(String::from("form"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_k58db4e25() -> Arc<String> { __nm_konst(14166531893775699861u64, "k_strata_kernel_json_types_UiAction_c921e25c_k58db4e25", k_strata_kernel_json_types_UiAction_c921e25c_k58db4e25__nm_init) }

fn k_strata_kernel_json_types_UiAction_c921e25c_k736ffe46__nm_init() -> Arc<String> {
return Arc::new(String::from("on_error"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_k736ffe46() -> Arc<String> { __nm_konst(16743133148701834304u64, "k_strata_kernel_json_types_UiAction_c921e25c_k736ffe46", k_strata_kernel_json_types_UiAction_c921e25c_k736ffe46__nm_init) }

fn k_strata_kernel_json_types_UiAction_c921e25c_kc751725b__nm_init() -> Arc<String> {
return Arc::new(String::from("confirm"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_kc751725b() -> Arc<String> { __nm_konst(10464736057423761803u64, "k_strata_kernel_json_types_UiAction_c921e25c_kc751725b", k_strata_kernel_json_types_UiAction_c921e25c_kc751725b__nm_init) }

fn k_strata_kernel_json_types_UiAction_c921e25c_kca61c903__nm_init() -> Arc<String> {
return Arc::new(String::from("arguments"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_kca61c903() -> Arc<String> { __nm_konst(14138148344321835557u64, "k_strata_kernel_json_types_UiAction_c921e25c_kca61c903", k_strata_kernel_json_types_UiAction_c921e25c_kca61c903__nm_init) }

fn k_strata_kernel_json_types_UiAction_c921e25c_kceeec073__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_kceeec073() -> Arc<String> { __nm_konst(8744263086144803442u64, "k_strata_kernel_json_types_UiAction_c921e25c_kceeec073", k_strata_kernel_json_types_UiAction_c921e25c_kceeec073__nm_init) }

fn k_strata_kernel_json_types_UiAction_c921e25c_ke0776a8a__nm_init() -> Arc<String> {
return Arc::new(String::from("row"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_ke0776a8a() -> Arc<String> { __nm_konst(6321465917398594682u64, "k_strata_kernel_json_types_UiAction_c921e25c_ke0776a8a", k_strata_kernel_json_types_UiAction_c921e25c_ke0776a8a__nm_init) }

pub fn k_strata_kernel_json_types_UiAuth_d0fd9064(mut a0: Tstrata_types_UiAuth) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiAuth::C0 => {
r_0 = k_strata_kernel_json_types_UiAuth_d0fd9064_kd6df26c2();
}
__nm_Tstrata_types_UiAuth::C1 => {
r_0 = k_strata_kernel_json_types_UiAuth_d0fd9064_k1f7d9711();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_UiAuth_d0fd9064_k1f7d9711__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("session")))) };
}

pub fn k_strata_kernel_json_types_UiAuth_d0fd9064_k1f7d9711() -> Tstrata_types_Json { __nm_konst(13523193669577965953u64, "k_strata_kernel_json_types_UiAuth_d0fd9064_k1f7d9711", k_strata_kernel_json_types_UiAuth_d0fd9064_k1f7d9711__nm_init) }

fn k_strata_kernel_json_types_UiAuth_d0fd9064_kd6df26c2__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("anyone")))) };
}

pub fn k_strata_kernel_json_types_UiAuth_d0fd9064_kd6df26c2() -> Tstrata_types_Json { __nm_konst(17755933785169271766u64, "k_strata_kernel_json_types_UiAuth_d0fd9064_kd6df26c2", k_strata_kernel_json_types_UiAuth_d0fd9064_kd6df26c2__nm_init) }

pub fn k_strata_kernel_json_types_UiControl_f0589c92(mut a0: Tstrata_types_UiControl) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiControl::C0 => {
r_0 = k_strata_kernel_json_types_UiControl_f0589c92_k419f4fd4();
}
__nm_Tstrata_types_UiControl::C1 => {
r_0 = k_strata_kernel_json_types_UiControl_f0589c92_k6c93a46c();
}
__nm_Tstrata_types_UiControl::C2 => {
r_0 = k_strata_kernel_json_types_UiControl_f0589c92_k25127f0b();
}
__nm_Tstrata_types_UiControl::C3 => {
r_0 = k_strata_kernel_json_types_UiControl_f0589c92_k8167af36();
}
__nm_Tstrata_types_UiControl::C4 => {
r_0 = k_strata_kernel_json_types_UiControl_f0589c92_kad465e8d();
}
__nm_Tstrata_types_UiControl::C5 => {
r_0 = k_strata_kernel_json_types_UiControl_f0589c92_k9177bf13();
}
__nm_Tstrata_types_UiControl::C6 => {
r_0 = k_strata_kernel_json_types_UiControl_f0589c92_k31de7829();
}
__nm_Tstrata_types_UiControl::C7 => {
r_0 = k_strata_kernel_json_types_UiControl_f0589c92_kbea10268();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_UiControl_f0589c92_k25127f0b__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("password")))) };
}

pub fn k_strata_kernel_json_types_UiControl_f0589c92_k25127f0b() -> Tstrata_types_Json { __nm_konst(13425481912841757125u64, "k_strata_kernel_json_types_UiControl_f0589c92_k25127f0b", k_strata_kernel_json_types_UiControl_f0589c92_k25127f0b__nm_init) }

fn k_strata_kernel_json_types_UiControl_f0589c92_k31de7829__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("date")))) };
}

pub fn k_strata_kernel_json_types_UiControl_f0589c92_k31de7829() -> Tstrata_types_Json { __nm_konst(13173956855348565916u64, "k_strata_kernel_json_types_UiControl_f0589c92_k31de7829", k_strata_kernel_json_types_UiControl_f0589c92_k31de7829__nm_init) }

fn k_strata_kernel_json_types_UiControl_f0589c92_k419f4fd4__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("text")))) };
}

pub fn k_strata_kernel_json_types_UiControl_f0589c92_k419f4fd4() -> Tstrata_types_Json { __nm_konst(7879066846948521590u64, "k_strata_kernel_json_types_UiControl_f0589c92_k419f4fd4", k_strata_kernel_json_types_UiControl_f0589c92_k419f4fd4__nm_init) }

fn k_strata_kernel_json_types_UiControl_f0589c92_k6c93a46c__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("textarea")))) };
}

pub fn k_strata_kernel_json_types_UiControl_f0589c92_k6c93a46c() -> Tstrata_types_Json { __nm_konst(3714479677073054495u64, "k_strata_kernel_json_types_UiControl_f0589c92_k6c93a46c", k_strata_kernel_json_types_UiControl_f0589c92_k6c93a46c__nm_init) }

fn k_strata_kernel_json_types_UiControl_f0589c92_k8167af36__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("checkbox")))) };
}

pub fn k_strata_kernel_json_types_UiControl_f0589c92_k8167af36() -> Tstrata_types_Json { __nm_konst(3489253148454261488u64, "k_strata_kernel_json_types_UiControl_f0589c92_k8167af36", k_strata_kernel_json_types_UiControl_f0589c92_k8167af36__nm_init) }

fn k_strata_kernel_json_types_UiControl_f0589c92_k9177bf13__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("radio")))) };
}

pub fn k_strata_kernel_json_types_UiControl_f0589c92_k9177bf13() -> Tstrata_types_Json { __nm_konst(2126548010374621644u64, "k_strata_kernel_json_types_UiControl_f0589c92_k9177bf13", k_strata_kernel_json_types_UiControl_f0589c92_k9177bf13__nm_init) }

fn k_strata_kernel_json_types_UiControl_f0589c92_kad465e8d__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("select")))) };
}

pub fn k_strata_kernel_json_types_UiControl_f0589c92_kad465e8d() -> Tstrata_types_Json { __nm_konst(8085002740726590181u64, "k_strata_kernel_json_types_UiControl_f0589c92_kad465e8d", k_strata_kernel_json_types_UiControl_f0589c92_kad465e8d__nm_init) }

fn k_strata_kernel_json_types_UiControl_f0589c92_kbea10268__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("number")))) };
}

pub fn k_strata_kernel_json_types_UiControl_f0589c92_kbea10268() -> Tstrata_types_Json { __nm_konst(9293230421737995810u64, "k_strata_kernel_json_types_UiControl_f0589c92_kbea10268", k_strata_kernel_json_types_UiControl_f0589c92_kbea10268__nm_init) }

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd(mut a0: Tstrata_types_UiDisplayType) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiDisplayType::C0 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6ed90de9();
}
__nm_Tstrata_types_UiDisplayType::C1 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc1de29bb();
}
__nm_Tstrata_types_UiDisplayType::C2 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k37c595b1();
}
__nm_Tstrata_types_UiDisplayType::C3 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k90b9c49a();
}
__nm_Tstrata_types_UiDisplayType::C4 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke382b0b6();
}
__nm_Tstrata_types_UiDisplayType::C5 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kd75036f0();
}
__nm_Tstrata_types_UiDisplayType::C6 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k27ffbda6();
}
__nm_Tstrata_types_UiDisplayType::C7 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k4a5cf5f2();
}
__nm_Tstrata_types_UiDisplayType::C8 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9d02c3d4();
}
__nm_Tstrata_types_UiDisplayType::C9 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kcfa002db();
}
__nm_Tstrata_types_UiDisplayType::C10 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kbadc0bfd();
}
__nm_Tstrata_types_UiDisplayType::C11 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9c55d90d();
}
__nm_Tstrata_types_UiDisplayType::C12 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6530faf0();
}
__nm_Tstrata_types_UiDisplayType::C13 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kdfb3a674();
}
__nm_Tstrata_types_UiDisplayType::C14 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc01e35a8();
}
__nm_Tstrata_types_UiDisplayType::C15 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6b55708b();
}
__nm_Tstrata_types_UiDisplayType::C16 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ka896f413();
}
__nm_Tstrata_types_UiDisplayType::C17 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc6d4961d();
}
__nm_Tstrata_types_UiDisplayType::C18 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k623653c1();
}
__nm_Tstrata_types_UiDisplayType::C19 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke0f7d55d();
}
__nm_Tstrata_types_UiDisplayType::C20 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kfa0fe16f();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k27ffbda6__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("number")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k27ffbda6() -> Tstrata_types_Json { __nm_konst(6937499431913429099u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k27ffbda6", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k27ffbda6__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k37c595b1__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("datetime")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k37c595b1() -> Tstrata_types_Json { __nm_konst(13400261156396190725u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k37c595b1", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k37c595b1__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k4a5cf5f2__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("money")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k4a5cf5f2() -> Tstrata_types_Json { __nm_konst(7898061756607866527u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k4a5cf5f2", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k4a5cf5f2__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k623653c1__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("url")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k623653c1() -> Tstrata_types_Json { __nm_konst(17594752699891760631u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k623653c1", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k623653c1__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6530faf0__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("person")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6530faf0() -> Tstrata_types_Json { __nm_konst(12837850020714033325u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6530faf0", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6530faf0__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6b55708b__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("tags")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6b55708b() -> Tstrata_types_Json { __nm_konst(8453784466587406465u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6b55708b", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6b55708b__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6ed90de9__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("text")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6ed90de9() -> Tstrata_types_Json { __nm_konst(14012251907566757664u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6ed90de9", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6ed90de9__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k90b9c49a__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("date")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k90b9c49a() -> Tstrata_types_Json { __nm_konst(8675174036168171449u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k90b9c49a", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k90b9c49a__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9c55d90d__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("choice")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9c55d90d() -> Tstrata_types_Json { __nm_konst(2504672834815580066u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9c55d90d", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9c55d90d__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9d02c3d4__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("percent")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9d02c3d4() -> Tstrata_types_Json { __nm_konst(3652853187073073294u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9d02c3d4", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9d02c3d4__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ka896f413__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("language")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ka896f413() -> Tstrata_types_Json { __nm_konst(9426661619770529292u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ka896f413", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ka896f413__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kbadc0bfd__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("status")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kbadc0bfd() -> Tstrata_types_Json { __nm_konst(2776802508868569705u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kbadc0bfd", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kbadc0bfd__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc01e35a8__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("references")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc01e35a8() -> Tstrata_types_Json { __nm_konst(18375208605935858950u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc01e35a8", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc01e35a8__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc1de29bb__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("rich-text")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc1de29bb() -> Tstrata_types_Json { __nm_konst(14996635940947715774u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc1de29bb", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc1de29bb__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc6d4961d__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("media")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc6d4961d() -> Tstrata_types_Json { __nm_konst(233661636483841896u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc6d4961d", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc6d4961d__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kcfa002db__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("boolean")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kcfa002db() -> Tstrata_types_Json { __nm_konst(5167264029223504858u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kcfa002db", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kcfa002db__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kd75036f0__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("count")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kd75036f0() -> Tstrata_types_Json { __nm_konst(12022960058504798140u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kd75036f0", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kd75036f0__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kdfb3a674__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("reference")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kdfb3a674() -> Tstrata_types_Json { __nm_konst(16430862269671362263u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kdfb3a674", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kdfb3a674__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke0f7d55d__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("email")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke0f7d55d() -> Tstrata_types_Json { __nm_konst(109883795622469928u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke0f7d55d", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke0f7d55d__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke382b0b6__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("duration")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke382b0b6() -> Tstrata_types_Json { __nm_konst(9941332121278144423u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke382b0b6", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke382b0b6__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kfa0fe16f__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("code")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kfa0fe16f() -> Tstrata_types_Json { __nm_konst(6143081776084525267u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kfa0fe16f", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kfa0fe16f__nm_init) }

pub fn k_strata_kernel_json_types_UiErrorDisplay_97699ecb(mut a0: Tstrata_types_UiErrorDisplay) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiErrorDisplay::C0 => {
r_0 = k_strata_kernel_json_types_UiErrorDisplay_97699ecb_kdc381e58();
}
__nm_Tstrata_types_UiErrorDisplay::C1 => {
r_0 = k_strata_kernel_json_types_UiErrorDisplay_97699ecb_k1c1ef653();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_UiErrorDisplay_97699ecb_k1c1ef653__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("toast")))) };
}

pub fn k_strata_kernel_json_types_UiErrorDisplay_97699ecb_k1c1ef653() -> Tstrata_types_Json { __nm_konst(6917140633225435116u64, "k_strata_kernel_json_types_UiErrorDisplay_97699ecb_k1c1ef653", k_strata_kernel_json_types_UiErrorDisplay_97699ecb_k1c1ef653__nm_init) }

fn k_strata_kernel_json_types_UiErrorDisplay_97699ecb_kdc381e58__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("inline")))) };
}

pub fn k_strata_kernel_json_types_UiErrorDisplay_97699ecb_kdc381e58() -> Tstrata_types_Json { __nm_konst(8090753508854651806u64, "k_strata_kernel_json_types_UiErrorDisplay_97699ecb_kdc381e58", k_strata_kernel_json_types_UiErrorDisplay_97699ecb_kdc381e58__nm_init) }

pub fn k_strata_kernel_json_types_UiErrorField_e24e87bc(mut a0: Tstrata_types_UiErrorField) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiErrorField::C0 => {
r_0 = k_strata_kernel_json_types_UiErrorField_e24e87bc_k32a73686();
}
__nm_Tstrata_types_UiErrorField::C1 => {
r_0 = k_strata_kernel_json_types_UiErrorField_e24e87bc_kbe521b37();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_UiErrorField_e24e87bc_k32a73686__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("name")))) };
}

pub fn k_strata_kernel_json_types_UiErrorField_e24e87bc_k32a73686() -> Tstrata_types_Json { __nm_konst(975736496280644848u64, "k_strata_kernel_json_types_UiErrorField_e24e87bc_k32a73686", k_strata_kernel_json_types_UiErrorField_e24e87bc_k32a73686__nm_init) }

fn k_strata_kernel_json_types_UiErrorField_e24e87bc_kbe521b37__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("prefix")))) };
}

pub fn k_strata_kernel_json_types_UiErrorField_e24e87bc_kbe521b37() -> Tstrata_types_Json { __nm_konst(6388049151134934098u64, "k_strata_kernel_json_types_UiErrorField_e24e87bc_kbe521b37", k_strata_kernel_json_types_UiErrorField_e24e87bc_kbe521b37__nm_init) }

pub fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1(mut a0: Tstrata_types_UiErrorMessage) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_20: Tstrata_types_UiErrorField = Tstrata_types_UiErrorField::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k3a723946();
t_3 = k_strata_kernel_json_types_UiErrorOn_42412ff3(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kf5e308dd();
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_8 = k_strata_kernel_json_array_fdd6fec1_u(t_7, a0.f_1);
x_9 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_8);
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_ke632d4fa();
t_12 = k_strata_kernel_json_str_a5e0b490(a0.f_2);
x_13 = k_std_map_insert_a965dc39_u(t_10, x_9, t_11, t_12);
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_18 = x_13;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_14 = __f0;
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k1e847141();
t_17 = k_strata_kernel_json_str_a5e0b490(v_14);
r_18 = k_std_map_insert_a965dc39_u(t_15, x_13, t_16, t_17);
}
_ => {
__nm_trap();
}
}
}
x_19 = r_18;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d20b2e08::C0 => {
r_24 = x_19;
}
__nm_Tstd_Option_d20b2e08::C1(__f0) => {
v_20 = __f0;
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_22 = k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k99a479a9();
t_23 = k_strata_kernel_json_types_UiErrorField_e24e87bc(v_20);
r_24 = k_std_map_insert_a965dc39_u(t_21, x_19, t_22, t_23);
}
_ => {
__nm_trap();
}
}
}
x_25 = r_24;
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_27 = k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kd65d16ef();
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_29 = k_strata_kernel_json_array_fdd6fec1_u(t_28, a0.f_5);
x_30 = k_std_map_insert_a965dc39_u(t_26, x_25, t_27, t_29);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_30)) };
}

fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k1e847141__nm_init() -> Arc<String> {
return Arc::new(String::from("fallback"));
}

pub fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k1e847141() -> Arc<String> { __nm_konst(5215113974505904369u64, "k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k1e847141", k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k1e847141__nm_init) }

fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k3a723946__nm_init() -> Arc<String> {
return Arc::new(String::from("on"));
}

pub fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k3a723946() -> Arc<String> { __nm_konst(8522299102104942712u64, "k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k3a723946", k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k3a723946__nm_init) }

fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k99a479a9__nm_init() -> Arc<String> {
return Arc::new(String::from("field"));
}

pub fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k99a479a9() -> Arc<String> { __nm_konst(15693774894540583253u64, "k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k99a479a9", k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k99a479a9__nm_init) }

fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kd65d16ef__nm_init() -> Arc<String> {
return Arc::new(String::from("applies_to"));
}

pub fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kd65d16ef() -> Arc<String> { __nm_konst(6184394520655860710u64, "k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kd65d16ef", k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kd65d16ef__nm_init) }

fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_ke632d4fa__nm_init() -> Arc<String> {
return Arc::new(String::from("text"));
}

pub fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_ke632d4fa() -> Arc<String> { __nm_konst(4342806147362962045u64, "k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_ke632d4fa", k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_ke632d4fa__nm_init) }

fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kf5e308dd__nm_init() -> Arc<String> {
return Arc::new(String::from("kinds"));
}

pub fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kf5e308dd() -> Arc<String> { __nm_konst(12866426068735478344u64, "k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kf5e308dd", k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kf5e308dd__nm_init) }

pub fn k_strata_kernel_json_types_UiErrorOn_42412ff3(mut a0: Tstrata_types_UiErrorOn) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiErrorOn::C0 => {
r_0 = k_strata_kernel_json_types_UiErrorOn_42412ff3_k6f79cc33();
}
__nm_Tstrata_types_UiErrorOn::C1 => {
r_0 = k_strata_kernel_json_types_UiErrorOn_42412ff3_ka3cd4e0c();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_UiErrorOn_42412ff3_k6f79cc33__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("check")))) };
}

pub fn k_strata_kernel_json_types_UiErrorOn_42412ff3_k6f79cc33() -> Tstrata_types_Json { __nm_konst(10550384774208410190u64, "k_strata_kernel_json_types_UiErrorOn_42412ff3_k6f79cc33", k_strata_kernel_json_types_UiErrorOn_42412ff3_k6f79cc33__nm_init) }

fn k_strata_kernel_json_types_UiErrorOn_42412ff3_ka3cd4e0c__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("error")))) };
}

pub fn k_strata_kernel_json_types_UiErrorOn_42412ff3_ka3cd4e0c() -> Tstrata_types_Json { __nm_konst(17203441543448464245u64, "k_strata_kernel_json_types_UiErrorOn_42412ff3_ka3cd4e0c", k_strata_kernel_json_types_UiErrorOn_42412ff3_ka3cd4e0c__nm_init) }

pub fn k_strata_kernel_json_types_UiField_0eabdfca(mut a0: Tstrata_types_UiField) -> Tstrata_types_Json {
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
let mut v_17: Arc<Vec<Tstrata_types_UiOption>> = Arc::new(Vec::new());
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<dyn Fn(Tstrata_types_UiOption) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_UiOption| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiOption) -> Tstrata_types_Json>);
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_24: u8 = 0u8;
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_29: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_UiField_0eabdfca_k4b2e244e();
t_3 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_UiField_0eabdfca_k531432f7();
t_7 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_UiField_0eabdfca_k4812b52a();
t_11 = k_strata_kernel_json_str_a5e0b490(a0.f_2);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_11);
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_UiField_0eabdfca_kb24d6a03();
t_15 = k_strata_kernel_json_types_UiControl_f0589c92(a0.f_3);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, t_14, t_15);
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7b468963::C0 => {
r_22 = x_16;
}
__nm_Tstd_Option_7b468963::C1(__f0) => {
v_17 = __f0;
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_19 = k_strata_kernel_json_types_UiField_0eabdfca_k920319d3();
t_20 = { (Arc::new(move |_a0: Tstrata_types_UiOption| -> Tstrata_types_Json { k_strata_kernel_json_types_UiOption_bc1df152(_a0) }) as Arc<dyn Fn(Tstrata_types_UiOption) -> Tstrata_types_Json>) };
t_21 = k_strata_kernel_json_array_496eba6b_u(t_20, v_17);
r_22 = k_std_map_insert_a965dc39_u(t_18, x_16, t_19, t_21);
}
_ => {
__nm_trap();
}
}
}
x_23 = r_22;
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_28 = x_23;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_24 = __f0;
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_26 = k_strata_kernel_json_types_UiField_0eabdfca_k054e8814();
t_27 = k_strata_kernel_json_bool_34b91b0e(v_24);
r_28 = k_std_map_insert_a965dc39_u(t_25, x_23, t_26, t_27);
}
_ => {
__nm_trap();
}
}
}
x_29 = r_28;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_29)) };
}

fn k_strata_kernel_json_types_UiField_0eabdfca_k054e8814__nm_init() -> Arc<String> {
return Arc::new(String::from("trim"));
}

pub fn k_strata_kernel_json_types_UiField_0eabdfca_k054e8814() -> Arc<String> { __nm_konst(2884003182027024471u64, "k_strata_kernel_json_types_UiField_0eabdfca_k054e8814", k_strata_kernel_json_types_UiField_0eabdfca_k054e8814__nm_init) }

fn k_strata_kernel_json_types_UiField_0eabdfca_k4812b52a__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_types_UiField_0eabdfca_k4812b52a() -> Arc<String> { __nm_konst(7420595016445139932u64, "k_strata_kernel_json_types_UiField_0eabdfca_k4812b52a", k_strata_kernel_json_types_UiField_0eabdfca_k4812b52a__nm_init) }

fn k_strata_kernel_json_types_UiField_0eabdfca_k4b2e244e__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_kernel_json_types_UiField_0eabdfca_k4b2e244e() -> Arc<String> { __nm_konst(5205652382390860985u64, "k_strata_kernel_json_types_UiField_0eabdfca_k4b2e244e", k_strata_kernel_json_types_UiField_0eabdfca_k4b2e244e__nm_init) }

fn k_strata_kernel_json_types_UiField_0eabdfca_k531432f7__nm_init() -> Arc<String> {
return Arc::new(String::from("input"));
}

pub fn k_strata_kernel_json_types_UiField_0eabdfca_k531432f7() -> Arc<String> { __nm_konst(17810663149526034612u64, "k_strata_kernel_json_types_UiField_0eabdfca_k531432f7", k_strata_kernel_json_types_UiField_0eabdfca_k531432f7__nm_init) }

fn k_strata_kernel_json_types_UiField_0eabdfca_k920319d3__nm_init() -> Arc<String> {
return Arc::new(String::from("options"));
}

pub fn k_strata_kernel_json_types_UiField_0eabdfca_k920319d3() -> Arc<String> { __nm_konst(13801536151740392460u64, "k_strata_kernel_json_types_UiField_0eabdfca_k920319d3", k_strata_kernel_json_types_UiField_0eabdfca_k920319d3__nm_init) }

fn k_strata_kernel_json_types_UiField_0eabdfca_kb24d6a03__nm_init() -> Arc<String> {
return Arc::new(String::from("control"));
}

pub fn k_strata_kernel_json_types_UiField_0eabdfca_kb24d6a03() -> Arc<String> { __nm_konst(12932946539280918442u64, "k_strata_kernel_json_types_UiField_0eabdfca_kb24d6a03", k_strata_kernel_json_types_UiField_0eabdfca_kb24d6a03__nm_init) }

pub fn k_strata_kernel_json_types_UiForm_3b7013e9(mut a0: Tstrata_types_UiForm) -> Tstrata_types_Json {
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
let mut t_11: Arc<dyn Fn(Tstrata_types_UiField) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_UiField| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiField) -> Tstrata_types_Json>);
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_26: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_30: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_33: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_UiForm_3b7013e9_kb49516c5();
t_3 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_UiForm_3b7013e9_k4c440f7c();
t_7 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_UiForm_3b7013e9_k00cdbc38();
t_11 = { (Arc::new(move |_a0: Tstrata_types_UiField| -> Tstrata_types_Json { k_strata_kernel_json_types_UiField_0eabdfca(_a0) }) as Arc<dyn Fn(Tstrata_types_UiField) -> Tstrata_types_Json>) };
t_12 = k_strata_kernel_json_array_592effdc_u(t_11, a0.f_2);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_12);
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_types_UiForm_3b7013e9_k49b861a7();
t_16 = k_strata_kernel_json_str_a5e0b490(a0.f_3);
x_17 = k_std_map_insert_a965dc39_u(t_14, x_13, t_15, t_16);
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_19 = k_strata_kernel_json_types_UiForm_3b7013e9_k210b3823();
t_20 = k_strata_kernel_json_types_UiOutcome_c6855db9(a0.f_4);
x_21 = k_std_map_insert_a965dc39_u(t_18, x_17, t_19, t_20);
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = k_strata_kernel_json_types_UiForm_3b7013e9_k401b72ac();
t_24 = k_strata_kernel_json_types_UiErrorDisplay_97699ecb(a0.f_5);
x_25 = k_std_map_insert_a965dc39_u(t_22, x_21, t_23, t_24);
{ let __nm_s = a0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8bca4f8a::C0 => {
r_32 = x_25;
}
__nm_Tstd_Option_8bca4f8a::C1(__f0) => {
v_26 = __f0;
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_json_types_UiForm_3b7013e9_k389c2d3f();
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_30 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_31 = k_strata_kernel_json_map_d0e81648_u(t_29, t_30, v_26);
r_32 = k_std_map_insert_a965dc39_u(t_27, x_25, t_28, t_31);
}
_ => {
__nm_trap();
}
}
}
x_33 = r_32;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_33)) };
}

fn k_strata_kernel_json_types_UiForm_3b7013e9_k00cdbc38__nm_init() -> Arc<String> {
return Arc::new(String::from("fields"));
}

pub fn k_strata_kernel_json_types_UiForm_3b7013e9_k00cdbc38() -> Arc<String> { __nm_konst(1041765562631515999u64, "k_strata_kernel_json_types_UiForm_3b7013e9_k00cdbc38", k_strata_kernel_json_types_UiForm_3b7013e9_k00cdbc38__nm_init) }

fn k_strata_kernel_json_types_UiForm_3b7013e9_k210b3823__nm_init() -> Arc<String> {
return Arc::new(String::from("on_success"));
}

pub fn k_strata_kernel_json_types_UiForm_3b7013e9_k210b3823() -> Arc<String> { __nm_konst(7455605977552082061u64, "k_strata_kernel_json_types_UiForm_3b7013e9_k210b3823", k_strata_kernel_json_types_UiForm_3b7013e9_k210b3823__nm_init) }

fn k_strata_kernel_json_types_UiForm_3b7013e9_k389c2d3f__nm_init() -> Arc<String> {
return Arc::new(String::from("prefill"));
}

pub fn k_strata_kernel_json_types_UiForm_3b7013e9_k389c2d3f() -> Arc<String> { __nm_konst(3372852350290842877u64, "k_strata_kernel_json_types_UiForm_3b7013e9_k389c2d3f", k_strata_kernel_json_types_UiForm_3b7013e9_k389c2d3f__nm_init) }

fn k_strata_kernel_json_types_UiForm_3b7013e9_k401b72ac__nm_init() -> Arc<String> {
return Arc::new(String::from("on_error"));
}

pub fn k_strata_kernel_json_types_UiForm_3b7013e9_k401b72ac() -> Arc<String> { __nm_konst(9975504108479649359u64, "k_strata_kernel_json_types_UiForm_3b7013e9_k401b72ac", k_strata_kernel_json_types_UiForm_3b7013e9_k401b72ac__nm_init) }

fn k_strata_kernel_json_types_UiForm_3b7013e9_k49b861a7__nm_init() -> Arc<String> {
return Arc::new(String::from("submit_label"));
}

pub fn k_strata_kernel_json_types_UiForm_3b7013e9_k49b861a7() -> Arc<String> { __nm_konst(13876244019563114389u64, "k_strata_kernel_json_types_UiForm_3b7013e9_k49b861a7", k_strata_kernel_json_types_UiForm_3b7013e9_k49b861a7__nm_init) }

fn k_strata_kernel_json_types_UiForm_3b7013e9_k4c440f7c__nm_init() -> Arc<String> {
return Arc::new(String::from("operation"));
}

pub fn k_strata_kernel_json_types_UiForm_3b7013e9_k4c440f7c() -> Arc<String> { __nm_konst(9964872837891480863u64, "k_strata_kernel_json_types_UiForm_3b7013e9_k4c440f7c", k_strata_kernel_json_types_UiForm_3b7013e9_k4c440f7c__nm_init) }

fn k_strata_kernel_json_types_UiForm_3b7013e9_kb49516c5__nm_init() -> Arc<String> {
return Arc::new(String::from("screen"));
}

pub fn k_strata_kernel_json_types_UiForm_3b7013e9_kb49516c5() -> Arc<String> { __nm_konst(10354495005126111311u64, "k_strata_kernel_json_types_UiForm_3b7013e9_kb49516c5", k_strata_kernel_json_types_UiForm_3b7013e9_kb49516c5__nm_init) }

pub fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30(mut a0: Tstrata_types_UiLiveBinding) -> Tstrata_types_Json {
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
let mut t_11: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k37eaa205();
t_3 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k15cf074c();
t_7 = k_strata_kernel_json_types_UiLiveEvent_413e86fc(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k59c0e980();
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_12 = k_strata_kernel_json_array_fdd6fec1_u(t_11, a0.f_2);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_12);
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k9f58f064();
t_16 = k_strata_kernel_json_bool_34b91b0e(a0.f_3);
x_17 = k_std_map_insert_a965dc39_u(t_14, x_13, t_15, t_16);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_17)) };
}

fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k15cf074c__nm_init() -> Arc<String> {
return Arc::new(String::from("event"));
}

pub fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k15cf074c() -> Arc<String> { __nm_konst(7528865688255281220u64, "k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k15cf074c", k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k15cf074c__nm_init) }

fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k37eaa205__nm_init() -> Arc<String> {
return Arc::new(String::from("screen"));
}

pub fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k37eaa205() -> Arc<String> { __nm_konst(9187403962087384324u64, "k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k37eaa205", k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k37eaa205__nm_init) }

fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k59c0e980__nm_init() -> Arc<String> {
return Arc::new(String::from("kinds"));
}

pub fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k59c0e980() -> Arc<String> { __nm_konst(11984639820473386513u64, "k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k59c0e980", k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k59c0e980__nm_init) }

fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k9f58f064__nm_init() -> Arc<String> {
return Arc::new(String::from("objects"));
}

pub fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k9f58f064() -> Arc<String> { __nm_konst(15929132267259999873u64, "k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k9f58f064", k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k9f58f064__nm_init) }

pub fn k_strata_kernel_json_types_UiLiveEvent_413e86fc(mut a0: Tstrata_types_UiLiveEvent) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiLiveEvent::C0 => {
r_0 = k_strata_kernel_json_types_UiLiveEvent_413e86fc_keaf45e52();
}
__nm_Tstrata_types_UiLiveEvent::C1 => {
r_0 = k_strata_kernel_json_types_UiLiveEvent_413e86fc_k6d0ef821();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_UiLiveEvent_413e86fc_k6d0ef821__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("session-ended")))) };
}

pub fn k_strata_kernel_json_types_UiLiveEvent_413e86fc_k6d0ef821() -> Tstrata_types_Json { __nm_konst(12205679387294957099u64, "k_strata_kernel_json_types_UiLiveEvent_413e86fc_k6d0ef821", k_strata_kernel_json_types_UiLiveEvent_413e86fc_k6d0ef821__nm_init) }

fn k_strata_kernel_json_types_UiLiveEvent_413e86fc_keaf45e52__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("notice")))) };
}

pub fn k_strata_kernel_json_types_UiLiveEvent_413e86fc_keaf45e52() -> Tstrata_types_Json { __nm_konst(3115807566736285065u64, "k_strata_kernel_json_types_UiLiveEvent_413e86fc_keaf45e52", k_strata_kernel_json_types_UiLiveEvent_413e86fc_keaf45e52__nm_init) }

pub fn k_strata_kernel_json_types_UiOption_bc1df152(mut a0: Tstrata_types_UiOption) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_UiOption_bc1df152_k568e602c();
t_3 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_UiOption_bc1df152_ka5b9bdc4();
t_7 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
}

fn k_strata_kernel_json_types_UiOption_bc1df152_k568e602c__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_kernel_json_types_UiOption_bc1df152_k568e602c() -> Arc<String> { __nm_konst(1385819048866919416u64, "k_strata_kernel_json_types_UiOption_bc1df152_k568e602c", k_strata_kernel_json_types_UiOption_bc1df152_k568e602c__nm_init) }

fn k_strata_kernel_json_types_UiOption_bc1df152_ka5b9bdc4__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_types_UiOption_bc1df152_ka5b9bdc4() -> Arc<String> { __nm_konst(8710003412587912461u64, "k_strata_kernel_json_types_UiOption_bc1df152_ka5b9bdc4", k_strata_kernel_json_types_UiOption_bc1df152_ka5b9bdc4__nm_init) }

pub fn k_strata_kernel_json_types_UiOutcome_c6855db9(mut a0: Tstrata_types_UiOutcome) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_5 = x_0;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_3 = k_strata_kernel_json_types_UiOutcome_c6855db9_k66732d96();
t_4 = k_strata_kernel_json_str_a5e0b490(v_1);
r_5 = k_std_map_insert_a965dc39_u(t_2, x_0, t_3, t_4);
}
_ => {
__nm_trap();
}
}
}
x_6 = r_5;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_11 = x_6;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_7 = __f0;
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_strata_kernel_json_types_UiOutcome_c6855db9_k198890fc();
t_10 = k_strata_kernel_json_str_a5e0b490(v_7);
r_11 = k_std_map_insert_a965dc39_u(t_8, x_6, t_9, t_10);
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

fn k_strata_kernel_json_types_UiOutcome_c6855db9_k198890fc__nm_init() -> Arc<String> {
return Arc::new(String::from("navigate"));
}

pub fn k_strata_kernel_json_types_UiOutcome_c6855db9_k198890fc() -> Arc<String> { __nm_konst(2301821988349961145u64, "k_strata_kernel_json_types_UiOutcome_c6855db9_k198890fc", k_strata_kernel_json_types_UiOutcome_c6855db9_k198890fc__nm_init) }

fn k_strata_kernel_json_types_UiOutcome_c6855db9_k66732d96__nm_init() -> Arc<String> {
return Arc::new(String::from("toast"));
}

pub fn k_strata_kernel_json_types_UiOutcome_c6855db9_k66732d96() -> Arc<String> { __nm_konst(17421437228171822325u64, "k_strata_kernel_json_types_UiOutcome_c6855db9_k66732d96", k_strata_kernel_json_types_UiOutcome_c6855db9_k66732d96__nm_init) }

pub fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9(mut a0: Tstrata_types_UiScreenKind) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiScreenKind::C0 => {
r_0 = k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k78c1012a();
}
__nm_Tstrata_types_UiScreenKind::C1 => {
r_0 = k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k5af4270e();
}
__nm_Tstrata_types_UiScreenKind::C2 => {
r_0 = k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k72af2e85();
}
__nm_Tstrata_types_UiScreenKind::C3 => {
r_0 = k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k6f9fa88b();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k5af4270e__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("detail")))) };
}

pub fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k5af4270e() -> Tstrata_types_Json { __nm_konst(14160699077813948003u64, "k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k5af4270e", k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k5af4270e__nm_init) }

fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k6f9fa88b__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("settings")))) };
}

pub fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k6f9fa88b() -> Tstrata_types_Json { __nm_konst(2380224521923082611u64, "k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k6f9fa88b", k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k6f9fa88b__nm_init) }

fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k72af2e85__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("editor")))) };
}

pub fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k72af2e85() -> Tstrata_types_Json { __nm_konst(6855217653859005453u64, "k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k72af2e85", k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k72af2e85__nm_init) }

fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k78c1012a__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("list")))) };
}

pub fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k78c1012a() -> Tstrata_types_Json { __nm_konst(3307236931825009460u64, "k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k78c1012a", k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k78c1012a__nm_init) }

pub fn k_strata_kernel_json_types_UiScreen_94ceb609(mut a0: Tstrata_types_UiScreen) -> Tstrata_types_Json {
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
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_UiScreen_94ceb609_kf272e691();
t_3 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_UiScreen_94ceb609_k18101dc0();
t_7 = k_strata_kernel_json_types_ViewId_5a4298e2(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_UiScreen_94ceb609_k91a546c3();
t_11 = k_strata_kernel_json_str_a5e0b490(a0.f_2);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_11);
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_UiScreen_94ceb609_k32f3e8c4();
t_15 = k_strata_kernel_json_types_UiScreenKind_3d2e1db9(a0.f_3);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, t_14, t_15);
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_18 = k_strata_kernel_json_types_UiScreen_94ceb609_kf06f5133();
t_19 = k_strata_kernel_json_types_UiAuth_d0fd9064(a0.f_4);
x_20 = k_std_map_insert_a965dc39_u(t_17, x_16, t_18, t_19);
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_22 = k_strata_kernel_json_types_UiScreen_94ceb609_ke2045ca4();
t_23 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_24 = k_strata_kernel_json_array_fdd6fec1_u(t_23, a0.f_5);
x_25 = k_std_map_insert_a965dc39_u(t_21, x_20, t_22, t_24);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_25)) };
}

fn k_strata_kernel_json_types_UiScreen_94ceb609_k18101dc0__nm_init() -> Arc<String> {
return Arc::new(String::from("view"));
}

pub fn k_strata_kernel_json_types_UiScreen_94ceb609_k18101dc0() -> Arc<String> { __nm_konst(3541552290089442957u64, "k_strata_kernel_json_types_UiScreen_94ceb609_k18101dc0", k_strata_kernel_json_types_UiScreen_94ceb609_k18101dc0__nm_init) }

fn k_strata_kernel_json_types_UiScreen_94ceb609_k32f3e8c4__nm_init() -> Arc<String> {
return Arc::new(String::from("kind"));
}

pub fn k_strata_kernel_json_types_UiScreen_94ceb609_k32f3e8c4() -> Arc<String> { __nm_konst(920963804466523883u64, "k_strata_kernel_json_types_UiScreen_94ceb609_k32f3e8c4", k_strata_kernel_json_types_UiScreen_94ceb609_k32f3e8c4__nm_init) }

fn k_strata_kernel_json_types_UiScreen_94ceb609_k91a546c3__nm_init() -> Arc<String> {
return Arc::new(String::from("title"));
}

pub fn k_strata_kernel_json_types_UiScreen_94ceb609_k91a546c3() -> Arc<String> { __nm_konst(4704666183538006809u64, "k_strata_kernel_json_types_UiScreen_94ceb609_k91a546c3", k_strata_kernel_json_types_UiScreen_94ceb609_k91a546c3__nm_init) }

fn k_strata_kernel_json_types_UiScreen_94ceb609_ke2045ca4__nm_init() -> Arc<String> {
return Arc::new(String::from("query"));
}

pub fn k_strata_kernel_json_types_UiScreen_94ceb609_ke2045ca4() -> Arc<String> { __nm_konst(8957168491400344165u64, "k_strata_kernel_json_types_UiScreen_94ceb609_ke2045ca4", k_strata_kernel_json_types_UiScreen_94ceb609_ke2045ca4__nm_init) }

fn k_strata_kernel_json_types_UiScreen_94ceb609_kf06f5133__nm_init() -> Arc<String> {
return Arc::new(String::from("auth"));
}

pub fn k_strata_kernel_json_types_UiScreen_94ceb609_kf06f5133() -> Arc<String> { __nm_konst(14262254762784570286u64, "k_strata_kernel_json_types_UiScreen_94ceb609_kf06f5133", k_strata_kernel_json_types_UiScreen_94ceb609_kf06f5133__nm_init) }

fn k_strata_kernel_json_types_UiScreen_94ceb609_kf272e691__nm_init() -> Arc<String> {
return Arc::new(String::from("route"));
}

pub fn k_strata_kernel_json_types_UiScreen_94ceb609_kf272e691() -> Arc<String> { __nm_konst(4649934192698201740u64, "k_strata_kernel_json_types_UiScreen_94ceb609_kf272e691", k_strata_kernel_json_types_UiScreen_94ceb609_kf272e691__nm_init) }

pub fn k_strata_kernel_json_types_UiWhenRefused_851389c3(mut a0: Tstrata_types_UiWhenRefused) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiWhenRefused::C0 => {
r_0 = k_strata_kernel_json_types_UiWhenRefused_851389c3_k214a7cec();
}
__nm_Tstrata_types_UiWhenRefused::C1 => {
r_0 = k_strata_kernel_json_types_UiWhenRefused_851389c3_kcd955aea();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_UiWhenRefused_851389c3_k214a7cec__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("hide")))) };
}

pub fn k_strata_kernel_json_types_UiWhenRefused_851389c3_k214a7cec() -> Tstrata_types_Json { __nm_konst(10440098621668355414u64, "k_strata_kernel_json_types_UiWhenRefused_851389c3_k214a7cec", k_strata_kernel_json_types_UiWhenRefused_851389c3_k214a7cec__nm_init) }

fn k_strata_kernel_json_types_UiWhenRefused_851389c3_kcd955aea__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("disable")))) };
}

pub fn k_strata_kernel_json_types_UiWhenRefused_851389c3_kcd955aea() -> Tstrata_types_Json { __nm_konst(15061336604163488110u64, "k_strata_kernel_json_types_UiWhenRefused_851389c3_kcd955aea", k_strata_kernel_json_types_UiWhenRefused_851389c3_kcd955aea__nm_init) }

pub fn k_strata_kernel_json_types_ViewId_5a4298e2(mut a0: Tstrata_types_ViewId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_u64_08c95e84(mut a0: u64) -> Tstrata_types_Json {
let mut t_0: Big = Big::default();
let mut t_1: Arc<String> = Arc::new(String::new());
t_0 = __nm_bofu(((a0) as u128));
t_1 = __nm_bdec(t_0);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_1)) };
}

