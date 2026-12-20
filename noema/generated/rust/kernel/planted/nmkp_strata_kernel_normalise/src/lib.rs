#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_debug_cyc_1::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;

pub fn k_strata_kernel_normalise_VS16_4cc9461c(mut a0: u8) -> u32 {
return 65039u32;
}

pub fn k_strata_kernel_normalise_emoji_form_6bd1fb21(mut a0: Arc<String>) -> Arc<String> {
let mut x_0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Big = Big::default();
let mut x_11: u32 = 0u32;
let mut t_12: Big = Big::default();
let mut x_13: Big = Big::default();
let mut x_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: u32 = 0u32;
let mut r_17: u8 = 0u8;
let mut x_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: u32 = 0u32;
let mut t_21: u32 = 0u32;
let mut r_22: u8 = 0u8;
let mut x_23: u8 = 0u8;
let mut t_24: u32 = 0u32;
let mut t_25: u8 = 0u8;
let mut x_26: u8 = 0u8;
let mut t_27: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_28: Big = Big::default();
let mut t_29: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut t_37: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_38: u32 = 0u32;
let mut t_39: Big = Big::default();
let mut t_40: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut r_41: Arc<String> = Arc::new(String::new());
let mut r_42: Arc<String> = Arc::new(String::new());
let mut x_43: Arc<String> = Arc::new(String::new());
let mut x_44: u8 = 0u8;
let mut r_45: Arc<String> = Arc::new(String::new());
x_0 = k_std_str_chars_34ebed42(a0.clone());
x_1 = __nm_bofu((((x_0.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = k_std_array_range_b5e8a0dd_u(t_2, x_1.clone());
t_4 = k_strata_kernel_normalise_emoji_form_6bd1fb21_k7155ebc8();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.normalise.emoji_form");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (__nm_ble(t_10, t_6.clone())))) != 0 {
__nm_fail("strata.kernel.normalise.emoji_form", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_11 = x_0[__nm_ix(((__nm_btos(t_6.clone())) as u64))].clone();
t_12 = Big::S(1i64);
x_13 = __nm_badd(t_6, t_12);
x_14 = __nm_blt(x_13.clone(), x_1.clone());
if (x_14) != 0 {
t_15 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_13.clone(), Big::S(0i64))) | (__nm_ble(t_15, x_13.clone())))) != 0 {
__nm_fail("strata.kernel.normalise.emoji_form", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_16 = x_0[__nm_ix(((__nm_btos(x_13.clone())) as u64))].clone();
r_17 = k_strata_kernel_normalise_is_skin_tone_ff9fa761(t_16);
} else {
r_17 = 0u8;
}
x_18 = r_17;
if (x_14) != 0 {
t_19 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_13.clone(), Big::S(0i64))) | (__nm_ble(t_19, x_13.clone())))) != 0 {
__nm_fail("strata.kernel.normalise.emoji_form", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_20 = x_0[__nm_ix(((__nm_btos(x_13)) as u64))].clone();
t_21 = k_strata_kernel_normalise_VS16_4cc9461c(0u8);
r_22 = (((t_20) == (t_21)) as u8);
} else {
r_22 = 0u8;
}
x_23 = r_22;
t_24 = k_strata_kernel_normalise_VS16_4cc9461c(0u8);
t_25 = (((x_11) == (t_24)) as u8);
x_26 = ((t_25) & (x_18));
if (x_26) != 0 {
r_42 = t_5;
} else {
t_27 = k_strata_kernel_normalise_emoji_form_6bd1fb21_kaba5e02b();
t_28 = k_std_char_code_b1b749bb(x_11);
t_29 = { let mut __t = t_27; let __v = t_28; __nm_push("strata.kernel.normalise.emoji_form", &mut __t, __v); __t };
t_30 = k_std_unicode_encode_7dd1ca56(t_29);
t_31 = __nm_cat(t_5, &*{t_30});
t_32 = k_strata_kernel_normalise_text_default_emo_dc3a8f36(x_11);
t_33 = ((x_23) ^ (1u8));
t_34 = ((x_18) ^ (1u8));
t_35 = ((t_33) & (t_34));
t_36 = ((t_32) & (t_35));
if (t_36) != 0 {
t_37 = k_strata_kernel_normalise_emoji_form_6bd1fb21_kaba5e02b();
t_38 = k_strata_kernel_normalise_VS16_4cc9461c(0u8);
t_39 = k_std_char_code_b1b749bb(t_38);
t_40 = { let mut __t = t_37; let __v = t_39; __nm_push("strata.kernel.normalise.emoji_form", &mut __t, __v); __t };
r_41 = k_std_unicode_encode_7dd1ca56(t_40);
} else {
r_41 = k_strata_kernel_normalise_emoji_form_6bd1fb21_k7155ebc8();
}
r_42 = __nm_cat(t_31, &*{r_41});
}
t_5 = r_42;
t_7 = (t_7).wrapping_add(1u64);
}
x_43 = t_5;
x_44 = k_strata_kernel_model_core_tenant_rule_lan_26aca3c2(x_43.clone());
if (x_44) != 0 {
r_45 = x_43;
} else {
r_45 = a0;
}
return r_45;
}

fn k_strata_kernel_normalise_emoji_form_6bd1fb21_k7155ebc8__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_normalise_emoji_form_6bd1fb21_k7155ebc8() -> Arc<String> { __nm_konst(17475900214021083127u64, "k_strata_kernel_normalise_emoji_form_6bd1fb21_k7155ebc8", k_strata_kernel_normalise_emoji_form_6bd1fb21_k7155ebc8__nm_init) }

fn k_strata_kernel_normalise_emoji_form_6bd1fb21_kaba5e02b__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_normalise_emoji_form_6bd1fb21_kaba5e02b() -> Arc<Vec<Big>> { __nm_konst(7177105425518505427u64, "k_strata_kernel_normalise_emoji_form_6bd1fb21_kaba5e02b", k_strata_kernel_normalise_emoji_form_6bd1fb21_kaba5e02b__nm_init) }

pub fn k_strata_kernel_normalise_is_skin_tone_ff9fa761(mut a0: u32) -> u8 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
x_0 = k_std_char_code_b1b749bb(a0);
t_1 = Big::S(127995i64);
t_2 = __nm_ble(t_1, x_0.clone());
t_3 = Big::S(127999i64);
t_4 = __nm_ble(x_0, t_3);
return ((t_2) & (t_4));
}

pub fn k_strata_kernel_normalise_normalise_fields_03311fbe_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstd_Map_53439446) -> Tstd_Map_53439446 {
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_2: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_8: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_9: Tstrata_types_Normalisation = Tstrata_types_Normalisation::__nm_zero();
let mut v_10: u8 = 0u8;
let mut v_11: i64 = 0i64;
let mut v_12: Arc<String> = Arc::new(String::new());
let mut x_13: Arc<String> = Arc::new(String::new());
let mut t_14: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_17: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_18: i64 = 0i64;
let mut v_19: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_20: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_21: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_22: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_23: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
t_0 = k_std_map_entries_53c3aff2(a1.clone());
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.normalise.normalise_fields");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_7 = k_std_map_get_57f6cd71_u(t_6, a0.f_2.clone(), t_2.f_0.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_23 = t_1;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_8 = __f0;
{ let __nm_s = v_8.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_256324a5::C0 => {
r_22 = t_1;
}
__nm_Tstd_Option_256324a5::C1(__f0) => {
v_9 = __f0;
{ let __nm_s = t_2.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_21 = t_1;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_10 = __f0;
r_21 = t_1;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_11 = __f0;
r_21 = t_1;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_12 = __f0;
x_13 = k_strata_kernel_normalise_normalised_62985096_u(v_9, v_12.clone());
t_14 = __nm_seq(&*{x_13.clone()}, &*{v_12});
if (t_14) != 0 {
r_17 = t_1;
} else {
t_15 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_16 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(x_13)) };
r_17 = k_std_map_insert_a112722b_u(t_15, t_1, t_2.f_0, t_16);
}
r_21 = r_17;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_18 = __f0;
r_21 = t_1;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_19 = __f0;
r_21 = t_1;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_20 = __f0;
r_21 = t_1;
}
_ => {
__nm_trap();
}
}
}
r_22 = r_21;
}
_ => {
__nm_trap();
}
}
}
r_23 = r_22;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_23;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_normalise_normalised_62985096_u(mut a0: Tstrata_types_Normalisation, mut a1: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut r_1: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Normalisation::C0 => {
r_1 = k_std_str_nfc_d7b7b459(a1);
}
__nm_Tstrata_types_Normalisation::C1 => {
t_0 = k_std_str_nfc_d7b7b459(a1);
r_1 = k_strata_kernel_normalise_emoji_form_6bd1fb21(t_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_kernel_normalise_text_default_emo_dc3a8f36(mut a0: u32) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
t_0 = k_std_char_is_emoji_b0a07d4f(a0);
t_1 = k_std_char_is_emoji_presentation_6175cdbc(a0);
t_2 = ((t_1) ^ (1u8));
return ((t_0) & (t_2));
}

