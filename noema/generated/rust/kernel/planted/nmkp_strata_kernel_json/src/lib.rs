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

pub fn k_strata_kernel_json_bool_34b91b0e(mut a0: u8) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(a0)) };
}

pub fn k_strata_kernel_json_escape_0df54c1d(mut a0: Arc<str>) -> Arc<str> {
let mut t_0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: u32 = 0u32;
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut t_31: Arc<dyn Fn(Big) -> Arc<str>> = (Arc::new(|_p0: Big| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<str>>);
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<dyn Fn(Big) -> Arc<str>> = (Arc::new(|_p0: Big| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<str>>);
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut r_50: Arc<str> = Arc::<str>::from("");
let mut r_51: Arc<str> = Arc::<str>::from("");
let mut r_52: Arc<str> = Arc::<str>::from("");
let mut r_53: Arc<str> = Arc::<str>::from("");
let mut r_54: Arc<str> = Arc::<str>::from("");
let mut r_55: Arc<str> = Arc::<str>::from("");
let mut r_56: Arc<str> = Arc::<str>::from("");
let mut r_57: Arc<str> = Arc::<str>::from("");
t_0 = k_std_str_chars_34ebed42(a0);
t_1 = Arc::<str>::from("");
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.json.escape");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
x_6 = k_std_char_code_b1b749bb(t_2);
t_7 = Big::S(34i64);
t_8 = __nm_beq(x_6.clone(), t_7);
if (t_8) != 0 {
r_57 = Arc::<str>::from("\\\"");
} else {
t_9 = Big::S(92i64);
t_10 = __nm_beq(x_6.clone(), t_9);
if (t_10) != 0 {
r_56 = Arc::<str>::from("\\\\");
} else {
t_11 = Big::S(8i64);
t_12 = __nm_beq(x_6.clone(), t_11);
if (t_12) != 0 {
r_55 = Arc::<str>::from("\\b");
} else {
t_13 = Big::S(12i64);
t_14 = __nm_beq(x_6.clone(), t_13);
if (t_14) != 0 {
r_54 = Arc::<str>::from("\\f");
} else {
t_15 = Big::S(10i64);
t_16 = __nm_beq(x_6.clone(), t_15);
if (t_16) != 0 {
r_53 = Arc::<str>::from("\\n");
} else {
t_17 = Big::S(13i64);
t_18 = __nm_beq(x_6.clone(), t_17);
if (t_18) != 0 {
r_52 = Arc::<str>::from("\\r");
} else {
t_19 = Big::S(9i64);
t_20 = __nm_beq(x_6.clone(), t_19);
if (t_20) != 0 {
r_51 = Arc::<str>::from("\\t");
} else {
t_21 = Big::S(32i64);
t_22 = __nm_blt(x_6.clone(), t_21);
if (t_22) != 0 {
t_31 = { (Arc::new(move |_a0: Big| -> Arc<str> { k_strata_kernel_json_escape_0df54c1d_l_23(_a0) }) as Arc<dyn Fn(Big) -> Arc<str>>) };
t_32 = Big::S(16i64);
if (__nm_beq(t_32.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.json.escape", &*(Arc::<str>::from("division by zero")));
} else {
}
t_33 = __nm_bediv(x_6.clone(), t_32);
t_34 = (&*(t_31))(t_33);
t_35 = __nm_cat(&*(Arc::<str>::from("\\u00")), &*(t_34));
t_44 = { (Arc::new(move |_a0: Big| -> Arc<str> { k_strata_kernel_json_escape_0df54c1d_l_36(_a0) }) as Arc<dyn Fn(Big) -> Arc<str>>) };
t_45 = Big::S(16i64);
if (__nm_beq(t_45.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.json.escape", &*(Arc::<str>::from("division by zero")));
} else {
}
t_46 = __nm_bemod(x_6, t_45);
t_47 = (&*(t_44))(t_46);
r_50 = __nm_cat(&*(t_35), &*(t_47));
} else {
t_48 = Arc::new(Vec::<Big>::new());
t_49 = { let mut __t = t_48; let __v = x_6; __nm_push("strata.kernel.json.escape", &mut __t, __v); __t };
r_50 = k_std_unicode_encode_7dd1ca56(t_49);
}
r_51 = r_50;
}
r_52 = r_51;
}
r_53 = r_52;
}
r_54 = r_53;
}
r_55 = r_54;
}
r_56 = r_55;
}
r_57 = r_56;
}
t_1 = __nm_cat(&*(t_1), &*(r_57));
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_json_escape_0df54c1d_l_23(mut a0: Big) -> Arc<str> {
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut r_30: Arc<str> = Arc::<str>::from("");
t_24 = Big::S(10i64);
t_25 = __nm_blt(a0.clone(), t_24);
if (t_25) != 0 {
r_30 = __nm_bdec(a0);
} else {
t_26 = Arc::new(Vec::<Big>::new());
t_27 = Big::S(87i64);
t_28 = __nm_badd(a0, t_27);
t_29 = { let mut __t = t_26; let __v = t_28; __nm_push("strata.kernel.json.escape", &mut __t, __v); __t };
r_30 = k_std_unicode_encode_7dd1ca56(t_29);
}
return r_30;
}

pub fn k_strata_kernel_json_escape_0df54c1d_l_36(mut a0: Big) -> Arc<str> {
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut r_43: Arc<str> = Arc::<str>::from("");
t_37 = Big::S(10i64);
t_38 = __nm_blt(a0.clone(), t_37);
if (t_38) != 0 {
r_43 = __nm_bdec(a0);
} else {
t_39 = Arc::new(Vec::<Big>::new());
t_40 = Big::S(87i64);
t_41 = __nm_badd(a0, t_40);
t_42 = { let mut __t = t_39; let __v = t_41; __nm_push("strata.kernel.json.escape", &mut __t, __v); __t };
r_43 = k_std_unicode_encode_7dd1ca56(t_42);
}
return r_43;
}

pub fn k_strata_kernel_json_i64_7274323c(mut a0: i64) -> Tstrata_types_Json {
let mut t_0: Big = Big::default();
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = __nm_bofs(((a0) as i128));
t_1 = __nm_bdec(t_0);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_1)) };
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

pub fn k_strata_kernel_json_str_types_RecordId_d5579923(mut a0: Tstrata_types_RecordId) -> Arc<str> {
let mut t_0: Arc<dyn Fn(u64) -> Tstrata_types_Json> = (Arc::new(|_p0: u64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>);
let mut t_1: u64 = 0u64;
t_0 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
t_1 = a0.f_0.clone();
return k_strata_kernel_json_str_via_557ae7ec_u(t_0, t_1);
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
let mut v_0: u8 = 0u8;
let mut r_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_7: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_8: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut x_13: Arc<str> = Arc::<str>::from("");
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut r_17: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut r_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut v_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_22: Arc<Vec<Tstd_Tuple2_10f8778a>> = Arc::new(Vec::new());
let mut t_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_25: Tstd_Tuple2_10f8778a = Tstd_Tuple2_10f8778a::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut x_35: Arc<str> = Arc::<str>::from("");
let mut v_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut r_39: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_40: Arc<str> = Arc::<str>::from("");
let mut r_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut r_43: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_43 = Arc::<str>::from("null");
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_0 = __f0.clone();
if (v_0) != 0 {
r_1 = Arc::<str>::from("true");
} else {
r_1 = Arc::<str>::from("false");
}
r_43 = r_1;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_2 = __f0.clone();
r_43 = v_2;
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_json_escape_0df54c1d(v_3);
t_5 = __nm_cat(&*(Arc::<str>::from("\"")), &*(t_4));
r_43 = __nm_cat(&*(t_5), &*(Arc::<str>::from("\"")));
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_6 = __f0.clone();
t_7 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_8 = t_7;
t_10 = 0u64;
t_11 = (v_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.json.text");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = v_6[__nm_ix(t_10)].clone();
x_13 = k_strata_kernel_json_text_9f83c7e0(t_9);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_13)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_14 = __f0.clone();
t_15 = __nm_cat(&*(v_14), &*(Arc::<str>::from(",")));
t_16 = __nm_cat(&*(t_15), &*(x_13));
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_16)) };
}
_ => {
__nm_trap();
}
}
}
t_8 = r_17;
t_10 = (t_10).wrapping_add(1u64);
}
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_19 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_18 = __f0.clone();
r_19 = v_18;
}
_ => {
__nm_trap();
}
}
}
t_20 = __nm_cat(&*(Arc::<str>::from("[")), &*(r_19));
r_43 = __nm_cat(&*(t_20), &*(Arc::<str>::from("]")));
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_21 = __f0.clone();
t_22 = k_std_map_entries_cdcfb600(v_21);
t_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_24 = t_23;
t_26 = 0u64;
t_27 = (t_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.json.text");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_22[__nm_ix(t_26)].clone();
t_29 = t_25.f_0.clone();
t_30 = k_strata_kernel_json_str_a5e0b490(t_29);
t_31 = k_strata_kernel_json_text_9f83c7e0(t_30);
t_32 = __nm_cat(&*(t_31), &*(Arc::<str>::from(":")));
t_33 = t_25.f_1.clone();
t_34 = k_strata_kernel_json_text_9f83c7e0(t_33);
x_35 = __nm_cat(&*(t_32), &*(t_34));
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_39 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_35)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_36 = __f0.clone();
t_37 = __nm_cat(&*(v_36), &*(Arc::<str>::from(",")));
t_38 = __nm_cat(&*(t_37), &*(x_35));
r_39 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_38)) };
}
_ => {
__nm_trap();
}
}
}
t_24 = r_39;
t_26 = (t_26).wrapping_add(1u64);
}
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_41 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_40 = __f0.clone();
r_41 = v_40;
}
_ => {
__nm_trap();
}
}
}
t_42 = __nm_cat(&*(Arc::<str>::from("{")), &*(r_41));
r_43 = __nm_cat(&*(t_42), &*(Arc::<str>::from("}")));
}
_ => {
__nm_trap();
}
}
}
return r_43;
}

pub fn k_strata_kernel_json_types_RecordId_5bd2d2d8(mut a0: Tstrata_types_RecordId) -> Tstrata_types_Json {
let mut t_0: u64 = 0u64;
t_0 = a0.f_0.clone();
return k_strata_kernel_json_u64_08c95e84(t_0);
}

pub fn k_strata_kernel_json_u64_08c95e84(mut a0: u64) -> Tstrata_types_Json {
let mut t_0: Big = Big::default();
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = __nm_bofu(((a0) as u128));
t_1 = __nm_bdec(t_0);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_1)) };
}

