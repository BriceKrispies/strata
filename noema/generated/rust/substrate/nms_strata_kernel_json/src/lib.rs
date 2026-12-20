#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_array::*;
use nms_std_char_cyc_1::*;
use nms_std_char_cyc_2::*;
use nms_std_char_cyc_3::*;
use nms_std_char_cyc_4::*;
use nms_std_char_cyc_5::*;
use nms_std_cmp::*;
use nms_std_eq::*;
use nms_std_f64::*;
use nms_std_int::*;
use nms_std_json::*;
use nms_std_set::*;
use nms_std_utf8::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_model::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

pub fn k_strata_kernel_json_bool_34b91b0e(mut a0: u8) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(a0)) };
}

pub fn k_strata_kernel_json_de_array_41429bb6_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fb6d630f>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_0b843d97 {
let mut v_0: u8 = 0u8;
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_Result_0b843d97 = Tstrata_types_Result_0b843d97::__nm_zero();
let mut t_6: Tstrata_types_Result_0b843d97 = Tstrata_types_Result_0b843d97::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut v_11: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Tstrata_types_Result_0b843d97 = Tstrata_types_Result_0b843d97::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Tstrata_types_Result_0b843d97 = Tstrata_types_Result_0b843d97::__nm_zero();
let mut v_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_20: Tstrata_types_Result_0b843d97 = Tstrata_types_Result_0b843d97::__nm_zero();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_20 = k_strata_kernel_json_de_invalid_49af1a4e_u(a1, Arc::<str>::from("a sequence"));
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_0 = __f0.clone();
r_20 = k_strata_kernel_json_de_invalid_49af1a4e_u(a1, Arc::<str>::from("a sequence"));
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_1 = __f0.clone();
r_20 = k_strata_kernel_json_de_invalid_49af1a4e_u(a1, Arc::<str>::from("a sequence"));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_2 = __f0.clone();
r_20 = k_strata_kernel_json_de_invalid_49af1a4e_u(a1, Arc::<str>::from("a sequence"));
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_3 = __f0.clone();
t_4 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_5 = Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C0(t_4)) };
t_6 = t_5;
t_8 = 0u64;
t_9 = (v_3.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.json.de.array");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = v_3[__nm_ix(t_8)].clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0b843d97::C0(__f0) => {
v_11 = __f0.clone();
t_12 = (&*(a0.clone()))(t_7);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_13 = __f0.clone();
t_14 = { let mut __t = v_11; let __v = v_13; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_16 = Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C0(t_14)) };
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_15 = __f0.clone();
r_16 = Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C1(v_15)) };
}
_ => {
__nm_trap();
}
}
}
r_18 = r_16;
}
__nm_Tstrata_types_Result_0b843d97::C1(__f0) => {
v_17 = __f0.clone();
r_18 = Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C1(v_17)) };
}
_ => {
__nm_trap();
}
}
}
t_6 = r_18;
t_8 = (t_8).wrapping_add(1u64);
}
r_20 = t_6;
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_19 = __f0.clone();
r_20 = k_strata_kernel_json_de_invalid_49af1a4e_u(a1, Arc::<str>::from("a sequence"));
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

pub fn k_strata_kernel_json_de_bool_96e37f39(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_f41683d1 {
let mut v_0: u8 = 0u8;
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_5: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_5 = k_strata_kernel_json_de_invalid_84724ead_u(a0, Arc::<str>::from("a boolean"));
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_0 = __f0.clone();
r_5 = Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C0(v_0)) };
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_1 = __f0.clone();
r_5 = k_strata_kernel_json_de_invalid_84724ead_u(a0, Arc::<str>::from("a boolean"));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_2 = __f0.clone();
r_5 = k_strata_kernel_json_de_invalid_84724ead_u(a0, Arc::<str>::from("a boolean"));
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_3 = __f0.clone();
r_5 = k_strata_kernel_json_de_invalid_84724ead_u(a0, Arc::<str>::from("a boolean"));
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_4 = __f0.clone();
r_5 = k_strata_kernel_json_de_invalid_84724ead_u(a0, Arc::<str>::from("a boolean"));
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_json_de_digits_f95934e7(mut a0: Arc<str>) -> Tstd_Option_fe180200 {
let mut x_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut r_7: Arc<str> = Arc::<str>::from("");
let mut x_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_10: Big = Big::default();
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
x_0 = k_std_str_starts_with_27c40306_u(a0.clone(), Arc::<str>::from("-"));
if (x_0) != 0 {
t_1 = Big::S(1i64);
t_2 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_3 = Big::S(1i64);
t_4 = __nm_bsub(t_2, t_3);
t_5 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_1.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), t_1.clone())) | (__nm_blt(__nm_bsub(t_5.clone(), t_1.clone()), t_4.clone())))))))) != 0 {
__nm_fail("strata.kernel.json.de.digits", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_6 = (((__nm_btos(t_1.clone())) as u64)).wrapping_add(((__nm_btos(t_4.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_6)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.digits", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
r_7 = __nm_sslice(&*(a0), ((__nm_btos(t_1)) as u64), ((__nm_btos(t_4)) as u64));
} else {
r_7 = a0;
}
x_8 = r_7;
t_9 = k_std_str_chars_34ebed42(x_8.clone());
t_10 = Big::S(0i64);
t_11 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_10)) };
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_9.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.digits");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_9[__nm_ix(t_14)].clone();
x_17 = k_std_char_code_b1b749bb(t_13);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_fe180200::C0 => {
r_30 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
v_18 = __f0.clone();
t_19 = Big::S(48i64);
t_20 = __nm_blt(x_17.clone(), t_19);
if (t_20) != 0 {
r_29 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
} else {
t_21 = Big::S(57i64);
t_22 = __nm_blt(t_21, x_17.clone());
if (t_22) != 0 {
r_28 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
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
t_32 = __nm_bofu(((__nm_sblen(&*(x_8))) as u128));
t_33 = Big::S(0i64);
t_34 = __nm_beq(t_32, t_33);
if (t_34) != 0 {
r_38 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
} else {
{ let __nm_s = x_31;
match &*__nm_s.v {
__nm_Tstd_Option_fe180200::C0 => {
r_37 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
v_35 = __f0.clone();
if (x_0) != 0 {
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

pub fn k_strata_kernel_json_de_i64_43d11b9f(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_4dad7280 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Tstrata_types_Result_c9d0406d = Tstrata_types_Result_c9d0406d::__nm_zero();
let mut v_3: Big = Big::default();
let mut t_4: i64 = 0i64;
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut r_6: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
t_0 = Big::S(-9223372036854775808i64);
t_1 = Big::S(9223372036854775807i64);
t_2 = k_strata_kernel_json_de_int_in_510dcb2c_u(a0, Arc::<str>::from("i64"), t_0, t_1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c9d0406d::C0(__f0) => {
v_3 = __f0.clone();
if (((__nm_blt(v_3.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), v_3.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.i64", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_4 = ((__nm_btos(v_3)) as i64);
r_6 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C0(t_4)) };
}
__nm_Tstrata_types_Result_c9d0406d::C1(__f0) => {
v_5 = __f0.clone();
r_6 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(v_5)) };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_json_de_int_in_510dcb2c_u(mut a0: Tstrata_types_Json, mut a1: Arc<str>, mut a2: Big, mut a3: Big) -> Tstrata_types_Result_c9d0406d {
let mut v_0: u8 = 0u8;
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: u8 = 0u8;
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut r_15: Tstrata_types_Result_c9d0406d = Tstrata_types_Result_c9d0406d::__nm_zero();
let mut r_16: Tstrata_types_Result_c9d0406d = Tstrata_types_Result_c9d0406d::__nm_zero();
let mut r_17: Tstrata_types_Result_c9d0406d = Tstrata_types_Result_c9d0406d::__nm_zero();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_21: Tstrata_types_Result_c9d0406d = Tstrata_types_Result_c9d0406d::__nm_zero();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_21 = k_strata_kernel_json_de_invalid_02255516_u(a0, a1);
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_0 = __f0.clone();
r_21 = k_strata_kernel_json_de_invalid_02255516_u(a0, a1);
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_json_de_digits_f95934e7(v_1.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_fe180200::C0 => {
t_3 = __nm_cat(&*(Arc::<str>::from("invalid type: floating point `")), &*(v_1));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from("`, expected ")));
t_5 = __nm_cat(&*(t_4), &*(a1));
r_17 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_5)) };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
v_6 = __f0.clone();
t_7 = __nm_blt(v_6.clone(), a2);
if (t_7) != 0 {
t_8 = __nm_cat(&*(Arc::<str>::from("invalid value: integer `")), &*(v_1));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from("`, expected ")));
t_10 = __nm_cat(&*(t_9), &*(a1));
r_16 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_10)) };
} else {
t_11 = __nm_blt(a3, v_6.clone());
if (t_11) != 0 {
t_12 = __nm_cat(&*(Arc::<str>::from("invalid value: integer `")), &*(v_1));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from("`, expected ")));
t_14 = __nm_cat(&*(t_13), &*(a1));
r_15 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_14)) };
} else {
r_15 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C0(v_6)) };
}
r_16 = r_15;
}
r_17 = r_16;
}
_ => {
__nm_trap();
}
}
}
r_21 = r_17;
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_18 = __f0.clone();
r_21 = k_strata_kernel_json_de_invalid_02255516_u(a0, a1);
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_19 = __f0.clone();
r_21 = k_strata_kernel_json_de_invalid_02255516_u(a0, a1);
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_20 = __f0.clone();
r_21 = k_strata_kernel_json_de_invalid_02255516_u(a0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_21;
}

pub fn k_strata_kernel_json_de_invalid_019033de_u(mut a0: Tstrata_types_Json, mut a1: Arc<str>) -> Tstrata_types_Result_bf59562b {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(&*(Arc::<str>::from("invalid type: ")), &*(t_0));
t_2 = __nm_cat(&*(t_1), &*(Arc::<str>::from(", expected ")));
t_3 = __nm_cat(&*(t_2), &*(a1));
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_02255516_u(mut a0: Tstrata_types_Json, mut a1: Arc<str>) -> Tstrata_types_Result_c9d0406d {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(&*(Arc::<str>::from("invalid type: ")), &*(t_0));
t_2 = __nm_cat(&*(t_1), &*(Arc::<str>::from(", expected ")));
t_3 = __nm_cat(&*(t_2), &*(a1));
return Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_49af1a4e_u(mut a0: Tstrata_types_Json, mut a1: Arc<str>) -> Tstrata_types_Result_0b843d97 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(&*(Arc::<str>::from("invalid type: ")), &*(t_0));
t_2 = __nm_cat(&*(t_1), &*(Arc::<str>::from(", expected ")));
t_3 = __nm_cat(&*(t_2), &*(a1));
return Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_84724ead_u(mut a0: Tstrata_types_Json, mut a1: Arc<str>) -> Tstrata_types_Result_f41683d1 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(&*(Arc::<str>::from("invalid type: ")), &*(t_0));
t_2 = __nm_cat(&*(t_1), &*(Arc::<str>::from(", expected ")));
t_3 = __nm_cat(&*(t_2), &*(a1));
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_bdcbb93d_u(mut a0: Tstrata_types_Json, mut a1: Arc<str>) -> Tstrata_types_Result_d45d6f07 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(&*(Arc::<str>::from("invalid type: ")), &*(t_0));
t_2 = __nm_cat(&*(t_1), &*(Arc::<str>::from(", expected ")));
t_3 = __nm_cat(&*(t_2), &*(a1));
return Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_invalid_d25104b3_u(mut a0: Tstrata_types_Json, mut a1: Arc<str>) -> Tstrata_types_Result_fb6d630f {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(&*(Arc::<str>::from("invalid type: ")), &*(t_0));
t_2 = __nm_cat(&*(t_1), &*(Arc::<str>::from(", expected ")));
t_3 = __nm_cat(&*(t_2), &*(a1));
return Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_3)) };
}

pub fn k_strata_kernel_json_de_str_172dcb3a(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_bf59562b {
let mut v_0: u8 = 0u8;
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_5: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_5 = k_strata_kernel_json_de_invalid_019033de_u(a0, Arc::<str>::from("a string"));
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_0 = __f0.clone();
r_5 = k_strata_kernel_json_de_invalid_019033de_u(a0, Arc::<str>::from("a string"));
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_1 = __f0.clone();
r_5 = k_strata_kernel_json_de_invalid_019033de_u(a0, Arc::<str>::from("a string"));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_2 = __f0.clone();
r_5 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_2)) };
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_3 = __f0.clone();
r_5 = k_strata_kernel_json_de_invalid_019033de_u(a0, Arc::<str>::from("a string"));
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_4 = __f0.clone();
r_5 = k_strata_kernel_json_de_invalid_019033de_u(a0, Arc::<str>::from("a string"));
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_d45d6f07 {
let mut v_0: u8 = 0u8;
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut x_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_10: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut x_11: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_18: Tstrata_types_Result_79d3f3e4 = Tstrata_types_Result_79d3f3e4::__nm_zero();
let mut x_19: Tstrata_types_Result_79d3f3e4 = Tstrata_types_Result_79d3f3e4::__nm_zero();
let mut v_20: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut r_27: Tstrata_types_Result_d45d6f07 = Tstrata_types_Result_d45d6f07::__nm_zero();
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut r_29: Tstrata_types_Result_d45d6f07 = Tstrata_types_Result_d45d6f07::__nm_zero();
let mut v_30: Arc<str> = Arc::<str>::from("");
let mut r_31: Tstrata_types_Result_d45d6f07 = Tstrata_types_Result_d45d6f07::__nm_zero();
let mut v_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_34: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut v_35: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_36: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_37: Tstd_Option_fdc9bb68 = Tstd_Option_fdc9bb68::__nm_zero();
let mut x_38: Tstd_Option_fdc9bb68 = Tstd_Option_fdc9bb68::__nm_zero();
let mut t_39: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_40: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut v_41: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_42: Tstrata_types_Result_79d3f3e4 = Tstrata_types_Result_79d3f3e4::__nm_zero();
let mut r_43: Tstd_Option_9a3a06b6 = Tstd_Option_9a3a06b6::__nm_zero();
let mut x_44: Tstd_Option_9a3a06b6 = Tstd_Option_9a3a06b6::__nm_zero();
let mut x_45: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut v_46: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_47: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut r_50: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut r_51: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut x_52: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut v_53: Tstrata_types_Result_79d3f3e4 = Tstrata_types_Result_79d3f3e4::__nm_zero();
let mut v_54: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut r_57: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut r_58: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut x_59: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_60: Tstd_Option_28373926 = Tstd_Option_28373926::__nm_zero();
let mut t_61: Tstd_Option_28373926 = Tstd_Option_28373926::__nm_zero();
let mut t_62: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_63: u64 = 0u64;
let mut t_64: u64 = 0u64;
let mut v_66: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: u8 = 0u8;
let mut r_70: Tstd_Option_28373926 = Tstd_Option_28373926::__nm_zero();
let mut r_71: Tstd_Option_28373926 = Tstd_Option_28373926::__nm_zero();
let mut v_72: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_73: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_74: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_75: Tstrata_types_Result_79d3f3e4 = Tstrata_types_Result_79d3f3e4::__nm_zero();
let mut r_76: Tstrata_types_Result_79d3f3e4 = Tstrata_types_Result_79d3f3e4::__nm_zero();
let mut v_77: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_78: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut v_79: Arc<str> = Arc::<str>::from("");
let mut r_80: Tstrata_types_Result_d45d6f07 = Tstrata_types_Result_d45d6f07::__nm_zero();
let mut v_81: Arc<str> = Arc::<str>::from("");
let mut r_82: Tstrata_types_Result_d45d6f07 = Tstrata_types_Result_d45d6f07::__nm_zero();
let mut v_83: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut r_85: Tstrata_types_Result_d45d6f07 = Tstrata_types_Result_d45d6f07::__nm_zero();
let mut r_86: Tstrata_types_Result_d45d6f07 = Tstrata_types_Result_d45d6f07::__nm_zero();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_86 = k_strata_kernel_json_de_invalid_bdcbb93d_u(a0, Arc::<str>::from("struct IndexPosition"));
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_0 = __f0.clone();
r_86 = k_strata_kernel_json_de_invalid_bdcbb93d_u(a0, Arc::<str>::from("struct IndexPosition"));
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_1 = __f0.clone();
r_86 = k_strata_kernel_json_de_invalid_bdcbb93d_u(a0, Arc::<str>::from("struct IndexPosition"));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_2 = __f0.clone();
r_86 = k_strata_kernel_json_de_invalid_bdcbb93d_u(a0, Arc::<str>::from("struct IndexPosition"));
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_3 = __f0.clone();
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.IndexPosition", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_types_Value_ac36a9ea(t_9);
} else {
r_10 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(Arc::<str>::from("invalid length 0, expected struct IndexPosition with 2 elements"))) };
}
x_11 = r_10;
{ let __nm_s = x_11;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_12 = __f0.clone();
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
t_15 = Big::S(1i64);
t_16 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.IndexPosition", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_17 = v_3[__nm_ix(((__nm_btos(t_15)) as u64))].clone();
r_18 = k_strata_kernel_json_de_types_RecordId_0407b064(t_17);
} else {
r_18 = Tstrata_types_Result_79d3f3e4 { v: Arc::new(__nm_Tstrata_types_Result_79d3f3e4::C1(Arc::<str>::from("invalid length 1, expected struct IndexPosition with 2 elements"))) };
}
x_19 = r_18;
{ let __nm_s = x_19;
match &*__nm_s.v {
__nm_Tstrata_types_Result_79d3f3e4::C0(__f0) => {
v_20 = __f0.clone();
t_21 = Big::S(2i64);
t_22 = __nm_blt(t_21, x_4.clone());
if (t_22) != 0 {
t_23 = __nm_bdec(x_4);
t_24 = __nm_cat(&*(Arc::<str>::from("invalid length ")), &*(t_23));
t_25 = __nm_cat(&*(t_24), &*(Arc::<str>::from(", expected fewer elements in array")));
r_27 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(t_25)) };
} else {
t_26 = Tstrata_types_IndexPosition { f_0: v_12, f_1: v_20 };
r_27 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C0(t_26)) };
}
r_29 = r_27;
}
__nm_Tstrata_types_Result_79d3f3e4::C1(__f0) => {
v_28 = __f0.clone();
r_29 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(v_28)) };
}
_ => {
__nm_trap();
}
}
}
r_31 = r_29;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_30 = __f0.clone();
r_31 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(v_30)) };
}
_ => {
__nm_trap();
}
}
}
r_86 = r_31;
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_32 = __f0.clone();
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_34 = k_std_map_get_a108ffd7_u(t_33, v_32.clone(), Arc::<str>::from("value"));
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_37 = Tstd_Option_fdc9bb68 { v: Arc::new(__nm_Tstd_Option_fdc9bb68::C0) };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_35 = __f0.clone();
t_36 = k_strata_kernel_json_de_types_Value_ac36a9ea(v_35);
r_37 = Tstd_Option_fdc9bb68 { v: Arc::new(__nm_Tstd_Option_fdc9bb68::C1(t_36)) };
}
_ => {
__nm_trap();
}
}
}
x_38 = r_37;
t_39 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_40 = k_std_map_get_a108ffd7_u(t_39, v_32, Arc::<str>::from("id"));
{ let __nm_s = t_40;
match &*__nm_s.v {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_43 = Tstd_Option_9a3a06b6 { v: Arc::new(__nm_Tstd_Option_9a3a06b6::C0) };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_41 = __f0.clone();
t_42 = k_strata_kernel_json_de_types_RecordId_0407b064(v_41);
r_43 = Tstd_Option_9a3a06b6 { v: Arc::new(__nm_Tstd_Option_9a3a06b6::C1(t_42)) };
}
_ => {
__nm_trap();
}
}
}
x_44 = r_43;
x_45 = Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
{ let __nm_s = x_38.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fdc9bb68::C0 => {
r_51 = x_45;
}
__nm_Tstd_Option_fdc9bb68::C1(__f0) => {
v_46 = __f0.clone();
{ let __nm_s = v_46;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_47 = __f0.clone();
r_50 = x_45;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_48 = __f0.clone();
t_49 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from("value"), f_1: v_48 };
r_50 = { let mut __t = x_45; let __v = t_49; __nm_push("strata.kernel.json.de.types.IndexPosition", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_51 = r_50;
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
{ let __nm_s = x_44.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9a3a06b6::C0 => {
r_58 = x_52;
}
__nm_Tstd_Option_9a3a06b6::C1(__f0) => {
v_53 = __f0.clone();
{ let __nm_s = v_53;
match &*__nm_s.v {
__nm_Tstrata_types_Result_79d3f3e4::C0(__f0) => {
v_54 = __f0.clone();
r_57 = x_52;
}
__nm_Tstrata_types_Result_79d3f3e4::C1(__f0) => {
v_55 = __f0.clone();
t_56 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from("id"), f_1: v_55 };
r_57 = { let mut __t = x_52; let __v = t_56; __nm_push("strata.kernel.json.de.types.IndexPosition", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_58 = r_57;
}
_ => {
__nm_trap();
}
}
}
x_59 = r_58;
t_60 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
t_61 = t_60;
t_63 = 0u64;
t_64 = (x_59.len() as u64);
'l_L_65: loop {
__nm_tick("strata.kernel.json.de.types.IndexPosition");
if ((((t_63) >= (t_64)) as u8)) != 0 {
break 'l_L_65;
} else {
}
t_62 = x_59[__nm_ix(t_63)].clone();
{ let __nm_s = t_61.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_71 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_62)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
v_66 = __f0.clone();
t_67 = t_62.f_0.clone();
t_68 = v_66.f_0.clone();
t_69 = __nm_slt(&*(t_67), &*(t_68));
if (t_69) != 0 {
r_70 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_62)) };
} else {
r_70 = t_61;
}
r_71 = r_70;
}
_ => {
__nm_trap();
}
}
}
t_61 = r_71;
t_63 = (t_63).wrapping_add(1u64);
}
{ let __nm_s = t_61;
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
{ let __nm_s = x_38;
match &*__nm_s.v {
__nm_Tstd_Option_fdc9bb68::C0 => {
r_73 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(Arc::<str>::from("missing field `value`"))) };
}
__nm_Tstd_Option_fdc9bb68::C1(__f0) => {
v_72 = __f0.clone();
r_73 = v_72;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_73;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_74 = __f0.clone();
{ let __nm_s = x_44;
match &*__nm_s.v {
__nm_Tstd_Option_9a3a06b6::C0 => {
r_76 = Tstrata_types_Result_79d3f3e4 { v: Arc::new(__nm_Tstrata_types_Result_79d3f3e4::C1(Arc::<str>::from("missing field `id`"))) };
}
__nm_Tstd_Option_9a3a06b6::C1(__f0) => {
v_75 = __f0.clone();
r_76 = v_75;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_76;
match &*__nm_s.v {
__nm_Tstrata_types_Result_79d3f3e4::C0(__f0) => {
v_77 = __f0.clone();
t_78 = Tstrata_types_IndexPosition { f_0: v_74, f_1: v_77 };
r_80 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C0(t_78)) };
}
__nm_Tstrata_types_Result_79d3f3e4::C1(__f0) => {
v_79 = __f0.clone();
r_80 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(v_79)) };
}
_ => {
__nm_trap();
}
}
}
r_82 = r_80;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_81 = __f0.clone();
r_82 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(v_81)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_82;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
v_83 = __f0.clone();
t_84 = v_83.f_1.clone();
r_85 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(t_84)) };
}
_ => {
__nm_trap();
}
}
}
r_86 = r_85;
}
_ => {
__nm_trap();
}
}
}
return r_86;
}

pub fn k_strata_kernel_json_de_types_RecordId_0407b064(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_79d3f3e4 {
let mut t_0: Tstrata_types_Result_e6c1e447 = Tstrata_types_Result_e6c1e447::__nm_zero();
let mut v_1: u64 = 0u64;
let mut t_2: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut r_4: Tstrata_types_Result_79d3f3e4 = Tstrata_types_Result_79d3f3e4::__nm_zero();
t_0 = k_strata_kernel_json_de_u64_9b9d55e9(a0);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e6c1e447::C0(__f0) => {
v_1 = __f0.clone();
t_2 = Tstrata_types_RecordId { f_0: v_1 };
r_4 = Tstrata_types_Result_79d3f3e4 { v: Arc::new(__nm_Tstrata_types_Result_79d3f3e4::C0(t_2)) };
}
__nm_Tstrata_types_Result_e6c1e447::C1(__f0) => {
v_3 = __f0.clone();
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
let mut v_0: u8 = 0u8;
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut x_3: Arc<str> = Arc::<str>::from("");
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut r_14: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_15: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_16: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_17: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_18: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_19: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_20: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_21: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Arc<Vec<Tstd_Tuple2_10f8778a>> = Arc::new(Vec::new());
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Tstd_Tuple2_10f8778a = Tstd_Tuple2_10f8778a::__nm_zero();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: u8 = 0u8;
let mut t_32: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_33: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_34: u8 = 0u8;
let mut t_35: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_40: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_41: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_42: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_43: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_44: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: u8 = 0u8;
let mut t_47: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_48: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut v_49: u8 = 0u8;
let mut t_50: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_51: Arc<str> = Arc::<str>::from("");
let mut r_52: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: u8 = 0u8;
let mut t_55: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_56: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut v_57: i64 = 0i64;
let mut t_58: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_59: Arc<str> = Arc::<str>::from("");
let mut r_60: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: u8 = 0u8;
let mut t_63: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_64: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_67: Arc<str> = Arc::<str>::from("");
let mut r_68: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: u8 = 0u8;
let mut t_71: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_72: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut v_73: i64 = 0i64;
let mut t_74: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_75: Arc<str> = Arc::<str>::from("");
let mut r_76: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: u8 = 0u8;
let mut t_79: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_80: Tstrata_types_Result_79d3f3e4 = Tstrata_types_Result_79d3f3e4::__nm_zero();
let mut v_81: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_82: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_83: Arc<str> = Arc::<str>::from("");
let mut r_84: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: u8 = 0u8;
let mut t_87: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fb6d630f> = (Arc::new(|_p0: Tstrata_types_Json| -> Tstrata_types_Result_fb6d630f { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fb6d630f>);
let mut t_88: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_89: Tstrata_types_Result_0b843d97 = Tstrata_types_Result_0b843d97::__nm_zero();
let mut v_90: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_91: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_92: Arc<str> = Arc::<str>::from("");
let mut r_93: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut r_97: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_98: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_99: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_100: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_101: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_102: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_103: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_104: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_105: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_105 = k_strata_kernel_json_de_invalid_d25104b3_u(a0, Arc::<str>::from("string or map"));
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_0 = __f0.clone();
r_105 = k_strata_kernel_json_de_invalid_d25104b3_u(a0, Arc::<str>::from("string or map"));
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_1 = __f0.clone();
r_105 = k_strata_kernel_json_de_invalid_d25104b3_u(a0, Arc::<str>::from("string or map"));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_2 = __f0.clone();
x_3 = v_2;
t_4 = __nm_seq(&*(x_3.clone()), &*(Arc::<str>::from("Null")));
if (t_4) != 0 {
t_5 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_20 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_5)) };
} else {
t_6 = __nm_seq(&*(x_3.clone()), &*(Arc::<str>::from("Bool")));
if (t_6) != 0 {
r_19 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(Arc::<str>::from("invalid type: unit variant, expected newtype variant"))) };
} else {
t_7 = __nm_seq(&*(x_3.clone()), &*(Arc::<str>::from("Int")));
if (t_7) != 0 {
r_18 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(Arc::<str>::from("invalid type: unit variant, expected newtype variant"))) };
} else {
t_8 = __nm_seq(&*(x_3.clone()), &*(Arc::<str>::from("Str")));
if (t_8) != 0 {
r_17 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(Arc::<str>::from("invalid type: unit variant, expected newtype variant"))) };
} else {
t_9 = __nm_seq(&*(x_3.clone()), &*(Arc::<str>::from("Time")));
if (t_9) != 0 {
r_16 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(Arc::<str>::from("invalid type: unit variant, expected newtype variant"))) };
} else {
t_10 = __nm_seq(&*(x_3.clone()), &*(Arc::<str>::from("Ref")));
if (t_10) != 0 {
r_15 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(Arc::<str>::from("invalid type: unit variant, expected newtype variant"))) };
} else {
t_11 = __nm_seq(&*(x_3.clone()), &*(Arc::<str>::from("List")));
if (t_11) != 0 {
r_14 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(Arc::<str>::from("invalid type: unit variant, expected newtype variant"))) };
} else {
t_12 = __nm_cat(&*(Arc::<str>::from("unknown variant `")), &*(x_3));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from("`, expected one of `Null`, `Bool`, `Int`, `Str`, `Time`, `Ref`, `List`")));
r_14 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_13)) };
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
r_105 = r_20;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_21 = __f0.clone();
r_105 = k_strata_kernel_json_de_invalid_d25104b3_u(a0, Arc::<str>::from("string or map"));
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_22 = __f0.clone();
t_23 = k_std_map_size_a9803e75(v_22.clone());
t_24 = Big::S(1i64);
t_25 = __nm_beq(t_23, t_24);
if (t_25) != 0 {
t_26 = k_std_map_entries_cdcfb600(v_22);
t_27 = Big::S(0i64);
t_28 = __nm_bofu((((t_26.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.Value", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_29 = t_26[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
t_30 = t_29.f_0.clone();
t_31 = __nm_seq(&*(t_30), &*(Arc::<str>::from("Null")));
if (t_31) != 0 {
t_32 = t_29.f_1.clone();
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
t_33 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_44 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_33)) };
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_34 = __f0.clone();
t_35 = t_29.f_1.clone();
r_44 = k_strata_kernel_json_de_invalid_d25104b3_u(t_35, Arc::<str>::from("unit"));
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_36 = __f0.clone();
t_37 = t_29.f_1.clone();
r_44 = k_strata_kernel_json_de_invalid_d25104b3_u(t_37, Arc::<str>::from("unit"));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_38 = __f0.clone();
t_39 = t_29.f_1.clone();
r_44 = k_strata_kernel_json_de_invalid_d25104b3_u(t_39, Arc::<str>::from("unit"));
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_40 = __f0.clone();
t_41 = t_29.f_1.clone();
r_44 = k_strata_kernel_json_de_invalid_d25104b3_u(t_41, Arc::<str>::from("unit"));
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_42 = __f0.clone();
t_43 = t_29.f_1.clone();
r_44 = k_strata_kernel_json_de_invalid_d25104b3_u(t_43, Arc::<str>::from("unit"));
}
_ => {
__nm_trap();
}
}
}
r_103 = r_44;
} else {
t_45 = t_29.f_0.clone();
t_46 = __nm_seq(&*(t_45), &*(Arc::<str>::from("Bool")));
if (t_46) != 0 {
t_47 = t_29.f_1.clone();
t_48 = k_strata_kernel_json_de_bool_96e37f39(t_47);
{ let __nm_s = t_48;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
v_49 = __f0.clone();
t_50 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(v_49)) };
r_52 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_50)) };
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
v_51 = __f0.clone();
r_52 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_51)) };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_52;
} else {
t_53 = t_29.f_0.clone();
t_54 = __nm_seq(&*(t_53), &*(Arc::<str>::from("Int")));
if (t_54) != 0 {
t_55 = t_29.f_1.clone();
t_56 = k_strata_kernel_json_de_i64_43d11b9f(t_55);
{ let __nm_s = t_56;
match &*__nm_s.v {
__nm_Tstrata_types_Result_4dad7280::C0(__f0) => {
v_57 = __f0.clone();
t_58 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_57)) };
r_60 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_58)) };
}
__nm_Tstrata_types_Result_4dad7280::C1(__f0) => {
v_59 = __f0.clone();
r_60 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_59)) };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_60;
} else {
t_61 = t_29.f_0.clone();
t_62 = __nm_seq(&*(t_61), &*(Arc::<str>::from("Str")));
if (t_62) != 0 {
t_63 = t_29.f_1.clone();
t_64 = k_strata_kernel_json_de_str_172dcb3a(t_63);
{ let __nm_s = t_64;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_65 = __f0.clone();
t_66 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_65)) };
r_68 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_66)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_67 = __f0.clone();
r_68 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_67)) };
}
_ => {
__nm_trap();
}
}
}
r_100 = r_68;
} else {
t_69 = t_29.f_0.clone();
t_70 = __nm_seq(&*(t_69), &*(Arc::<str>::from("Time")));
if (t_70) != 0 {
t_71 = t_29.f_1.clone();
t_72 = k_strata_kernel_json_de_i64_43d11b9f(t_71);
{ let __nm_s = t_72;
match &*__nm_s.v {
__nm_Tstrata_types_Result_4dad7280::C0(__f0) => {
v_73 = __f0.clone();
t_74 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_73)) };
r_76 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_74)) };
}
__nm_Tstrata_types_Result_4dad7280::C1(__f0) => {
v_75 = __f0.clone();
r_76 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_75)) };
}
_ => {
__nm_trap();
}
}
}
r_99 = r_76;
} else {
t_77 = t_29.f_0.clone();
t_78 = __nm_seq(&*(t_77), &*(Arc::<str>::from("Ref")));
if (t_78) != 0 {
t_79 = t_29.f_1.clone();
t_80 = k_strata_kernel_json_de_types_RecordId_0407b064(t_79);
{ let __nm_s = t_80;
match &*__nm_s.v {
__nm_Tstrata_types_Result_79d3f3e4::C0(__f0) => {
v_81 = __f0.clone();
t_82 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_81)) };
r_84 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_82)) };
}
__nm_Tstrata_types_Result_79d3f3e4::C1(__f0) => {
v_83 = __f0.clone();
r_84 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_83)) };
}
_ => {
__nm_trap();
}
}
}
r_98 = r_84;
} else {
t_85 = t_29.f_0.clone();
t_86 = __nm_seq(&*(t_85), &*(Arc::<str>::from("List")));
if (t_86) != 0 {
t_87 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fb6d630f { k_strata_kernel_json_de_types_Value_ac36a9ea(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fb6d630f>) };
t_88 = t_29.f_1.clone();
t_89 = k_strata_kernel_json_de_array_41429bb6_u(t_87, t_88);
{ let __nm_s = t_89;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0b843d97::C0(__f0) => {
v_90 = __f0.clone();
t_91 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(v_90)) };
r_93 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_91)) };
}
__nm_Tstrata_types_Result_0b843d97::C1(__f0) => {
v_92 = __f0.clone();
r_93 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_92)) };
}
_ => {
__nm_trap();
}
}
}
r_97 = r_93;
} else {
t_94 = t_29.f_0.clone();
t_95 = __nm_cat(&*(Arc::<str>::from("unknown variant `")), &*(t_94));
t_96 = __nm_cat(&*(t_95), &*(Arc::<str>::from("`, expected one of `Null`, `Bool`, `Int`, `Str`, `Time`, `Ref`, `List`")));
r_97 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_96)) };
}
r_98 = r_97;
}
r_99 = r_98;
}
r_100 = r_99;
}
r_101 = r_100;
}
r_102 = r_101;
}
r_103 = r_102;
}
r_104 = r_103;
} else {
r_104 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(Arc::<str>::from("invalid value: map, expected map with a single key"))) };
}
r_105 = r_104;
}
_ => {
__nm_trap();
}
}
}
return r_105;
}

pub fn k_strata_kernel_json_de_u64_9b9d55e9(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_e6c1e447 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Tstrata_types_Result_c9d0406d = Tstrata_types_Result_c9d0406d::__nm_zero();
let mut v_3: Big = Big::default();
let mut t_4: u64 = 0u64;
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut r_6: Tstrata_types_Result_e6c1e447 = Tstrata_types_Result_e6c1e447::__nm_zero();
t_0 = Big::S(0i64);
t_1 = __nm_blit("18446744073709551615");
t_2 = k_strata_kernel_json_de_int_in_510dcb2c_u(a0, Arc::<str>::from("u64"), t_0, t_1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c9d0406d::C0(__f0) => {
v_3 = __f0.clone();
if (((__nm_blt(v_3.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), v_3.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.u64", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_4 = ((__nm_btos(v_3)) as u64);
r_6 = Tstrata_types_Result_e6c1e447 { v: Arc::new(__nm_Tstrata_types_Result_e6c1e447::C0(t_4)) };
}
__nm_Tstrata_types_Result_c9d0406d::C1(__f0) => {
v_5 = __f0.clone();
r_6 = Tstrata_types_Result_e6c1e447 { v: Arc::new(__nm_Tstrata_types_Result_e6c1e447::C1(v_5)) };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_json_de_unexpected_c6831017(mut a0: Tstrata_types_Json) -> Arc<str> {
let mut v_0: u8 = 0u8;
let mut r_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_8: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_8 = Arc::<str>::from("null");
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_0 = __f0.clone();
if (v_0) != 0 {
r_1 = Arc::<str>::from("boolean `true`");
} else {
r_1 = Arc::<str>::from("boolean `false`");
}
r_8 = r_1;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_2 = __f0.clone();
t_3 = __nm_cat(&*(Arc::<str>::from("integer `")), &*(v_2));
r_8 = __nm_cat(&*(t_3), &*(Arc::<str>::from("`")));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_4 = __f0.clone();
t_5 = k_strata_kernel_debug_str_366768f8(v_4);
r_8 = __nm_cat(&*(Arc::<str>::from("string ")), &*(t_5));
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_6 = __f0.clone();
r_8 = Arc::<str>::from("sequence");
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_7 = __f0.clone();
r_8 = Arc::<str>::from("map");
}
_ => {
__nm_trap();
}
}
}
return r_8;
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

pub fn k_strata_kernel_json_map_d0e81648_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a2: Tstd_Map_f7883c28) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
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

pub fn k_strata_kernel_json_str_array_b756dcfb_u(mut a0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>, mut a1: Arc<Vec<Tstrata_types_Expr>>) -> Arc<str> {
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

pub fn k_strata_kernel_json_str_types_ArithOp_d390be46(mut a0: Tstrata_types_ArithOp) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_ArithOp::C0 => {
r_0 = Arc::<str>::from("\"Add\"");
}
__nm_Tstrata_types_ArithOp::C1 => {
r_0 = Arc::<str>::from("\"Sub\"");
}
__nm_Tstrata_types_ArithOp::C2 => {
r_0 = Arc::<str>::from("\"Mul\"");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_str_types_CmpOp_87f9ff76(mut a0: Tstrata_types_CmpOp) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
r_0 = Arc::<str>::from("\"Eq\"");
}
__nm_Tstrata_types_CmpOp::C1 => {
r_0 = Arc::<str>::from("\"Ne\"");
}
__nm_Tstrata_types_CmpOp::C2 => {
r_0 = Arc::<str>::from("\"Lt\"");
}
__nm_Tstrata_types_CmpOp::C3 => {
r_0 = Arc::<str>::from("\"Le\"");
}
__nm_Tstrata_types_CmpOp::C4 => {
r_0 = Arc::<str>::from("\"Gt\"");
}
__nm_Tstrata_types_CmpOp::C5 => {
r_0 = Arc::<str>::from("\"Ge\"");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_str_types_DurationUni_94ecd93f(mut a0: Tstrata_types_DurationUnit) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_DurationUnit::C0 => {
r_0 = Arc::<str>::from("\"Days\"");
}
__nm_Tstrata_types_DurationUnit::C1 => {
r_0 = Arc::<str>::from("\"Hours\"");
}
__nm_Tstrata_types_DurationUnit::C2 => {
r_0 = Arc::<str>::from("\"Minutes\"");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_str_types_Expr_b38783a3(mut a0: Tstrata_types_Expr) -> Arc<str> {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_8: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_19: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_22: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut v_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut v_31: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut v_37: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_38: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut v_41: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_42: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut v_45: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_48: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_59: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut v_72: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut v_75: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_76: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_77: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_86: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut v_93: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_105: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_106: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut v_117: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_118: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_119: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_120: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut v_129: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_130: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_131: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_132: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut t_138: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut v_141: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_142: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_143: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut v_150: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_151: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_152: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_153: Arc<str> = Arc::<str>::from("");
let mut t_154: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut v_159: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_160: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_161: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut v_168: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut r_171: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_json_str_types_Value_7f808bc4(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("{\"Lit\":")), &*(t_1));
r_171 = __nm_cat(&*(t_2), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
t_5 = Arc::new(Vec::<Arc<str>>::new());
t_6 = k_strata_kernel_json_str_types_Scope_ed26290c(v_3);
t_7 = { let mut __t = t_5; let __v = t_6; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_8 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_9 = k_strata_kernel_json_str_via_633b9aef_u(t_8, v_4);
t_10 = { let mut __t = t_7; let __v = t_9; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_11 = k_strata_kernel_json_str_join_b483ab00_u(t_10, Arc::<str>::from("["), Arc::<str>::from("]"));
t_12 = __nm_cat(&*(Arc::<str>::from("{\"Var\":")), &*(t_11));
r_171 = __nm_cat(&*(t_12), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
v_15 = __f2.clone();
t_16 = Arc::new(Vec::<Arc<str>>::new());
t_17 = k_strata_kernel_json_str_types_Scope_ed26290c(v_13);
t_18 = { let mut __t = t_16; let __v = t_17; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_20 = k_strata_kernel_json_str_via_633b9aef_u(t_19, v_14);
t_21 = { let mut __t = t_18; let __v = t_20; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_22 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_23 = k_strata_kernel_json_str_via_633b9aef_u(t_22, v_15);
t_24 = { let mut __t = t_21; let __v = t_23; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_25 = k_strata_kernel_json_str_join_b483ab00_u(t_24, Arc::<str>::from("["), Arc::<str>::from("]"));
t_26 = __nm_cat(&*(Arc::<str>::from("{\"Through\":")), &*(t_25));
r_171 = __nm_cat(&*(t_26), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_27 = __f0.clone();
t_28 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_29 = k_strata_kernel_json_str_via_633b9aef_u(t_28, v_27);
t_30 = __nm_cat(&*(Arc::<str>::from("{\"Param\":")), &*(t_29));
r_171 = __nm_cat(&*(t_30), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C4 => {
r_171 = Arc::<str>::from("\"Now\"");
}
__nm_Tstrata_types_Expr::C5 => {
r_171 = Arc::<str>::from("\"Principal\"");
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_31 = __f0.clone();
t_32 = k_strata_kernel_json_str_types_RoleId_23b87417(v_31);
t_33 = __nm_cat(&*(Arc::<str>::from("{\"HasRole\":")), &*(t_32));
r_171 = __nm_cat(&*(t_33), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_34 = __f0.clone();
t_35 = k_strata_kernel_json_str_types_Expr_b38783a3(v_34);
t_36 = __nm_cat(&*(Arc::<str>::from("{\"Not\":")), &*(t_35));
r_171 = __nm_cat(&*(t_36), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_37 = __f0.clone();
t_38 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_json_str_types_Expr_b38783a3(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_39 = k_strata_kernel_json_str_array_b756dcfb_u(t_38, v_37);
t_40 = __nm_cat(&*(Arc::<str>::from("{\"And\":")), &*(t_39));
r_171 = __nm_cat(&*(t_40), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_41 = __f0.clone();
t_42 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_json_str_types_Expr_b38783a3(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_43 = k_strata_kernel_json_str_array_b756dcfb_u(t_42, v_41);
t_44 = __nm_cat(&*(Arc::<str>::from("{\"Or\":")), &*(t_43));
r_171 = __nm_cat(&*(t_44), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
v_47 = __f2.clone();
t_48 = Arc::new(Vec::<Arc<str>>::new());
t_49 = k_strata_kernel_json_str_types_CmpOp_87f9ff76(v_45);
t_50 = { let mut __t = t_48; let __v = t_49; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_51 = k_strata_kernel_json_str_types_Expr_b38783a3(v_46);
t_52 = { let mut __t = t_50; let __v = t_51; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_53 = k_strata_kernel_json_str_types_Expr_b38783a3(v_47);
t_54 = { let mut __t = t_52; let __v = t_53; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_55 = k_strata_kernel_json_str_join_b483ab00_u(t_54, Arc::<str>::from("["), Arc::<str>::from("]"));
t_56 = __nm_cat(&*(Arc::<str>::from("{\"Cmp\":")), &*(t_55));
r_171 = __nm_cat(&*(t_56), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
t_59 = Arc::new(Vec::<Arc<str>>::new());
t_60 = k_strata_kernel_json_str_types_Expr_b38783a3(v_57);
t_61 = { let mut __t = t_59; let __v = t_60; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_62 = k_strata_kernel_json_str_types_Expr_b38783a3(v_58);
t_63 = { let mut __t = t_61; let __v = t_62; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_64 = k_strata_kernel_json_str_join_b483ab00_u(t_63, Arc::<str>::from("["), Arc::<str>::from("]"));
t_65 = __nm_cat(&*(Arc::<str>::from("{\"In\":")), &*(t_64));
r_171 = __nm_cat(&*(t_65), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_66 = __f0.clone();
t_67 = k_strata_kernel_json_str_types_Expr_b38783a3(v_66);
t_68 = __nm_cat(&*(Arc::<str>::from("{\"IsNull\":")), &*(t_67));
r_171 = __nm_cat(&*(t_68), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_69 = __f0.clone();
t_70 = k_strata_kernel_json_str_types_Expr_b38783a3(v_69);
t_71 = __nm_cat(&*(Arc::<str>::from("{\"Len\":")), &*(t_70));
r_171 = __nm_cat(&*(t_71), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_72 = __f0.clone();
t_73 = k_strata_kernel_json_str_types_Expr_b38783a3(v_72);
t_74 = __nm_cat(&*(Arc::<str>::from("{\"Lower\":")), &*(t_73));
r_171 = __nm_cat(&*(t_74), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
t_77 = Arc::new(Vec::<Arc<str>>::new());
t_78 = k_strata_kernel_json_str_types_Expr_b38783a3(v_75);
t_79 = { let mut __t = t_77; let __v = t_78; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_80 = k_strata_kernel_json_str_types_Expr_b38783a3(v_76);
t_81 = { let mut __t = t_79; let __v = t_80; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_82 = k_strata_kernel_json_str_join_b483ab00_u(t_81, Arc::<str>::from("["), Arc::<str>::from("]"));
t_83 = __nm_cat(&*(Arc::<str>::from("{\"Contains\":")), &*(t_82));
r_171 = __nm_cat(&*(t_83), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
t_86 = Arc::new(Vec::<Arc<str>>::new());
t_87 = k_strata_kernel_json_str_types_Expr_b38783a3(v_84);
t_88 = { let mut __t = t_86; let __v = t_87; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_89 = k_strata_kernel_json_str_types_Expr_b38783a3(v_85);
t_90 = { let mut __t = t_88; let __v = t_89; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_91 = k_strata_kernel_json_str_join_b483ab00_u(t_90, Arc::<str>::from("["), Arc::<str>::from("]"));
t_92 = __nm_cat(&*(Arc::<str>::from("{\"StartsWith\":")), &*(t_91));
r_171 = __nm_cat(&*(t_92), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_93 = __f0.clone();
t_94 = k_strata_kernel_json_str_types_Expr_b38783a3(v_93);
t_95 = __nm_cat(&*(Arc::<str>::from("{\"IsSlug\":")), &*(t_94));
r_171 = __nm_cat(&*(t_95), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_96 = __f0.clone();
t_97 = k_strata_kernel_json_str_types_Expr_b38783a3(v_96);
t_98 = __nm_cat(&*(Arc::<str>::from("{\"Graphemes\":")), &*(t_97));
r_171 = __nm_cat(&*(t_98), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_99 = __f0.clone();
t_100 = k_strata_kernel_json_str_types_Expr_b38783a3(v_99);
t_101 = __nm_cat(&*(Arc::<str>::from("{\"IsEmoji\":")), &*(t_100));
r_171 = __nm_cat(&*(t_101), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_102 = __f0.clone();
v_103 = __f1.clone();
v_104 = __f2.clone();
v_105 = __f3.clone();
t_106 = Arc::new(Vec::<Arc<str>>::new());
t_107 = k_strata_kernel_json_str_types_Expr_b38783a3(v_102);
t_108 = { let mut __t = t_106; let __v = t_107; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_109 = k_strata_kernel_json_str_types_Expr_b38783a3(v_103);
t_110 = { let mut __t = t_108; let __v = t_109; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_111 = k_strata_kernel_json_str_types_Expr_b38783a3(v_104);
t_112 = { let mut __t = t_110; let __v = t_111; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_113 = k_strata_kernel_json_str_types_Expr_b38783a3(v_105);
t_114 = { let mut __t = t_112; let __v = t_113; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_115 = k_strata_kernel_json_str_join_b483ab00_u(t_114, Arc::<str>::from("["), Arc::<str>::from("]"));
t_116 = __nm_cat(&*(Arc::<str>::from("{\"AncestorOf\":")), &*(t_115));
r_171 = __nm_cat(&*(t_116), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_117 = __f0.clone();
v_118 = __f1.clone();
v_119 = __f2.clone();
t_120 = Arc::new(Vec::<Arc<str>>::new());
t_121 = k_strata_kernel_json_str_types_Expr_b38783a3(v_117);
t_122 = { let mut __t = t_120; let __v = t_121; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_123 = k_strata_kernel_json_str_types_Expr_b38783a3(v_118);
t_124 = { let mut __t = t_122; let __v = t_123; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_125 = k_strata_kernel_json_str_types_Expr_b38783a3(v_119);
t_126 = { let mut __t = t_124; let __v = t_125; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_127 = k_strata_kernel_json_str_join_b483ab00_u(t_126, Arc::<str>::from("["), Arc::<str>::from("]"));
t_128 = __nm_cat(&*(Arc::<str>::from("{\"If\":")), &*(t_127));
r_171 = __nm_cat(&*(t_128), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_129 = __f0.clone();
v_130 = __f1.clone();
v_131 = __f2.clone();
t_132 = Arc::new(Vec::<Arc<str>>::new());
t_133 = k_strata_kernel_json_str_types_ArithOp_d390be46(v_129);
t_134 = { let mut __t = t_132; let __v = t_133; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_135 = k_strata_kernel_json_str_types_Expr_b38783a3(v_130);
t_136 = { let mut __t = t_134; let __v = t_135; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_137 = k_strata_kernel_json_str_types_Expr_b38783a3(v_131);
t_138 = { let mut __t = t_136; let __v = t_137; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_139 = k_strata_kernel_json_str_join_b483ab00_u(t_138, Arc::<str>::from("["), Arc::<str>::from("]"));
t_140 = __nm_cat(&*(Arc::<str>::from("{\"Arith\":")), &*(t_139));
r_171 = __nm_cat(&*(t_140), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
t_143 = Arc::new(Vec::<Arc<str>>::new());
t_144 = k_strata_kernel_json_str_types_Expr_b38783a3(v_141);
t_145 = { let mut __t = t_143; let __v = t_144; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_146 = k_strata_kernel_json_str_types_Expr_b38783a3(v_142);
t_147 = { let mut __t = t_145; let __v = t_146; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_148 = k_strata_kernel_json_str_join_b483ab00_u(t_147, Arc::<str>::from("["), Arc::<str>::from("]"));
t_149 = __nm_cat(&*(Arc::<str>::from("{\"MsBetween\":")), &*(t_148));
r_171 = __nm_cat(&*(t_149), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_150 = __f0.clone();
v_151 = __f1.clone();
t_152 = Arc::new(Vec::<Arc<str>>::new());
t_153 = k_strata_kernel_json_str_types_DurationUni_94ecd93f(v_150);
t_154 = { let mut __t = t_152; let __v = t_153; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_155 = k_strata_kernel_json_str_types_Expr_b38783a3(v_151);
t_156 = { let mut __t = t_154; let __v = t_155; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_157 = k_strata_kernel_json_str_join_b483ab00_u(t_156, Arc::<str>::from("["), Arc::<str>::from("]"));
t_158 = __nm_cat(&*(Arc::<str>::from("{\"Duration\":")), &*(t_157));
r_171 = __nm_cat(&*(t_158), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_159 = __f0.clone();
v_160 = __f1.clone();
t_161 = Arc::new(Vec::<Arc<str>>::new());
t_162 = k_strata_kernel_json_str_types_Expr_b38783a3(v_159);
t_163 = { let mut __t = t_161; let __v = t_162; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_164 = k_strata_kernel_json_str_types_Expr_b38783a3(v_160);
t_165 = { let mut __t = t_163; let __v = t_164; __nm_push("strata.kernel.json.str.types.Expr", &mut __t, __v); __t };
t_166 = k_strata_kernel_json_str_join_b483ab00_u(t_165, Arc::<str>::from("["), Arc::<str>::from("]"));
t_167 = __nm_cat(&*(Arc::<str>::from("{\"Concat\":")), &*(t_166));
r_171 = __nm_cat(&*(t_167), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_168 = __f0.clone();
t_169 = k_strata_kernel_json_str_types_Expr_b38783a3(v_168);
t_170 = __nm_cat(&*(Arc::<str>::from("{\"Text\":")), &*(t_169));
r_171 = __nm_cat(&*(t_170), &*(Arc::<str>::from("}")));
}
_ => {
__nm_trap();
}
}
}
return r_171;
}

pub fn k_strata_kernel_json_str_types_IndexPositi_cd796eea(mut a0: Tstrata_types_IndexPosition) -> Arc<str> {
let mut x_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut x_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut x_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
x_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_json_str_types_Value_7f808bc4(t_1);
t_3 = __nm_cat(&*(Arc::<str>::from("\"value\":")), &*(t_2));
x_4 = { let mut __t = x_0; let __v = t_3; __nm_push("strata.kernel.json.str.types.IndexPosition", &mut __t, __v); __t };
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_json_str_types_RecordId_d5579923(t_5);
t_7 = __nm_cat(&*(Arc::<str>::from("\"id\":")), &*(t_6));
x_8 = { let mut __t = x_4; let __v = t_7; __nm_push("strata.kernel.json.str.types.IndexPosition", &mut __t, __v); __t };
return k_strata_kernel_json_str_join_b483ab00_u(x_8, Arc::<str>::from("{"), Arc::<str>::from("}"));
}

pub fn k_strata_kernel_json_str_types_RecordId_d5579923(mut a0: Tstrata_types_RecordId) -> Arc<str> {
let mut t_0: Arc<dyn Fn(u64) -> Tstrata_types_Json> = (Arc::new(|_p0: u64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>);
let mut t_1: u64 = 0u64;
t_0 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
t_1 = a0.f_0.clone();
return k_strata_kernel_json_str_via_557ae7ec_u(t_0, t_1);
}

pub fn k_strata_kernel_json_str_types_RoleId_23b87417(mut a0: Tstrata_types_RoleId) -> Arc<str> {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_1 = a0.f_0.clone();
return k_strata_kernel_json_str_via_633b9aef_u(t_0, t_1);
}

pub fn k_strata_kernel_json_str_types_Scope_ed26290c(mut a0: Tstrata_types_Scope) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
r_0 = Arc::<str>::from("\"Record\"");
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = Arc::<str>::from("\"Old\"");
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = Arc::<str>::from("\"New\"");
}
_ => {
__nm_trap();
}
}
}
return r_0;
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

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb(mut a0: Tstrata_types_EntityKind) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_EntityKind::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("object"))) };
}
__nm_Tstrata_types_EntityKind::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("role"))) };
}
__nm_Tstrata_types_EntityKind::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("capability"))) };
}
__nm_Tstrata_types_EntityKind::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("policy"))) };
}
__nm_Tstrata_types_EntityKind::C4 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("workflow"))) };
}
__nm_Tstrata_types_EntityKind::C5 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("query"))) };
}
__nm_Tstrata_types_EntityKind::C6 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("view"))) };
}
__nm_Tstrata_types_EntityKind::C7 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("segment"))) };
}
__nm_Tstrata_types_EntityKind::C8 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("setting"))) };
}
__nm_Tstrata_types_EntityKind::C9 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("ledger-unit"))) };
}
__nm_Tstrata_types_EntityKind::C10 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("ledger-pool"))) };
}
__nm_Tstrata_types_EntityKind::C11 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("ledger-limit"))) };
}
__nm_Tstrata_types_EntityKind::C12 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("mail-template"))) };
}
__nm_Tstrata_types_EntityKind::C13 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("notice-template"))) };
}
__nm_Tstrata_types_EntityKind::C14 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("token"))) };
}
__nm_Tstrata_types_EntityKind::C15 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("trigger"))) };
}
__nm_Tstrata_types_EntityKind::C16 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("automation"))) };
}
__nm_Tstrata_types_EntityKind::C17 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("operation"))) };
}
__nm_Tstrata_types_EntityKind::C18 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("ui-element"))) };
}
__nm_Tstrata_types_EntityKind::C19 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("hold-rule"))) };
}
__nm_Tstrata_types_EntityKind::C20 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("separation"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_TenantOperation_7d0fdbff(mut a0: Tstrata_types_TenantOperationId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c(mut a0: Tstrata_types_UiAction) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_27: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_28: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_31: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_34: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_UiOutcome = Tstrata_types_UiOutcome::__nm_zero();
let mut t_39: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_41: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_42: Tstrata_types_UiErrorDisplay = Tstrata_types_UiErrorDisplay::__nm_zero();
let mut t_43: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_45: Tstd_Option_3624ff86 = Tstd_Option_3624ff86::__nm_zero();
let mut v_46: Tstrata_types_UiWhenRefused = Tstrata_types_UiWhenRefused::__nm_zero();
let mut t_47: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_48: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_49: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_50: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("screen"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("label"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("operation"), t_11);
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
r_17 = k_std_map_insert_a965dc39_u(t_15, x_12, Arc::<str>::from("form"), t_16);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
t_19 = a0.f_4.clone();
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_23 = x_18;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_20 = __f0.clone();
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = k_strata_kernel_json_str_a5e0b490(v_20);
r_23 = k_std_map_insert_a965dc39_u(t_21, x_18, Arc::<str>::from("row"), t_22);
}
_ => {
__nm_trap();
}
}
}
x_24 = r_23;
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_28 = a0.f_5.clone();
t_29 = k_strata_kernel_json_map_d0e81648_u(t_26, t_27, t_28);
x_30 = k_std_map_insert_a965dc39_u(t_25, x_24, Arc::<str>::from("arguments"), t_29);
t_31 = a0.f_6.clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_35 = x_30;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_32 = __f0.clone();
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_34 = k_strata_kernel_json_str_a5e0b490(v_32);
r_35 = k_std_map_insert_a965dc39_u(t_33, x_30, Arc::<str>::from("confirm"), t_34);
}
_ => {
__nm_trap();
}
}
}
x_36 = r_35;
t_37 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_38 = a0.f_7.clone();
t_39 = k_strata_kernel_json_types_UiOutcome_c6855db9(t_38);
x_40 = k_std_map_insert_a965dc39_u(t_37, x_36, Arc::<str>::from("on_success"), t_39);
t_41 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_42 = a0.f_8.clone();
t_43 = k_strata_kernel_json_types_UiErrorDisplay_97699ecb(t_42);
x_44 = k_std_map_insert_a965dc39_u(t_41, x_40, Arc::<str>::from("on_error"), t_43);
t_45 = a0.f_9.clone();
{ let __nm_s = t_45;
match &*__nm_s.v {
__nm_Tstd_Option_3624ff86::C0 => {
r_49 = x_44;
}
__nm_Tstd_Option_3624ff86::C1(__f0) => {
v_46 = __f0.clone();
t_47 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_48 = k_strata_kernel_json_types_UiWhenRefused_851389c3(v_46);
r_49 = k_std_map_insert_a965dc39_u(t_47, x_44, Arc::<str>::from("when_refused"), t_48);
}
_ => {
__nm_trap();
}
}
}
x_50 = r_49;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_50)) };
}

pub fn k_strata_kernel_json_types_UiAuth_d0fd9064(mut a0: Tstrata_types_UiAuth) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiAuth::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("anyone"))) };
}
__nm_Tstrata_types_UiAuth::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("session"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiControl_f0589c92(mut a0: Tstrata_types_UiControl) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiControl::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("text"))) };
}
__nm_Tstrata_types_UiControl::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("textarea"))) };
}
__nm_Tstrata_types_UiControl::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("password"))) };
}
__nm_Tstrata_types_UiControl::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("checkbox"))) };
}
__nm_Tstrata_types_UiControl::C4 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("select"))) };
}
__nm_Tstrata_types_UiControl::C5 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("radio"))) };
}
__nm_Tstrata_types_UiControl::C6 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("date"))) };
}
__nm_Tstrata_types_UiControl::C7 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("number"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd(mut a0: Tstrata_types_UiDisplayType) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiDisplayType::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("text"))) };
}
__nm_Tstrata_types_UiDisplayType::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("rich-text"))) };
}
__nm_Tstrata_types_UiDisplayType::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("datetime"))) };
}
__nm_Tstrata_types_UiDisplayType::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("date"))) };
}
__nm_Tstrata_types_UiDisplayType::C4 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("duration"))) };
}
__nm_Tstrata_types_UiDisplayType::C5 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("count"))) };
}
__nm_Tstrata_types_UiDisplayType::C6 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("number"))) };
}
__nm_Tstrata_types_UiDisplayType::C7 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("money"))) };
}
__nm_Tstrata_types_UiDisplayType::C8 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("percent"))) };
}
__nm_Tstrata_types_UiDisplayType::C9 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("boolean"))) };
}
__nm_Tstrata_types_UiDisplayType::C10 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("status"))) };
}
__nm_Tstrata_types_UiDisplayType::C11 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("choice"))) };
}
__nm_Tstrata_types_UiDisplayType::C12 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("person"))) };
}
__nm_Tstrata_types_UiDisplayType::C13 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("reference"))) };
}
__nm_Tstrata_types_UiDisplayType::C14 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("references"))) };
}
__nm_Tstrata_types_UiDisplayType::C15 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("tags"))) };
}
__nm_Tstrata_types_UiDisplayType::C16 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("language"))) };
}
__nm_Tstrata_types_UiDisplayType::C17 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("media"))) };
}
__nm_Tstrata_types_UiDisplayType::C18 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("url"))) };
}
__nm_Tstrata_types_UiDisplayType::C19 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("email"))) };
}
__nm_Tstrata_types_UiDisplayType::C20 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("code"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiErrorDisplay_97699ecb(mut a0: Tstrata_types_UiErrorDisplay) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiErrorDisplay::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("inline"))) };
}
__nm_Tstrata_types_UiErrorDisplay::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("toast"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiErrorField_e24e87bc(mut a0: Tstrata_types_UiErrorField) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiErrorField::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("name"))) };
}
__nm_Tstrata_types_UiErrorField::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("prefix"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1(mut a0: Tstrata_types_UiErrorMessage) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_UiErrorOn = Tstrata_types_UiErrorOn::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_20: Tstd_Option_d20b2e08 = Tstd_Option_d20b2e08::__nm_zero();
let mut v_21: Tstrata_types_UiErrorField = Tstrata_types_UiErrorField::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_27: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_UiErrorOn_42412ff3(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("on"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_7 = a0.f_1.clone();
t_8 = k_strata_kernel_json_array_fdd6fec1_u(t_6, t_7);
x_9 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("kinds"), t_8);
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_json_str_a5e0b490(t_11);
x_13 = k_std_map_insert_a965dc39_u(t_10, x_9, Arc::<str>::from("text"), t_12);
t_14 = a0.f_3.clone();
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_18 = x_13;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_15 = __f0.clone();
t_16 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_17 = k_strata_kernel_json_str_a5e0b490(v_15);
r_18 = k_std_map_insert_a965dc39_u(t_16, x_13, Arc::<str>::from("fallback"), t_17);
}
_ => {
__nm_trap();
}
}
}
x_19 = r_18;
t_20 = a0.f_4.clone();
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstd_Option_d20b2e08::C0 => {
r_24 = x_19;
}
__nm_Tstd_Option_d20b2e08::C1(__f0) => {
v_21 = __f0.clone();
t_22 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_23 = k_strata_kernel_json_types_UiErrorField_e24e87bc(v_21);
r_24 = k_std_map_insert_a965dc39_u(t_22, x_19, Arc::<str>::from("field"), t_23);
}
_ => {
__nm_trap();
}
}
}
x_25 = r_24;
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_28 = a0.f_5.clone();
t_29 = k_strata_kernel_json_array_fdd6fec1_u(t_27, t_28);
x_30 = k_std_map_insert_a965dc39_u(t_26, x_25, Arc::<str>::from("applies_to"), t_29);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_30)) };
}

pub fn k_strata_kernel_json_types_UiErrorOn_42412ff3(mut a0: Tstrata_types_UiErrorOn) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiErrorOn::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("check"))) };
}
__nm_Tstrata_types_UiErrorOn::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("error"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiField_0eabdfca(mut a0: Tstrata_types_UiField) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_UiControl = Tstrata_types_UiControl::__nm_zero();
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Tstd_Option_7b468963 = Tstd_Option_7b468963::__nm_zero();
let mut v_18: Arc<Vec<Tstrata_types_UiOption>> = Arc::new(Vec::new());
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Arc<dyn Fn(Tstrata_types_UiOption) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_UiOption| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiOption) -> Tstrata_types_Json>);
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_25: u8 = 0u8;
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_27: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_29: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("name"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("input"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("label"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_types_UiControl_f0589c92(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("control"), t_15);
t_17 = a0.f_4.clone();
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstd_Option_7b468963::C0 => {
r_22 = x_16;
}
__nm_Tstd_Option_7b468963::C1(__f0) => {
v_18 = __f0.clone();
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = { (Arc::new(move |_a0: Tstrata_types_UiOption| -> Tstrata_types_Json { k_strata_kernel_json_types_UiOption_bc1df152(_a0) }) as Arc<dyn Fn(Tstrata_types_UiOption) -> Tstrata_types_Json>) };
t_21 = k_strata_kernel_json_array_496eba6b_u(t_20, v_18);
r_22 = k_std_map_insert_a965dc39_u(t_19, x_16, Arc::<str>::from("options"), t_21);
}
_ => {
__nm_trap();
}
}
}
x_23 = r_22;
t_24 = a0.f_5.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_28 = x_23;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_27 = k_strata_kernel_json_bool_34b91b0e(v_25);
r_28 = k_std_map_insert_a965dc39_u(t_26, x_23, Arc::<str>::from("trim"), t_27);
}
_ => {
__nm_trap();
}
}
}
x_29 = r_28;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_29)) };
}

pub fn k_strata_kernel_json_types_UiForm_3b7013e9(mut a0: Tstrata_types_UiForm) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Tstrata_types_UiField) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_UiField| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiField) -> Tstrata_types_Json>);
let mut t_11: Arc<Vec<Tstrata_types_UiField>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Tstrata_types_UiOutcome = Tstrata_types_UiOutcome::__nm_zero();
let mut t_20: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_23: Tstrata_types_UiErrorDisplay = Tstrata_types_UiErrorDisplay::__nm_zero();
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_26: Tstd_Option_8bca4f8a = Tstd_Option_8bca4f8a::__nm_zero();
let mut v_27: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_28: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_29: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_30: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_33: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("screen"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("operation"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_UiField| -> Tstrata_types_Json { k_strata_kernel_json_types_UiField_0eabdfca(_a0) }) as Arc<dyn Fn(Tstrata_types_UiField) -> Tstrata_types_Json>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_json_array_592effdc_u(t_10, t_11);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("fields"), t_12);
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_json_str_a5e0b490(t_15);
x_17 = k_std_map_insert_a965dc39_u(t_14, x_13, Arc::<str>::from("submit_label"), t_16);
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = a0.f_4.clone();
t_20 = k_strata_kernel_json_types_UiOutcome_c6855db9(t_19);
x_21 = k_std_map_insert_a965dc39_u(t_18, x_17, Arc::<str>::from("on_success"), t_20);
t_22 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_23 = a0.f_5.clone();
t_24 = k_strata_kernel_json_types_UiErrorDisplay_97699ecb(t_23);
x_25 = k_std_map_insert_a965dc39_u(t_22, x_21, Arc::<str>::from("on_error"), t_24);
t_26 = a0.f_6.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_8bca4f8a::C0 => {
r_32 = x_25;
}
__nm_Tstd_Option_8bca4f8a::C1(__f0) => {
v_27 = __f0.clone();
t_28 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_29 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_30 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_31 = k_strata_kernel_json_map_d0e81648_u(t_29, t_30, v_27);
r_32 = k_std_map_insert_a965dc39_u(t_28, x_25, Arc::<str>::from("prefill"), t_31);
}
_ => {
__nm_trap();
}
}
}
x_33 = r_32;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_33)) };
}

pub fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30(mut a0: Tstrata_types_UiLiveBinding) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_UiLiveEvent = Tstrata_types_UiLiveEvent::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("screen"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_UiLiveEvent_413e86fc(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("event"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_json_array_fdd6fec1_u(t_10, t_11);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("kinds"), t_12);
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_json_bool_34b91b0e(t_15);
x_17 = k_std_map_insert_a965dc39_u(t_14, x_13, Arc::<str>::from("objects"), t_16);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_17)) };
}

pub fn k_strata_kernel_json_types_UiLiveEvent_413e86fc(mut a0: Tstrata_types_UiLiveEvent) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiLiveEvent::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("notice"))) };
}
__nm_Tstrata_types_UiLiveEvent::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("session-ended"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiOption_bc1df152(mut a0: Tstrata_types_UiOption) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("value"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("label"), t_7);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
}

pub fn k_strata_kernel_json_types_UiOutcome_c6855db9(mut a0: Tstrata_types_UiOutcome) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = a0.f_0.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_5 = x_0;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_2 = __f0.clone();
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = k_strata_kernel_json_str_a5e0b490(v_2);
r_5 = k_std_map_insert_a965dc39_u(t_3, x_0, Arc::<str>::from("toast"), t_4);
}
_ => {
__nm_trap();
}
}
}
x_6 = r_5;
t_7 = a0.f_1.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_11 = x_6;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_8 = __f0.clone();
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_str_a5e0b490(v_8);
r_11 = k_std_map_insert_a965dc39_u(t_9, x_6, Arc::<str>::from("navigate"), t_10);
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9(mut a0: Tstrata_types_UiScreenKind) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiScreenKind::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("list"))) };
}
__nm_Tstrata_types_UiScreenKind::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("detail"))) };
}
__nm_Tstrata_types_UiScreenKind::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("editor"))) };
}
__nm_Tstrata_types_UiScreenKind::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("settings"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiScreen_94ceb609(mut a0: Tstrata_types_UiScreen) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_UiScreenKind = Tstrata_types_UiScreenKind::__nm_zero();
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: Tstrata_types_UiAuth = Tstrata_types_UiAuth::__nm_zero();
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("route"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_ViewId_5a4298e2(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("view"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("title"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_types_UiScreenKind_3d2e1db9(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("kind"), t_15);
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = a0.f_4.clone();
t_19 = k_strata_kernel_json_types_UiAuth_d0fd9064(t_18);
x_20 = k_std_map_insert_a965dc39_u(t_17, x_16, Arc::<str>::from("auth"), t_19);
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_23 = a0.f_5.clone();
t_24 = k_strata_kernel_json_array_fdd6fec1_u(t_22, t_23);
x_25 = k_std_map_insert_a965dc39_u(t_21, x_20, Arc::<str>::from("query"), t_24);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_25)) };
}

pub fn k_strata_kernel_json_types_UiWhenRefused_851389c3(mut a0: Tstrata_types_UiWhenRefused) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiWhenRefused::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("hide"))) };
}
__nm_Tstrata_types_UiWhenRefused::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("disable"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_ViewId_5a4298e2(mut a0: Tstrata_types_ViewId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_u64_08c95e84(mut a0: u64) -> Tstrata_types_Json {
let mut t_0: Big = Big::default();
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = __nm_bofu(((a0) as u128));
t_1 = __nm_bdec(t_0);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_1)) };
}

