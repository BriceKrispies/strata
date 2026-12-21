#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc_1::*;
use nmkp_std_char_cyc_2::*;
use nmkp_std_char_cyc_3::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_debug_cyc::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;

pub fn k_strata_kernel_normalise_VS16_4cc9461c(mut a0: u8) -> u32 {
return 65039u32;
}

pub fn k_strata_kernel_normalise_emoji_form_6bd1fb21(mut a0: Arc<String>) -> Arc<String> {
let mut x_0: Arc<Vec<u32>>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: Arc<Vec<Big>>;
let mut t_4: Arc<String>;
let mut t_6: u64;
let mut t_7: u64;
let mut x_42: Arc<String>;
let mut x_43: u8;
let mut r_44: Arc<String>;
x_0 = k_std_str_chars_34ebed42(a0.clone());
x_1 = __nm_bofu((((x_0.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = k_std_array_range_b5e8a0dd_u(t_2, x_1.clone());
t_4 = __nm_t3776096e9733584b();
t_6 = 0u64;
t_7 = (t_3.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.normalise.emoji_form");
let mut t_5: Big;
let mut t_9: Big;
let mut x_10: u32;
let mut t_11: Big;
let mut x_12: Big;
let mut x_13: u8;
let mut r_16: u8;
let mut x_17: u8;
let mut r_21: u8;
let mut x_22: u8;
let mut t_23: u32;
let mut t_24: u8;
let mut x_25: u8;
let mut r_41: Arc<String>;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_3[__nm_ix(t_6)].clone();
t_9 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_9, t_5.clone())))) != 0 {
__nm_fail("strata.kernel.normalise.emoji_form", &*{"array: out of bounds"});
} else {
}
x_10 = x_0[__nm_ix(((__nm_btos(t_5.clone())) as u64))].clone();
t_11 = Big::S(1i64);
x_12 = __nm_badd(t_5, t_11);
x_13 = __nm_blt(x_12.clone(), x_1.clone());
if (x_13) != 0 {
let mut t_14: Big;
let mut t_15: u32;
t_14 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_12.clone(), Big::S(0i64))) | (__nm_ble(t_14, x_12.clone())))) != 0 {
__nm_fail("strata.kernel.normalise.emoji_form", &*{"array: out of bounds"});
} else {
}
t_15 = x_0[__nm_ix(((__nm_btos(x_12.clone())) as u64))].clone();
r_16 = k_strata_kernel_normalise_is_skin_tone_ff9fa761(t_15);
} else {
r_16 = 0u8;
}
x_17 = r_16;
if (x_13) != 0 {
let mut t_18: Big;
let mut t_19: u32;
let mut t_20: u32;
t_18 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_12.clone(), Big::S(0i64))) | (__nm_ble(t_18, x_12.clone())))) != 0 {
__nm_fail("strata.kernel.normalise.emoji_form", &*{"array: out of bounds"});
} else {
}
t_19 = x_0[__nm_ix(((__nm_btos(x_12)) as u64))].clone();
t_20 = k_strata_kernel_normalise_VS16_4cc9461c(0u8);
r_21 = (((t_19) == (t_20)) as u8);
} else {
r_21 = 0u8;
}
x_22 = r_21;
t_23 = k_strata_kernel_normalise_VS16_4cc9461c(0u8);
t_24 = (((x_10) == (t_23)) as u8);
x_25 = ((t_24) & (x_17));
if (x_25) != 0 {
r_41 = t_4;
} else {
let mut t_26: Arc<Vec<Big>>;
let mut t_27: Big;
let mut t_28: Arc<Vec<Big>>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: u8;
let mut t_32: u8;
let mut t_33: u8;
let mut t_34: u8;
let mut t_35: u8;
let mut r_40: Arc<String>;
t_26 = k_strata_kernel_normalise_emoji_form_6bd1fb21_kaba5e02b();
t_27 = k_std_char_code_b1b749bb(x_10);
t_28 = { let mut __t = t_26; let __v = t_27; __nm_push("strata.kernel.normalise.emoji_form", &mut __t, __v); __t };
t_29 = k_std_unicode_encode_7dd1ca56(t_28);
t_30 = __nm_cat(t_4, &*{t_29});
t_31 = k_strata_kernel_normalise_text_default_emo_dc3a8f36(x_10);
t_32 = ((x_22) ^ (1u8));
t_33 = ((x_17) ^ (1u8));
t_34 = ((t_32) & (t_33));
t_35 = ((t_31) & (t_34));
if (t_35) != 0 {
let mut t_36: Arc<Vec<Big>>;
let mut t_37: u32;
let mut t_38: Big;
let mut t_39: Arc<Vec<Big>>;
t_36 = k_strata_kernel_normalise_emoji_form_6bd1fb21_kaba5e02b();
t_37 = k_strata_kernel_normalise_VS16_4cc9461c(0u8);
t_38 = k_std_char_code_b1b749bb(t_37);
t_39 = { let mut __t = t_36; let __v = t_38; __nm_push("strata.kernel.normalise.emoji_form", &mut __t, __v); __t };
r_40 = k_std_unicode_encode_7dd1ca56(t_39);
} else {
r_40 = __nm_t3776096e9733584b();
}
r_41 = __nm_cat(t_30, &*{r_40});
}
t_4 = r_41;
t_6 = (t_6).wrapping_add(1u64);
}
x_42 = t_4;
x_43 = k_strata_kernel_model_core_tenant_rule_lan_26aca3c2(x_42.clone());
if (x_43) != 0 {
r_44 = x_42;
} else {
r_44 = a0;
}
return r_44;
}

fn k_strata_kernel_normalise_emoji_form_6bd1fb21_kaba5e02b__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_normalise_emoji_form_6bd1fb21_kaba5e02b() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_normalise_emoji_form_6bd1fb21_kaba5e02b, k_strata_kernel_normalise_emoji_form_6bd1fb21_kaba5e02b__nm_init)) }

pub fn k_strata_kernel_normalise_is_skin_tone_ff9fa761(mut a0: u32) -> u8 {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut t_3: Big;
let mut t_4: u8;
x_0 = k_std_char_code_b1b749bb(a0);
t_1 = Big::S(127995i64);
t_2 = __nm_ble(t_1, x_0.clone());
t_3 = Big::S(127999i64);
t_4 = __nm_ble(x_0, t_3);
return ((t_2) & (t_4));
}

pub fn k_strata_kernel_normalise_normalise_fields_03311fbe_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstd_Map_53439446) -> Tstd_Map_53439446 {
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
let mut t_1: Tstd_Map_53439446;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_map_entries_53c3aff2(a1.clone());
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.normalise.normalise_fields");
let mut t_2: Tstd_Tuple2_dbd99d95;
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_7: Tstd_Option_0e9265c3;
let mut r_23: Tstd_Map_53439446;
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
let mut v_8: Tstrata_types_FieldDef;
let mut r_22: Tstd_Map_53439446;
v_8 = __f0;
{ let __nm_s = v_8.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_256324a5::C0 => {
r_22 = t_1;
}
__nm_Tstd_Option_256324a5::C1(__f0) => {
let mut v_9: Tstrata_types_Normalisation;
let mut r_21: Tstd_Map_53439446;
v_9 = __f0;
{ let __nm_s = t_2.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_12: Arc<String>;
let mut x_13: Arc<String>;
let mut t_14: u8;
let mut r_17: Tstd_Map_53439446;
v_12 = __f0;
x_13 = k_strata_kernel_normalise_normalised_62985096_u(v_9, v_12.clone());
t_14 = __nm_seq(&*{x_13.clone()}, &*{v_12});
if (t_14) != 0 {
r_17 = t_1;
} else {
let mut t_15: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_16: Tstrata_types_Value;
t_15 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_16 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(x_13)) };
r_17 = k_std_map_insert_a112722b_u(t_15, t_1, t_2.f_0, t_16);
}
r_21 = r_17;
}
_ => {
r_21 = t_1;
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
let mut r_1: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Normalisation::C0 => {
r_1 = k_std_str_nfc_d7b7b459(a1);
}
__nm_Tstrata_types_Normalisation::C1 => {
let mut t_0: Arc<String>;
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
let mut t_0: u8;
let mut r_2: u8;
t_0 = k_std_char_is_emoji_b0a07d4f(a0);
if (t_0) != 0 {
let mut t_1: u8;
t_1 = k_std_char_is_emoji_presentation_6175cdbc(a0);
r_2 = ((t_1) ^ (1u8));
} else {
r_2 = 0u8;
}
return r_2;
}

struct __nm_Ks {
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_normalise_emoji_form_6bd1fb21_kaba5e02b: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_t3776096e9733584b: std::cell::RefCell::new(None), k_strata_kernel_normalise_emoji_form_6bd1fb21_kaba5e02b: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }

