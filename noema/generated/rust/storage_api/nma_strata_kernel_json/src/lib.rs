#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
use nma_std::*;
use nma_strata_types::*;

pub fn k_strata_kernel_json_bool_34b91b0e(mut a0: u8) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(a0)) };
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

pub fn k_strata_kernel_json_i64_7274323c(mut a0: i64) -> Tstrata_types_Json {
let mut t_0: Big = Big::default();
let mut t_1: Arc<String> = Arc::new(String::new());
t_0 = __nm_bofs(((a0) as i128));
t_1 = __nm_bdec(t_0);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_1)) };
}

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

pub fn k_strata_kernel_json_str_types_RecordId_d5579923(mut a0: Tstrata_types_RecordId) -> Arc<String> {
let mut t_0: Arc<dyn Fn(u64) -> Tstrata_types_Json> = (Arc::new(|_p0: u64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>);
t_0 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
return k_strata_kernel_json_str_via_557ae7ec_u(t_0, a0.f_0);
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

pub fn k_strata_kernel_json_u64_08c95e84(mut a0: u64) -> Tstrata_types_Json {
let mut t_0: Big = Big::default();
let mut t_1: Arc<String> = Arc::new(String::new());
t_0 = __nm_bofu(((a0) as u128));
t_1 = __nm_bdec(t_0);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_1)) };
}

