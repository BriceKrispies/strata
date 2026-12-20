#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_f64::*;
use nmk_std_int::*;
use nmk_std_json::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_json_types_1::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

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

