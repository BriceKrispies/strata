#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
use nma_std::*;
use nma_std_array::*;
use nma_std_cmp::*;
use nma_std_eq::*;
use nma_std_set::*;
use nma_std_str_cyc_1::*;
use nma_std_utf8::*;
use nma_strata_types::*;

pub fn k_strata_kernel_json_bool_34b91b0e(mut a0: u8) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(a0)) };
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

pub fn k_strata_kernel_json_u64_08c95e84(mut a0: u64) -> Tstrata_types_Json {
let mut t_0: Big = Big::default();
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = __nm_bofu(((a0) as u128));
t_1 = __nm_bdec(t_0);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_1)) };
}

