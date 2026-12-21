#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_char_cyc_2::*;
use nmk_std_char_cyc_3::*;
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_f64::*;
use nmk_std_int::*;
use nmk_std_json::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_activation::*;
use nmk_strata_kernel_agents_cyc_1::*;
use nmk_strata_kernel_agents_cyc_2::*;
use nmk_strata_kernel_agents_cyc_3::*;
use nmk_strata_kernel_agents_cyc_4::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>>> { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>>>>) };
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_0(mut cp_63: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>>> {
return { let __c0 = cp_63; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>> { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>>>) };
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_1(mut cp_61: Tstrata_kernel_rules_Lookup, mut cp_62: Tstrata_types_Principal, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>> {
return { let __c0 = cp_61; let __c1 = cp_62; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeDef| -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051> { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>>) };
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_16(mut cp_17: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_18: u8;
t_18 = (&*(cp_17))(a0);
return ((t_18) ^ (1u8));
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_2(mut cp_58: Tstrata_kernel_rules_Lookup, mut cp_59: Tstrata_types_Principal, mut cp_60: Tstrata_types_Timestamp, mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051> {
return { let __c0 = a0; let __c1 = cp_58; let __c2 = cp_59; let __c3 = cp_60; (Arc::new(move |_a0: Tstd_Option_f8e46209| -> Tstd_Option_035f9051 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>) };
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_3(mut cp_4: Tstrata_types_ObjectTypeDef, mut cp_38: Tstrata_kernel_rules_Lookup, mut cp_39: Tstrata_types_Principal, mut cp_41: Tstrata_types_Timestamp, mut a0: Tstd_Option_f8e46209) -> Tstd_Option_035f9051 {
let mut x_13: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>;
let mut x_14: Arc<Vec<Tstrata_types_FieldId>>;
let mut r_57: Tstd_Option_035f9051;
x_13 = { let __c0 = cp_4.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_5(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
x_14 = k_std_map_keys_76c50f89(cp_4.f_2.clone());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
let mut t_15: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_19: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>;
let mut t_20: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_21: Tstd_Set_9f8c6afd;
t_15 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_19 = { let __c0 = x_13; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_16(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_20 = k_std_array_filter_39d6e810_u(t_19, x_14);
t_21 = k_std_set_of_array_9490bc44_u(t_15, t_20);
r_57 = Tstd_Option_035f9051 { v: Arc::new(__nm_Tstd_Option_035f9051::C1(t_21)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_22: Tstrata_types_Record;
let mut t_23: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_24: Tstd_Map_53439446;
let mut t_26: u64;
let mut t_27: u64;
let mut x_36: Tstd_Map_53439446;
let mut x_37: Tstrata_types_Record;
let mut x_40: Tstd_Set_a4e5261e;
let mut x_42: Tstrata_types_Result_41d419d2;
let mut r_56: Tstd_Option_035f9051;
v_22 = __f0;
t_23 = k_std_map_values_e3472a93(cp_4.f_2);
t_24 = v_22.f_6;
t_26 = 0u64;
t_27 = (t_23.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.editor_rules.readable_fields");
let mut t_25: Tstrata_types_FieldDef;
let mut r_35: Tstd_Map_53439446;
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_23[__nm_ix(t_26)].clone();
{ let __nm_s = t_25.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_35 = t_24;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut t_30: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_31: u8;
let mut r_34: Tstd_Map_53439446;
t_30 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_31 = k_std_map_has_2134c802_u(t_30, t_24.clone(), t_25.f_0.clone());
if (t_31) != 0 {
r_34 = t_24;
} else {
let mut t_32: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_33: Tstrata_types_Value;
t_32 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_33 = __nm_c053eefea213274eb();
r_34 = k_std_map_insert_a112722b_u(t_32, t_24, t_25.f_0, t_33);
}
r_35 = r_34;
}
_ => {
__nm_trap();
}
}
}
t_24 = r_35;
t_26 = (t_26).wrapping_add(1u64);
}
x_36 = t_24;
x_37 = Tstrata_types_Record { f_0: v_22.f_0, f_1: v_22.f_1, f_2: v_22.f_2, f_3: v_22.f_3, f_4: v_22.f_4, f_5: v_22.f_5, f_6: x_36 };
x_40 = k_strata_kernel_rules_roles_of_b70b3808_u(cp_38.f_0.clone(), cp_39.clone());
x_42 = k_strata_kernel_read_redact_690b229f_u(cp_38, cp_39, x_40, cp_41, x_37);
{ let __nm_s = x_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
let mut v_43: Tstrata_types_Record;
let mut t_44: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_52: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>;
let mut t_53: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_54: Tstd_Set_9f8c6afd;
v_43 = __f0;
t_44 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_52 = { let __c0 = x_13; let __c1 = v_43.f_6; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_45(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_53 = k_std_array_filter_39d6e810_u(t_52, x_14);
t_54 = k_std_set_of_array_9490bc44_u(t_44, t_53);
r_56 = Tstd_Option_035f9051 { v: Arc::new(__nm_Tstd_Option_035f9051::C1(t_54)) };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
r_56 = __nm_c2d787708c2e99423();
}
_ => {
__nm_trap();
}
}
}
r_57 = r_56;
}
_ => {
__nm_trap();
}
}
}
return r_57;
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_45(mut cp_46: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>, mut cp_50: Tstd_Map_53439446, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_47: u8;
let mut t_48: u8;
let mut t_49: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_51: u8;
t_47 = (&*(cp_46))(a0.clone());
t_48 = ((t_47) ^ (1u8));
t_49 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_51 = k_std_map_has_2134c802_u(t_49, cp_50, a0);
return ((t_48) | (t_51));
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_5(mut cp_7: Tstd_Map_32c06dab, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_8: Tstd_Option_0e9265c3;
let mut r_12: u8;
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_8 = k_std_map_get_57f6cd71_u(t_6, cp_7, a0);
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_12 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_9: Tstrata_types_FieldDef;
let mut r_11: u8;
v_9 = __f0;
{ let __nm_s = v_9.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_11 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
r_11 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_ObjectTypeDef, mut a4: Tstd_Option_f8e46209) -> Tstd_Option_035f9051 {
let mut x_8: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>;
let mut x_9: Arc<Vec<Tstrata_types_FieldId>>;
let mut r_49: Tstd_Option_035f9051;
x_8 = { let __c0 = a3.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
x_9 = k_std_map_keys_76c50f89(a3.f_2.clone());
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>;
let mut t_15: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_16: Tstd_Set_9f8c6afd;
t_10 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_14 = { let __c0 = x_8; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_l_11(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_15 = k_std_array_filter_39d6e810_u(t_14, x_9);
t_16 = k_std_set_of_array_9490bc44_u(t_10, t_15);
r_49 = Tstd_Option_035f9051 { v: Arc::new(__nm_Tstd_Option_035f9051::C1(t_16)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_17: Tstrata_types_Record;
let mut t_18: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_19: Tstd_Map_53439446;
let mut t_21: u64;
let mut t_22: u64;
let mut x_31: Tstd_Map_53439446;
let mut x_32: Tstrata_types_Record;
let mut x_33: Tstd_Set_a4e5261e;
let mut x_34: Tstrata_types_Result_41d419d2;
let mut r_48: Tstd_Option_035f9051;
v_17 = __f0;
t_18 = k_std_map_values_e3472a93(a3.f_2);
t_19 = v_17.f_6;
t_21 = 0u64;
t_22 = (t_18.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.editor_rules.readable_fields");
let mut t_20: Tstrata_types_FieldDef;
let mut r_30: Tstd_Map_53439446;
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = t_18[__nm_ix(t_21)].clone();
{ let __nm_s = t_20.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_30 = t_19;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut t_25: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_26: u8;
let mut r_29: Tstd_Map_53439446;
t_25 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_26 = k_std_map_has_2134c802_u(t_25, t_19.clone(), t_20.f_0.clone());
if (t_26) != 0 {
r_29 = t_19;
} else {
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_28: Tstrata_types_Value;
t_27 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_28 = __nm_c053eefea213274eb();
r_29 = k_std_map_insert_a112722b_u(t_27, t_19, t_20.f_0, t_28);
}
r_30 = r_29;
}
_ => {
__nm_trap();
}
}
}
t_19 = r_30;
t_21 = (t_21).wrapping_add(1u64);
}
x_31 = t_19;
x_32 = Tstrata_types_Record { f_0: v_17.f_0, f_1: v_17.f_1, f_2: v_17.f_2, f_3: v_17.f_3, f_4: v_17.f_4, f_5: v_17.f_5, f_6: x_31 };
x_33 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.f_0.clone(), a1.clone());
x_34 = k_strata_kernel_read_redact_690b229f_u(a0, a1, x_33, a2, x_32);
{ let __nm_s = x_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
let mut v_35: Tstrata_types_Record;
let mut t_36: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_44: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>;
let mut t_45: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_46: Tstd_Set_9f8c6afd;
v_35 = __f0;
t_36 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_44 = { let __c0 = x_8; let __c1 = v_35.f_6; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_l_37(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_45 = k_std_array_filter_39d6e810_u(t_44, x_9);
t_46 = k_std_set_of_array_9490bc44_u(t_36, t_45);
r_48 = Tstd_Option_035f9051 { v: Arc::new(__nm_Tstd_Option_035f9051::C1(t_46)) };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
r_48 = __nm_c2d787708c2e99423();
}
_ => {
__nm_trap();
}
}
}
r_49 = r_48;
}
_ => {
__nm_trap();
}
}
}
return r_49;
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_l_0(mut cp_2: Tstd_Map_32c06dab, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_1: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_3: Tstd_Option_0e9265c3;
let mut r_7: u8;
t_1 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_57f6cd71_u(t_1, cp_2, a0);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_7 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_4: Tstrata_types_FieldDef;
let mut r_6: u8;
v_4 = __f0;
{ let __nm_s = v_4.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_6 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
r_6 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_l_11(mut cp_12: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_13: u8;
t_13 = (&*(cp_12))(a0);
return ((t_13) ^ (1u8));
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_l_37(mut cp_38: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>, mut cp_42: Tstd_Map_53439446, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_39: u8;
let mut t_40: u8;
let mut t_41: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_43: u8;
t_39 = (&*(cp_38))(a0.clone());
t_40 = ((t_39) ^ (1u8));
t_41 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_43 = k_std_map_has_2134c802_u(t_41, cp_42, a0);
return ((t_40) | (t_43));
}

pub fn k_strata_kernel_editor_rules_reads_bb6be6ee_u(mut a0: Tstrata_types_Expr, mut a1: Tstd_Set_284063f7) -> Tstd_Tuple2_a8262514 {
'l_tail: loop {
__nm_tick("strata.kernel.editor_rules.reads");
let mut r_83: Tstd_Tuple2_a8262514;
let mut tcp_a0: Tstrata_types_Expr;
let mut tcp_a1: Tstd_Set_284063f7;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_2: Arc<String>;
v_2 = __f1;
r_83 = k_strata_kernel_editor_rules_reads_bb6be6ee_u_o2(a1, v_2);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
r_83 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: a1 };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_10: Tstrata_types_Expr;
v_10 = __f0;
tcp_a0 = v_10;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_11: Arc<Vec<Tstrata_types_Expr>>;
v_11 = __f0;
r_83 = k_strata_kernel_editor_rules_reads_bb6be6ee_u_o0(a1, v_11);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_19: Arc<Vec<Tstrata_types_Expr>>;
v_19 = __f0;
r_83 = k_strata_kernel_editor_rules_reads_bb6be6ee_u_o1(a1, v_19);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_28: Tstrata_types_Expr;
let mut v_29: Tstrata_types_Expr;
let mut t_30: Tstd_Tuple2_a8262514;
let mut r_31: Tstd_Tuple2_a8262514;
v_28 = __f1;
v_29 = __f2;
t_30 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_28, a1);
if (t_30.f_0) != 0 {
tcp_a0 = v_29;
tcp_a1 = t_30.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
r_31 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_30.f_1 };
}
r_83 = r_31;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_32: Tstrata_types_Expr;
let mut v_33: Tstrata_types_Expr;
let mut t_34: Tstd_Tuple2_a8262514;
let mut r_35: Tstd_Tuple2_a8262514;
v_32 = __f0;
v_33 = __f1;
t_34 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_32, a1);
if (t_34.f_0) != 0 {
tcp_a0 = v_33;
tcp_a1 = t_34.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
r_35 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_34.f_1 };
}
r_83 = r_35;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_36: Tstrata_types_Expr;
v_36 = __f0;
tcp_a0 = v_36;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_37: Tstrata_types_Expr;
v_37 = __f0;
tcp_a0 = v_37;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_38: Tstrata_types_Expr;
v_38 = __f0;
tcp_a0 = v_38;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_39: Tstrata_types_Expr;
let mut v_40: Tstrata_types_Expr;
let mut t_41: Tstd_Tuple2_a8262514;
let mut r_42: Tstd_Tuple2_a8262514;
v_39 = __f0;
v_40 = __f1;
t_41 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_39, a1);
if (t_41.f_0) != 0 {
tcp_a0 = v_40;
tcp_a1 = t_41.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
r_42 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_41.f_1 };
}
r_83 = r_42;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_43: Tstrata_types_Expr;
let mut v_44: Tstrata_types_Expr;
let mut t_45: Tstd_Tuple2_a8262514;
let mut r_46: Tstd_Tuple2_a8262514;
v_43 = __f0;
v_44 = __f1;
t_45 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_43, a1);
if (t_45.f_0) != 0 {
tcp_a0 = v_44;
tcp_a1 = t_45.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
r_46 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_45.f_1 };
}
r_83 = r_46;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_47: Tstrata_types_Expr;
v_47 = __f0;
tcp_a0 = v_47;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_48: Tstrata_types_Expr;
v_48 = __f0;
tcp_a0 = v_48;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_49: Tstrata_types_Expr;
v_49 = __f0;
tcp_a0 = v_49;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_50: Tstrata_types_Expr;
let mut v_51: Tstrata_types_Expr;
let mut v_52: Tstrata_types_Expr;
let mut v_53: Tstrata_types_Expr;
let mut t_54: Tstd_Tuple2_a8262514;
let mut r_59: Tstd_Tuple2_a8262514;
v_50 = __f0;
v_51 = __f1;
v_52 = __f2;
v_53 = __f3;
t_54 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_50, a1);
if (t_54.f_0) != 0 {
let mut t_55: Tstd_Tuple2_a8262514;
let mut r_58: Tstd_Tuple2_a8262514;
t_55 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_51, t_54.f_1);
if (t_55.f_0) != 0 {
let mut t_56: Tstd_Tuple2_a8262514;
let mut r_57: Tstd_Tuple2_a8262514;
t_56 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_52, t_55.f_1);
if (t_56.f_0) != 0 {
tcp_a0 = v_53;
tcp_a1 = t_56.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
r_57 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_56.f_1 };
}
r_58 = r_57;
} else {
r_58 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_55.f_1 };
}
r_59 = r_58;
} else {
r_59 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_54.f_1 };
}
r_83 = r_59;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_60: Tstrata_types_Expr;
let mut v_61: Tstrata_types_Expr;
let mut v_62: Tstrata_types_Expr;
let mut t_63: Tstd_Tuple2_a8262514;
let mut r_66: Tstd_Tuple2_a8262514;
v_60 = __f0;
v_61 = __f1;
v_62 = __f2;
t_63 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_60, a1);
if (t_63.f_0) != 0 {
let mut t_64: Tstd_Tuple2_a8262514;
let mut r_65: Tstd_Tuple2_a8262514;
t_64 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_61, t_63.f_1);
if (t_64.f_0) != 0 {
tcp_a0 = v_62;
tcp_a1 = t_64.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
r_65 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_64.f_1 };
}
r_66 = r_65;
} else {
r_66 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_63.f_1 };
}
r_83 = r_66;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_68: Tstrata_types_Expr;
let mut v_69: Tstrata_types_Expr;
let mut t_70: Tstd_Tuple2_a8262514;
let mut r_71: Tstd_Tuple2_a8262514;
v_68 = __f1;
v_69 = __f2;
t_70 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_68, a1);
if (t_70.f_0) != 0 {
tcp_a0 = v_69;
tcp_a1 = t_70.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
r_71 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_70.f_1 };
}
r_83 = r_71;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_72: Tstrata_types_Expr;
let mut v_73: Tstrata_types_Expr;
let mut t_74: Tstd_Tuple2_a8262514;
let mut r_75: Tstd_Tuple2_a8262514;
v_72 = __f0;
v_73 = __f1;
t_74 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_72, a1);
if (t_74.f_0) != 0 {
tcp_a0 = v_73;
tcp_a1 = t_74.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
r_75 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_74.f_1 };
}
r_83 = r_75;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_77: Tstrata_types_Expr;
v_77 = __f1;
tcp_a0 = v_77;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_78: Tstrata_types_Expr;
let mut v_79: Tstrata_types_Expr;
let mut t_80: Tstd_Tuple2_a8262514;
let mut r_81: Tstd_Tuple2_a8262514;
v_78 = __f0;
v_79 = __f1;
t_80 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_78, a1);
if (t_80.f_0) != 0 {
tcp_a0 = v_79;
tcp_a1 = t_80.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
r_81 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_80.f_1 };
}
r_83 = r_81;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_82: Tstrata_types_Expr;
v_82 = __f0;
tcp_a0 = v_82;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
_ => {
r_83 = Tstd_Tuple2_a8262514 { f_0: 1u8, f_1: a1 };
}
}
}
return r_83;
}
}

pub fn k_strata_kernel_editor_rules_reads_bb6be6ee_u_o0(mut a1: Tstd_Set_284063f7, mut v_11: Arc<Vec<Tstrata_types_Expr>>) -> Tstd_Tuple2_a8262514 {
let mut t_12: Tstd_Tuple2_a8262514;
let mut t_13: Tstd_Tuple2_a8262514;
let mut t_15: u64;
let mut t_16: u64;
let mut r_83: Tstd_Tuple2_a8262514;
t_12 = Tstd_Tuple2_a8262514 { f_0: 1u8, f_1: a1 };
t_13 = t_12;
t_15 = 0u64;
t_16 = (v_11.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.editor_rules.reads");
let mut t_14: Tstrata_types_Expr;
let mut r_18: Tstd_Tuple2_a8262514;
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = v_11[__nm_ix(t_15)].clone();
if (t_13.f_0.clone()) != 0 {
r_18 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(t_14, t_13.f_1);
} else {
r_18 = t_13;
}
t_13 = r_18;
t_15 = (t_15).wrapping_add(1u64);
}
r_83 = t_13;
return r_83;
}

pub fn k_strata_kernel_editor_rules_reads_bb6be6ee_u_o1(mut a1: Tstd_Set_284063f7, mut v_19: Arc<Vec<Tstrata_types_Expr>>) -> Tstd_Tuple2_a8262514 {
let mut t_20: Tstd_Tuple2_a8262514;
let mut t_21: Tstd_Tuple2_a8262514;
let mut t_23: u64;
let mut t_24: u64;
let mut r_83: Tstd_Tuple2_a8262514;
t_20 = Tstd_Tuple2_a8262514 { f_0: 1u8, f_1: a1 };
t_21 = t_20;
t_23 = 0u64;
t_24 = (v_19.len() as u64);
'l_L_25: loop {
__nm_tick("strata.kernel.editor_rules.reads");
let mut t_22: Tstrata_types_Expr;
let mut r_26: Tstd_Tuple2_a8262514;
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = v_19[__nm_ix(t_23)].clone();
if (t_21.f_0.clone()) != 0 {
r_26 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(t_22, t_21.f_1);
} else {
r_26 = t_21;
}
t_21 = r_26;
t_23 = (t_23).wrapping_add(1u64);
}
r_83 = t_21;
return r_83;
}

pub fn k_strata_kernel_editor_rules_reads_bb6be6ee_u_o2(mut a1: Tstd_Set_284063f7, mut v_2: Arc<String>) -> Tstd_Tuple2_a8262514 {
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_4: Tstd_Set_284063f7;
let mut r_83: Tstd_Tuple2_a8262514;
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_std_set_insert_9d1a40e7_u(t_3, a1, v_2);
r_83 = Tstd_Tuple2_a8262514 { f_0: 1u8, f_1: t_4 };
return r_83;
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>>> { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>>>>) };
}

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k0604a3a8__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(0u8)) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k0604a3a8() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_editor_rules_record_rules_3a8d1752_k0604a3a8, k_strata_kernel_editor_rules_record_rules_3a8d1752_k0604a3a8__nm_init)) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k18fe57aa__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t10149e258c6bf065())) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k18fe57aa() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_editor_rules_record_rules_3a8d1752_k18fe57aa, k_strata_kernel_editor_rules_record_rules_3a8d1752_k18fe57aa__nm_init)) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kc643f265__nm_init() -> Arc<Vec<Tstrata_types_Json>> {
return Arc::new(Vec::<Tstrata_types_Json>::new());
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kc643f265() -> Arc<Vec<Tstrata_types_Json>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_editor_rules_record_rules_3a8d1752_kc643f265, k_strata_kernel_editor_rules_record_rules_3a8d1752_kc643f265__nm_init)) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kc6a9ce6d__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t34dc1baeaaa6c139())) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kc6a9ce6d() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_editor_rules_record_rules_3a8d1752_kc6a9ce6d, k_strata_kernel_editor_rules_record_rules_3a8d1752_kc6a9ce6d__nm_init)) }

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_0(mut cp_218: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>>> {
return { let __c0 = cp_218; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>> { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>>>) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_1(mut cp_216: Tstrata_kernel_rules_Lookup, mut cp_217: Tstrata_types_Principal, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>> {
return { let __c0 = cp_216; let __c1 = cp_217; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeDef| -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4> { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>>) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_146(mut a0: Arc<String>) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a0)) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_189(mut cp_191: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_190: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
t_190 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_190, cp_191, a0);
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_195(mut a0: Tstrata_types_FieldId) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a0.f_0)) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_2(mut cp_213: Tstrata_kernel_rules_Lookup, mut cp_214: Tstrata_types_Principal, mut cp_215: Tstrata_types_Timestamp, mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4> {
return { let __c0 = a0; let __c1 = cp_213; let __c2 = cp_214; let __c3 = cp_215; (Arc::new(move |_a0: Tstd_Option_f8e46209| -> Tstd_Option_3ee93bd4 { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_3(mut cp_4: Tstrata_types_ObjectTypeDef, mut cp_5: Tstrata_kernel_rules_Lookup, mut cp_6: Tstrata_types_Principal, mut cp_7: Tstrata_types_Timestamp, mut a0: Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4 {
let mut t_8: Tstd_Option_035f9051;
let mut r_212: Tstd_Option_3ee93bd4;
t_8 = k_strata_kernel_editor_rules_readable_fiel_9a62f498_u(cp_5.clone(), cp_6, cp_7, cp_4.clone(), a0.clone());
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_035f9051::C0 => {
r_212 = __nm_c4522b681b80dd971();
}
__nm_Tstd_Option_035f9051::C1(__f0) => {
let mut v_9: Tstd_Set_9f8c6afd;
v_9 = __f0;
r_212 = k_strata_kernel_editor_rules_record_rules_3a8d1752_l_3_o0(cp_4, v_9, cp_5, a0);
}
_ => {
__nm_trap();
}
}
}
return r_212;
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_3_o0(mut cp_4: Tstrata_types_ObjectTypeDef, mut v_9: Tstd_Set_9f8c6afd, mut cp_5: Tstrata_kernel_rules_Lookup, mut a0: Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4 {
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_15: Tstd_Map_3e2222ea;
let mut t_16: Arc<String>;
let mut t_17: Tstrata_types_Json;
let mut t_18: Tstd_Map_3e2222ea;
let mut t_19: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_20: Arc<Vec<Tstrata_types_Json>>;
let mut t_21: Arc<Vec<Tstrata_types_Json>>;
let mut t_23: u64;
let mut t_24: u64;
let mut t_70: Tstrata_types_Json;
let mut t_71: Tstd_Map_3e2222ea;
let mut t_72: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_73: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_74: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_75: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_76: Tstd_Map_3e2222ea;
let mut t_77: Big;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_types_Json;
let mut t_80: Tstd_Map_3e2222ea;
let mut t_81: Big;
let mut t_82: Arc<String>;
let mut t_83: Tstrata_types_Json;
let mut t_84: Tstd_Map_3e2222ea;
let mut t_85: Big;
let mut t_86: Arc<String>;
let mut t_87: Tstrata_types_Json;
let mut t_88: Tstd_Map_3e2222ea;
let mut t_89: Big;
let mut t_90: Arc<String>;
let mut t_91: Tstrata_types_Json;
let mut t_92: Tstd_Map_3e2222ea;
let mut t_93: Tstrata_types_Json;
let mut t_94: Tstd_Map_3e2222ea;
let mut t_95: Arc<Vec<Tstrata_types_ConstraintDef>>;
let mut t_96: Arc<Vec<Tstrata_types_Json>>;
let mut t_97: Arc<Vec<Tstrata_types_Json>>;
let mut t_99: u64;
let mut t_100: u64;
let mut t_117: Tstrata_types_Json;
let mut t_118: Tstd_Map_3e2222ea;
let mut t_119: Tstrata_types_TenantSchema;
let mut t_120: Arc<Vec<Tstrata_types_WorkflowDef>>;
let mut t_121: Arc<Vec<Tstrata_types_Json>>;
let mut t_122: Arc<Vec<Tstrata_types_Json>>;
let mut t_124: u64;
let mut t_125: u64;
let mut t_209: Tstrata_types_Json;
let mut t_210: Tstd_Map_3e2222ea;
let mut t_211: Tstrata_types_Json;
let mut r_212: Tstd_Option_3ee93bd4;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_std_map_empty_0cbb3f3c();
t_16 = cp_4.f_0.f_0.clone();
t_17 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_16)) };
t_18 = k_std_map_insert_a965dc39_u(t_14, t_15, __nm_t4fedd35a5b9918c4(), t_17);
t_19 = k_std_map_values_e3472a93(cp_4.f_2);
t_20 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kc643f265();
t_21 = t_20;
t_23 = 0u64;
t_24 = (t_19.len() as u64);
'l_L_25: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
let mut t_22: Tstrata_types_FieldDef;
let mut t_26: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_27: u8;
let mut r_69: Arc<Vec<Tstrata_types_Json>>;
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = t_19[__nm_ix(t_23)].clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_27 = k_std_set_has_f402d93c_u(t_26, v_9.clone(), t_22.f_0.clone());
if (t_27) != 0 {
r_69 = k_strata_kernel_editor_rules_record_rules_3a8d1752_l_3_o1(t_22, v_9.clone(), t_21);
} else {
r_69 = t_21;
}
t_21 = r_69;
t_23 = (t_23).wrapping_add(1u64);
}
t_70 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_21)) };
t_71 = k_std_map_insert_a965dc39_u(t_13, t_18, __nm_tfb57c70901b14bad(), t_70);
t_72 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_73 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_74 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_75 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_76 = k_std_map_empty_0cbb3f3c();
t_77 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_78 = __nm_bdec(t_77);
t_79 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_78)) };
t_80 = k_std_map_insert_a965dc39_u(t_75, t_76, __nm_td8b9c954427ca3dd(), t_79);
t_81 = k_strata_kernel_limits_MAX_LIST_LEN_6cffaf8e(0u8);
t_82 = __nm_bdec(t_81);
t_83 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_82)) };
t_84 = k_std_map_insert_a965dc39_u(t_74, t_80, __nm_tac0ad34c51c30e28(), t_83);
t_85 = k_strata_kernel_limits_MAX_UNIQUE_BYTES_068b4933(0u8);
t_86 = __nm_bdec(t_85);
t_87 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_86)) };
t_88 = k_std_map_insert_a965dc39_u(t_73, t_84, __nm_t3b2a0804af2edf77(), t_87);
t_89 = k_strata_kernel_limits_MAX_RECORD_BYTES_71423516(0u8);
t_90 = __nm_bdec(t_89);
t_91 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_90)) };
t_92 = k_std_map_insert_a965dc39_u(t_72, t_88, __nm_tca02761da15ff6e9(), t_91);
t_93 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_92)) };
t_94 = k_std_map_insert_a965dc39_u(t_12, t_71, __nm_t691c4287806602f5(), t_93);
t_95 = k_std_map_values_8ee93d36(cp_4.f_3);
t_96 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kc643f265();
t_97 = t_96;
t_99 = 0u64;
t_100 = (t_95.len() as u64);
'l_L_101: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
let mut t_98: Tstrata_types_ConstraintDef;
let mut t_102: u8;
let mut r_116: Arc<Vec<Tstrata_types_Json>>;
if ((((t_99) >= (t_100)) as u8)) != 0 {
break 'l_L_101;
} else {
}
t_98 = t_95[__nm_ix(t_99)].clone();
t_102 = k_strata_kernel_editor_rules_sendable_de5bc143_u(t_98.f_1.clone(), v_9.clone());
if (t_102) != 0 {
r_116 = k_strata_kernel_editor_rules_record_rules_3a8d1752_l_3_o2(t_98, t_97);
} else {
r_116 = t_97;
}
t_97 = r_116;
t_99 = (t_99).wrapping_add(1u64);
}
t_117 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_97)) };
t_118 = k_std_map_insert_a965dc39_u(t_11, t_94, __nm_tb76ab85461c70eb3(), t_117);
t_119 = cp_5.f_0.f_5;
t_120 = k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(t_119, cp_4.f_0);
t_121 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kc643f265();
t_122 = t_121;
t_124 = 0u64;
t_125 = (t_120.len() as u64);
'l_L_126: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
let mut t_123: Tstrata_types_WorkflowDef;
let mut r_129: Tstd_Option_ac72a09a;
let mut x_130: Tstd_Option_ac72a09a;
let mut t_131: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_132: u8;
let mut r_208: Arc<Vec<Tstrata_types_Json>>;
if ((((t_124) >= (t_125)) as u8)) != 0 {
break 'l_L_126;
} else {
}
t_123 = t_120[__nm_ix(t_124)].clone();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_129 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_127: Tstrata_types_Record;
let mut t_128: Tstrata_types_Value;
v_127 = __f0.clone();
t_128 = k_strata_kernel_state_Record_get_4ef205d7_u(v_127, t_123.f_2.clone());
r_129 = k_strata_kernel_types_Value_as_str_0cf6370d(t_128);
}
_ => {
__nm_trap();
}
}
}
x_130 = r_129;
t_131 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_132 = k_std_set_has_f402d93c_u(t_131, v_9.clone(), t_123.f_2.clone());
if (t_132) != 0 {
r_208 = k_strata_kernel_editor_rules_record_rules_3a8d1752_l_3_o3(t_123, x_130, v_9.clone(), t_122);
} else {
r_208 = t_122;
}
t_122 = r_208;
t_124 = (t_124).wrapping_add(1u64);
}
t_209 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_122)) };
t_210 = k_std_map_insert_a965dc39_u(t_10, t_118, __nm_t03fc49745f60d1d2(), t_209);
t_211 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_210)) };
r_212 = Tstd_Option_3ee93bd4 { v: Arc::new(__nm_Tstd_Option_3ee93bd4::C1(t_211)) };
return r_212;
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_3_o1(mut t_22: Tstrata_types_FieldDef, mut v_9: Tstd_Set_9f8c6afd, mut t_21: Arc<Vec<Tstrata_types_Json>>) -> Arc<Vec<Tstrata_types_Json>> {
let mut t_28: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_29: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_30: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_34: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_36: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_37: Tstd_Map_3e2222ea;
let mut t_38: Arc<String>;
let mut t_39: Tstrata_types_Json;
let mut t_40: Tstd_Map_3e2222ea;
let mut t_41: Tstrata_types_Json;
let mut t_42: Tstd_Map_3e2222ea;
let mut t_43: Arc<String>;
let mut t_44: Tstrata_types_Json;
let mut t_45: Tstd_Map_3e2222ea;
let mut t_46: Arc<String>;
let mut t_47: Tstrata_types_Json;
let mut t_48: Tstd_Map_3e2222ea;
let mut t_49: Tstrata_types_Json;
let mut t_50: Tstd_Map_3e2222ea;
let mut t_51: Tstrata_types_Json;
let mut t_52: Tstd_Map_3e2222ea;
let mut r_57: Tstrata_types_Json;
let mut t_58: Tstd_Map_3e2222ea;
let mut r_62: Tstrata_types_Json;
let mut t_63: Tstd_Map_3e2222ea;
let mut r_66: Tstrata_types_Json;
let mut t_67: Tstd_Map_3e2222ea;
let mut t_68: Tstrata_types_Json;
let mut r_69: Arc<Vec<Tstrata_types_Json>>;
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_30 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_33 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_34 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_35 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_36 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_37 = k_std_map_empty_0cbb3f3c();
t_38 = t_22.f_0.f_0;
t_39 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_38)) };
t_40 = k_std_map_insert_a965dc39_u(t_36, t_37, __nm_tfde4253a55b7c4de(), t_39);
t_41 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_22.f_1)) };
t_42 = k_std_map_insert_a965dc39_u(t_35, t_40, __nm_t3f7e4ecaad55dada(), t_41);
t_43 = k_strata_kernel_editor_rules_shape_68a48684(t_22.f_2.clone());
t_44 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_43)) };
t_45 = k_std_map_insert_a965dc39_u(t_34, t_42, __nm_tfd54bc21bfb4e0e1(), t_44);
t_46 = k_strata_kernel_types_FieldType_name_f8696b0f(t_22.f_2);
t_47 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_46)) };
t_48 = k_std_map_insert_a965dc39_u(t_33, t_45, __nm_t266c69031958641c(), t_47);
t_49 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_22.f_3)) };
t_50 = k_std_map_insert_a965dc39_u(t_32, t_48, __nm_tbccf9675ddb4e96c(), t_49);
t_51 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_22.f_4)) };
t_52 = k_std_map_insert_a965dc39_u(t_31, t_50, __nm_ta60ad34fac54a77b(), t_51);
{ let __nm_s = t_22.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_57 = __nm_c7d9f479e4b67435e();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_53: Tstrata_types_Expr;
let mut t_54: u8;
let mut r_56: Tstrata_types_Json;
v_53 = __f0.clone();
t_54 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_53.clone(), v_9.clone());
if (t_54) != 0 {
let mut t_55: Arc<String>;
t_55 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_53);
r_56 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_55)) };
} else {
r_56 = __nm_c7d9f479e4b67435e();
}
r_57 = r_56;
}
_ => {
__nm_trap();
}
}
}
t_58 = k_std_map_insert_a965dc39_u(t_30, t_52, __nm_ta47c8abb316740f1(), r_57);
{ let __nm_s = t_22.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_62 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k0604a3a8();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_59: Tstrata_types_Expr;
let mut t_60: u8;
let mut t_61: u8;
v_59 = __f0;
t_60 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_59, v_9);
t_61 = ((t_60) ^ (1u8));
r_62 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_61)) };
}
_ => {
__nm_trap();
}
}
}
t_63 = k_std_map_insert_a965dc39_u(t_29, t_58, __nm_t9ca61de1c78201ed(), r_62);
{ let __nm_s = t_22.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_256324a5::C0 => {
r_66 = __nm_c7d9f479e4b67435e();
}
__nm_Tstd_Option_256324a5::C1(__f0) => {
let mut v_64: Tstrata_types_Normalisation;
let mut r_65: Tstrata_types_Json;
v_64 = __f0;
{ let __nm_s = v_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Normalisation::C0 => {
r_65 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k18fe57aa();
}
__nm_Tstrata_types_Normalisation::C1 => {
r_65 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kc6a9ce6d();
}
_ => {
__nm_trap();
}
}
}
r_66 = r_65;
}
_ => {
__nm_trap();
}
}
}
t_67 = k_std_map_insert_a965dc39_u(t_28, t_63, __nm_t58fc7e9a57781487(), r_66);
t_68 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_67)) };
r_69 = { let mut __t = t_21; let __v = t_68; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
return r_69;
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_3_o2(mut t_98: Tstrata_types_ConstraintDef, mut t_97: Arc<Vec<Tstrata_types_Json>>) -> Arc<Vec<Tstrata_types_Json>> {
let mut t_103: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_104: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_105: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_106: Tstd_Map_3e2222ea;
let mut t_107: Arc<String>;
let mut t_108: Tstrata_types_Json;
let mut t_109: Tstd_Map_3e2222ea;
let mut t_110: Arc<String>;
let mut t_111: Tstrata_types_Json;
let mut t_112: Tstd_Map_3e2222ea;
let mut t_113: Tstrata_types_Json;
let mut t_114: Tstd_Map_3e2222ea;
let mut t_115: Tstrata_types_Json;
let mut r_116: Arc<Vec<Tstrata_types_Json>>;
t_103 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_104 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_105 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_106 = k_std_map_empty_0cbb3f3c();
t_107 = t_98.f_0.f_0;
t_108 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_107)) };
t_109 = k_std_map_insert_a965dc39_u(t_105, t_106, __nm_tfde4253a55b7c4de(), t_108);
t_110 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_98.f_1);
t_111 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_110)) };
t_112 = k_std_map_insert_a965dc39_u(t_104, t_109, __nm_t08bee14e38b0afe1(), t_111);
t_113 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_98.f_2)) };
t_114 = k_std_map_insert_a965dc39_u(t_103, t_112, __nm_tb1535ee18e138d45(), t_113);
t_115 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_114)) };
r_116 = { let mut __t = t_97; let __v = t_115; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
return r_116;
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_3_o3(mut t_123: Tstrata_types_WorkflowDef, mut x_130: Tstd_Option_ac72a09a, mut v_9: Tstd_Set_9f8c6afd, mut t_122: Arc<Vec<Tstrata_types_Json>>) -> Arc<Vec<Tstrata_types_Json>> {
let mut t_133: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_134: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_135: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_136: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_137: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_138: Tstd_Map_3e2222ea;
let mut t_139: Arc<String>;
let mut t_140: Tstrata_types_Json;
let mut t_141: Tstd_Map_3e2222ea;
let mut t_142: Arc<String>;
let mut t_143: Tstrata_types_Json;
let mut t_144: Tstd_Map_3e2222ea;
let mut t_145: Arc<Vec<Arc<String>>>;
let mut t_147: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_148: Arc<Vec<Tstrata_types_Json>>;
let mut t_149: u64;
let mut t_150: u64;
let mut t_152: Tstrata_types_Json;
let mut t_153: Tstd_Map_3e2222ea;
let mut r_155: Tstrata_types_Json;
let mut t_156: Tstd_Map_3e2222ea;
let mut t_157: Arc<Vec<Tstrata_types_Json>>;
let mut t_158: Arc<Vec<Tstrata_types_Json>>;
let mut t_160: u64;
let mut t_161: u64;
let mut t_205: Tstrata_types_Json;
let mut t_206: Tstd_Map_3e2222ea;
let mut t_207: Tstrata_types_Json;
let mut r_208: Arc<Vec<Tstrata_types_Json>>;
t_133 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_134 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_135 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_136 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_137 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_138 = k_std_map_empty_0cbb3f3c();
t_139 = t_123.f_0.f_0;
t_140 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_139)) };
t_141 = k_std_map_insert_a965dc39_u(t_137, t_138, __nm_tfde4253a55b7c4de(), t_140);
t_142 = t_123.f_2.f_0;
t_143 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_142)) };
t_144 = k_std_map_insert_a965dc39_u(t_136, t_141, __nm_t9314295f797c7411(), t_143);
t_145 = k_std_set_elements_d9bfcab4(t_123.f_3);
t_147 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_146(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_148 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_149 = 0u64;
t_150 = (t_145.len() as u64);
'l_L_151: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_149) >= (t_150)) as u8)) != 0 {
break 'l_L_151;
} else {
}
{ let __v = (&*(t_147.clone()))(t_145[__nm_ix(t_149)].clone()); __nm_push("strata.kernel.editor_rules.record_rules", &mut t_148, __v); }
t_149 = (t_149).wrapping_add(1u64);
}
t_152 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_148)) };
t_153 = k_std_map_insert_a965dc39_u(t_135, t_144, __nm_tc9f4472bf05871c6(), t_152);
{ let __nm_s = x_130.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_155 = __nm_c7d9f479e4b67435e();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_154: Arc<String>;
v_154 = __f0.clone();
r_155 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_154)) };
}
_ => {
__nm_trap();
}
}
}
t_156 = k_std_map_insert_a965dc39_u(t_134, t_153, __nm_t9025dcd4ce5da610(), r_155);
t_157 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kc643f265();
t_158 = t_157;
t_160 = 0u64;
t_161 = (t_123.f_4.len() as u64);
'l_L_162: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
let mut t_159: Tstrata_types_WorkflowTransition;
let mut r_164: u8;
let mut r_204: Arc<Vec<Tstrata_types_Json>>;
if ((((t_160) >= (t_161)) as u8)) != 0 {
break 'l_L_162;
} else {
}
t_159 = t_123.f_4[__nm_ix(t_160)].clone();
{ let __nm_s = x_130.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_164 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_163: Arc<String>;
v_163 = __f0.clone();
r_164 = __nm_seq(&*{t_159.f_1.clone()}, &*{v_163});
}
_ => {
__nm_trap();
}
}
}
if (r_164) != 0 {
let mut t_165: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_166: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_167: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_168: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_169: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_170: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_171: Tstd_Map_3e2222ea;
let mut t_172: Tstrata_types_Json;
let mut t_173: Tstd_Map_3e2222ea;
let mut t_174: Tstrata_types_Json;
let mut t_175: Tstd_Map_3e2222ea;
let mut t_176: Tstrata_types_Json;
let mut t_177: Tstd_Map_3e2222ea;
let mut r_182: Tstrata_types_Json;
let mut t_183: Tstd_Map_3e2222ea;
let mut r_187: Tstrata_types_Json;
let mut t_188: Tstd_Map_3e2222ea;
let mut t_192: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>;
let mut t_193: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_194: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_196: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>;
let mut t_197: Arc<Vec<Tstrata_types_Json>>;
let mut t_198: u64;
let mut t_199: u64;
let mut t_201: Tstrata_types_Json;
let mut t_202: Tstd_Map_3e2222ea;
let mut t_203: Tstrata_types_Json;
t_165 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_166 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_167 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_168 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_169 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_170 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_171 = k_std_map_empty_0cbb3f3c();
t_172 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_159.f_0)) };
t_173 = k_std_map_insert_a965dc39_u(t_170, t_171, __nm_tb3567205c278791d(), t_172);
t_174 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_159.f_1)) };
t_175 = k_std_map_insert_a965dc39_u(t_169, t_173, __nm_taa69f3192b956b46(), t_174);
t_176 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_159.f_2)) };
t_177 = k_std_map_insert_a965dc39_u(t_168, t_175, __nm_tda228ee5dc576ee3(), t_176);
{ let __nm_s = t_159.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_182 = __nm_c7d9f479e4b67435e();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_178: Tstrata_types_Expr;
let mut t_179: u8;
let mut r_181: Tstrata_types_Json;
v_178 = __f0.clone();
t_179 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_178.clone(), v_9.clone());
if (t_179) != 0 {
let mut t_180: Arc<String>;
t_180 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
r_181 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_180)) };
} else {
r_181 = __nm_c7d9f479e4b67435e();
}
r_182 = r_181;
}
_ => {
__nm_trap();
}
}
}
t_183 = k_std_map_insert_a965dc39_u(t_167, t_177, __nm_t2e74f616d93a1ef3(), r_182);
{ let __nm_s = t_159.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_187 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k0604a3a8();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_184: Tstrata_types_Expr;
let mut t_185: u8;
let mut t_186: u8;
v_184 = __f0;
t_185 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_184, v_9.clone());
t_186 = ((t_185) ^ (1u8));
r_187 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_186)) };
}
_ => {
__nm_trap();
}
}
}
t_188 = k_std_map_insert_a965dc39_u(t_166, t_183, __nm_te11f0e96b6d93957(), r_187);
t_192 = { let __c0 = v_9.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_189(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_193 = k_std_map_keys_3954ef05(t_159.f_4);
t_194 = k_std_array_filter_39d6e810_u(t_192, t_193);
t_196 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_195(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_197 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_198 = 0u64;
t_199 = (t_194.len() as u64);
'l_L_200: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_198) >= (t_199)) as u8)) != 0 {
break 'l_L_200;
} else {
}
{ let __v = (&*(t_196.clone()))(t_194[__nm_ix(t_198)].clone()); __nm_push("strata.kernel.editor_rules.record_rules", &mut t_197, __v); }
t_198 = (t_198).wrapping_add(1u64);
}
t_201 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_197)) };
t_202 = k_std_map_insert_a965dc39_u(t_165, t_188, __nm_t5244b624b4c4bab2(), t_201);
t_203 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_202)) };
r_204 = { let mut __t = t_158; let __v = t_203; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
} else {
r_204 = t_158;
}
t_158 = r_204;
t_160 = (t_160).wrapping_add(1u64);
}
t_205 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_158)) };
t_206 = k_std_map_insert_a965dc39_u(t_133, t_156, __nm_tb3a16a0627226fb4(), t_205);
t_207 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_206)) };
r_208 = { let mut __t = t_122; let __v = t_207; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
return r_208;
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_ObjectTypeDef, mut a4: Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4 {
let mut t_0: Tstd_Option_035f9051;
let mut r_204: Tstd_Option_3ee93bd4;
t_0 = k_strata_kernel_editor_rules_readable_fiel_9a62f498_u(a0.clone(), a1, a2, a3.clone(), a4.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_035f9051::C0 => {
r_204 = __nm_c4522b681b80dd971();
}
__nm_Tstd_Option_035f9051::C1(__f0) => {
let mut v_1: Tstd_Set_9f8c6afd;
v_1 = __f0;
r_204 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_o0(a3, v_1, a0, a4);
}
_ => {
__nm_trap();
}
}
}
return r_204;
}

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k028a44c7__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(0u8)) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k028a44c7() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k028a44c7, k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k028a44c7__nm_init)) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10d6199e__nm_init() -> Arc<Vec<Tstrata_types_Json>> {
return Arc::new(Vec::<Tstrata_types_Json>::new());
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10d6199e() -> Arc<Vec<Tstrata_types_Json>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10d6199e, k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10d6199e__nm_init)) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k3f92a82d__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t34dc1baeaaa6c139())) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k3f92a82d() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k3f92a82d, k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k3f92a82d__nm_init)) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5c479e49__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t10149e258c6bf065())) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5c479e49() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5c479e49, k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5c479e49__nm_init)) }

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_l_138(mut a0: Arc<String>) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a0)) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_l_181(mut cp_183: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_182: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
t_182 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_182, cp_183, a0);
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_l_187(mut a0: Tstrata_types_FieldId) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a0.f_0)) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_o0(mut a3: Tstrata_types_ObjectTypeDef, mut v_1: Tstd_Set_9f8c6afd, mut a0: Tstrata_kernel_rules_Lookup, mut a4: Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4 {
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<String>;
let mut t_9: Tstrata_types_Json;
let mut t_10: Tstd_Map_3e2222ea;
let mut t_11: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_12: Arc<Vec<Tstrata_types_Json>>;
let mut t_13: Arc<Vec<Tstrata_types_Json>>;
let mut t_15: u64;
let mut t_16: u64;
let mut t_62: Tstrata_types_Json;
let mut t_63: Tstd_Map_3e2222ea;
let mut t_64: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_65: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_66: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_67: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_68: Tstd_Map_3e2222ea;
let mut t_69: Big;
let mut t_70: Arc<String>;
let mut t_71: Tstrata_types_Json;
let mut t_72: Tstd_Map_3e2222ea;
let mut t_73: Big;
let mut t_74: Arc<String>;
let mut t_75: Tstrata_types_Json;
let mut t_76: Tstd_Map_3e2222ea;
let mut t_77: Big;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_types_Json;
let mut t_80: Tstd_Map_3e2222ea;
let mut t_81: Big;
let mut t_82: Arc<String>;
let mut t_83: Tstrata_types_Json;
let mut t_84: Tstd_Map_3e2222ea;
let mut t_85: Tstrata_types_Json;
let mut t_86: Tstd_Map_3e2222ea;
let mut t_87: Arc<Vec<Tstrata_types_ConstraintDef>>;
let mut t_88: Arc<Vec<Tstrata_types_Json>>;
let mut t_89: Arc<Vec<Tstrata_types_Json>>;
let mut t_91: u64;
let mut t_92: u64;
let mut t_109: Tstrata_types_Json;
let mut t_110: Tstd_Map_3e2222ea;
let mut t_111: Tstrata_types_TenantSchema;
let mut t_112: Arc<Vec<Tstrata_types_WorkflowDef>>;
let mut t_113: Arc<Vec<Tstrata_types_Json>>;
let mut t_114: Arc<Vec<Tstrata_types_Json>>;
let mut t_116: u64;
let mut t_117: u64;
let mut t_201: Tstrata_types_Json;
let mut t_202: Tstd_Map_3e2222ea;
let mut t_203: Tstrata_types_Json;
let mut r_204: Tstd_Option_3ee93bd4;
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = k_std_map_empty_0cbb3f3c();
t_8 = a3.f_0.f_0.clone();
t_9 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_8)) };
t_10 = k_std_map_insert_a965dc39_u(t_6, t_7, __nm_t4fedd35a5b9918c4(), t_9);
t_11 = k_std_map_values_e3472a93(a3.f_2);
t_12 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10d6199e();
t_13 = t_12;
t_15 = 0u64;
t_16 = (t_11.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
let mut t_14: Tstrata_types_FieldDef;
let mut t_18: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_19: u8;
let mut r_61: Arc<Vec<Tstrata_types_Json>>;
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = t_11[__nm_ix(t_15)].clone();
t_18 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_19 = k_std_set_has_f402d93c_u(t_18, v_1.clone(), t_14.f_0.clone());
if (t_19) != 0 {
r_61 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_o1(t_14, v_1.clone(), t_13);
} else {
r_61 = t_13;
}
t_13 = r_61;
t_15 = (t_15).wrapping_add(1u64);
}
t_62 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_13)) };
t_63 = k_std_map_insert_a965dc39_u(t_5, t_10, __nm_tfb57c70901b14bad(), t_62);
t_64 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_65 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_66 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_67 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_68 = k_std_map_empty_0cbb3f3c();
t_69 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_70 = __nm_bdec(t_69);
t_71 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_70)) };
t_72 = k_std_map_insert_a965dc39_u(t_67, t_68, __nm_td8b9c954427ca3dd(), t_71);
t_73 = k_strata_kernel_limits_MAX_LIST_LEN_6cffaf8e(0u8);
t_74 = __nm_bdec(t_73);
t_75 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_74)) };
t_76 = k_std_map_insert_a965dc39_u(t_66, t_72, __nm_tac0ad34c51c30e28(), t_75);
t_77 = k_strata_kernel_limits_MAX_UNIQUE_BYTES_068b4933(0u8);
t_78 = __nm_bdec(t_77);
t_79 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_78)) };
t_80 = k_std_map_insert_a965dc39_u(t_65, t_76, __nm_t3b2a0804af2edf77(), t_79);
t_81 = k_strata_kernel_limits_MAX_RECORD_BYTES_71423516(0u8);
t_82 = __nm_bdec(t_81);
t_83 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_82)) };
t_84 = k_std_map_insert_a965dc39_u(t_64, t_80, __nm_tca02761da15ff6e9(), t_83);
t_85 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_84)) };
t_86 = k_std_map_insert_a965dc39_u(t_4, t_63, __nm_t691c4287806602f5(), t_85);
t_87 = k_std_map_values_8ee93d36(a3.f_3);
t_88 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10d6199e();
t_89 = t_88;
t_91 = 0u64;
t_92 = (t_87.len() as u64);
'l_L_93: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
let mut t_90: Tstrata_types_ConstraintDef;
let mut t_94: u8;
let mut r_108: Arc<Vec<Tstrata_types_Json>>;
if ((((t_91) >= (t_92)) as u8)) != 0 {
break 'l_L_93;
} else {
}
t_90 = t_87[__nm_ix(t_91)].clone();
t_94 = k_strata_kernel_editor_rules_sendable_de5bc143_u(t_90.f_1.clone(), v_1.clone());
if (t_94) != 0 {
r_108 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_o2(t_90, t_89);
} else {
r_108 = t_89;
}
t_89 = r_108;
t_91 = (t_91).wrapping_add(1u64);
}
t_109 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_89)) };
t_110 = k_std_map_insert_a965dc39_u(t_3, t_86, __nm_tb76ab85461c70eb3(), t_109);
t_111 = a0.f_0.f_5;
t_112 = k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(t_111, a3.f_0);
t_113 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10d6199e();
t_114 = t_113;
t_116 = 0u64;
t_117 = (t_112.len() as u64);
'l_L_118: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
let mut t_115: Tstrata_types_WorkflowDef;
let mut r_121: Tstd_Option_ac72a09a;
let mut x_122: Tstd_Option_ac72a09a;
let mut t_123: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_124: u8;
let mut r_200: Arc<Vec<Tstrata_types_Json>>;
if ((((t_116) >= (t_117)) as u8)) != 0 {
break 'l_L_118;
} else {
}
t_115 = t_112[__nm_ix(t_116)].clone();
{ let __nm_s = a4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_121 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_119: Tstrata_types_Record;
let mut t_120: Tstrata_types_Value;
v_119 = __f0.clone();
t_120 = k_strata_kernel_state_Record_get_4ef205d7_u(v_119, t_115.f_2.clone());
r_121 = k_strata_kernel_types_Value_as_str_0cf6370d(t_120);
}
_ => {
__nm_trap();
}
}
}
x_122 = r_121;
t_123 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_124 = k_std_set_has_f402d93c_u(t_123, v_1.clone(), t_115.f_2.clone());
if (t_124) != 0 {
r_200 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_o3(t_115, x_122, v_1.clone(), t_114);
} else {
r_200 = t_114;
}
t_114 = r_200;
t_116 = (t_116).wrapping_add(1u64);
}
t_201 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_114)) };
t_202 = k_std_map_insert_a965dc39_u(t_2, t_110, __nm_t03fc49745f60d1d2(), t_201);
t_203 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_202)) };
r_204 = Tstd_Option_3ee93bd4 { v: Arc::new(__nm_Tstd_Option_3ee93bd4::C1(t_203)) };
return r_204;
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_o1(mut t_14: Tstrata_types_FieldDef, mut v_1: Tstd_Set_9f8c6afd, mut t_13: Arc<Vec<Tstrata_types_Json>>) -> Arc<Vec<Tstrata_types_Json>> {
let mut t_20: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_23: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_24: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_28: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_29: Tstd_Map_3e2222ea;
let mut t_30: Arc<String>;
let mut t_31: Tstrata_types_Json;
let mut t_32: Tstd_Map_3e2222ea;
let mut t_33: Tstrata_types_Json;
let mut t_34: Tstd_Map_3e2222ea;
let mut t_35: Arc<String>;
let mut t_36: Tstrata_types_Json;
let mut t_37: Tstd_Map_3e2222ea;
let mut t_38: Arc<String>;
let mut t_39: Tstrata_types_Json;
let mut t_40: Tstd_Map_3e2222ea;
let mut t_41: Tstrata_types_Json;
let mut t_42: Tstd_Map_3e2222ea;
let mut t_43: Tstrata_types_Json;
let mut t_44: Tstd_Map_3e2222ea;
let mut r_49: Tstrata_types_Json;
let mut t_50: Tstd_Map_3e2222ea;
let mut r_54: Tstrata_types_Json;
let mut t_55: Tstd_Map_3e2222ea;
let mut r_58: Tstrata_types_Json;
let mut t_59: Tstd_Map_3e2222ea;
let mut t_60: Tstrata_types_Json;
let mut r_61: Arc<Vec<Tstrata_types_Json>>;
t_20 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_24 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_29 = k_std_map_empty_0cbb3f3c();
t_30 = t_14.f_0.f_0;
t_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_30)) };
t_32 = k_std_map_insert_a965dc39_u(t_28, t_29, __nm_tfde4253a55b7c4de(), t_31);
t_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_14.f_1)) };
t_34 = k_std_map_insert_a965dc39_u(t_27, t_32, __nm_t3f7e4ecaad55dada(), t_33);
t_35 = k_strata_kernel_editor_rules_shape_68a48684(t_14.f_2.clone());
t_36 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_35)) };
t_37 = k_std_map_insert_a965dc39_u(t_26, t_34, __nm_tfd54bc21bfb4e0e1(), t_36);
t_38 = k_strata_kernel_types_FieldType_name_f8696b0f(t_14.f_2);
t_39 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_38)) };
t_40 = k_std_map_insert_a965dc39_u(t_25, t_37, __nm_t266c69031958641c(), t_39);
t_41 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_14.f_3)) };
t_42 = k_std_map_insert_a965dc39_u(t_24, t_40, __nm_tbccf9675ddb4e96c(), t_41);
t_43 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_14.f_4)) };
t_44 = k_std_map_insert_a965dc39_u(t_23, t_42, __nm_ta60ad34fac54a77b(), t_43);
{ let __nm_s = t_14.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_49 = __nm_c7d9f479e4b67435e();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_45: Tstrata_types_Expr;
let mut t_46: u8;
let mut r_48: Tstrata_types_Json;
v_45 = __f0.clone();
t_46 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_45.clone(), v_1.clone());
if (t_46) != 0 {
let mut t_47: Arc<String>;
t_47 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_45);
r_48 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_47)) };
} else {
r_48 = __nm_c7d9f479e4b67435e();
}
r_49 = r_48;
}
_ => {
__nm_trap();
}
}
}
t_50 = k_std_map_insert_a965dc39_u(t_22, t_44, __nm_ta47c8abb316740f1(), r_49);
{ let __nm_s = t_14.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_54 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k028a44c7();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_51: Tstrata_types_Expr;
let mut t_52: u8;
let mut t_53: u8;
v_51 = __f0;
t_52 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_51, v_1);
t_53 = ((t_52) ^ (1u8));
r_54 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_53)) };
}
_ => {
__nm_trap();
}
}
}
t_55 = k_std_map_insert_a965dc39_u(t_21, t_50, __nm_t9ca61de1c78201ed(), r_54);
{ let __nm_s = t_14.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_256324a5::C0 => {
r_58 = __nm_c7d9f479e4b67435e();
}
__nm_Tstd_Option_256324a5::C1(__f0) => {
let mut v_56: Tstrata_types_Normalisation;
let mut r_57: Tstrata_types_Json;
v_56 = __f0;
{ let __nm_s = v_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Normalisation::C0 => {
r_57 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5c479e49();
}
__nm_Tstrata_types_Normalisation::C1 => {
r_57 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k3f92a82d();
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
t_59 = k_std_map_insert_a965dc39_u(t_20, t_55, __nm_t58fc7e9a57781487(), r_58);
t_60 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_59)) };
r_61 = { let mut __t = t_13; let __v = t_60; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
return r_61;
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_o2(mut t_90: Tstrata_types_ConstraintDef, mut t_89: Arc<Vec<Tstrata_types_Json>>) -> Arc<Vec<Tstrata_types_Json>> {
let mut t_95: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_96: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_97: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_98: Tstd_Map_3e2222ea;
let mut t_99: Arc<String>;
let mut t_100: Tstrata_types_Json;
let mut t_101: Tstd_Map_3e2222ea;
let mut t_102: Arc<String>;
let mut t_103: Tstrata_types_Json;
let mut t_104: Tstd_Map_3e2222ea;
let mut t_105: Tstrata_types_Json;
let mut t_106: Tstd_Map_3e2222ea;
let mut t_107: Tstrata_types_Json;
let mut r_108: Arc<Vec<Tstrata_types_Json>>;
t_95 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_96 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_97 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_98 = k_std_map_empty_0cbb3f3c();
t_99 = t_90.f_0.f_0;
t_100 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_99)) };
t_101 = k_std_map_insert_a965dc39_u(t_97, t_98, __nm_tfde4253a55b7c4de(), t_100);
t_102 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_90.f_1);
t_103 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_102)) };
t_104 = k_std_map_insert_a965dc39_u(t_96, t_101, __nm_t08bee14e38b0afe1(), t_103);
t_105 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_90.f_2)) };
t_106 = k_std_map_insert_a965dc39_u(t_95, t_104, __nm_tb1535ee18e138d45(), t_105);
t_107 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_106)) };
r_108 = { let mut __t = t_89; let __v = t_107; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
return r_108;
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_o3(mut t_115: Tstrata_types_WorkflowDef, mut x_122: Tstd_Option_ac72a09a, mut v_1: Tstd_Set_9f8c6afd, mut t_114: Arc<Vec<Tstrata_types_Json>>) -> Arc<Vec<Tstrata_types_Json>> {
let mut t_125: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_126: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_127: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_128: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_129: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_130: Tstd_Map_3e2222ea;
let mut t_131: Arc<String>;
let mut t_132: Tstrata_types_Json;
let mut t_133: Tstd_Map_3e2222ea;
let mut t_134: Arc<String>;
let mut t_135: Tstrata_types_Json;
let mut t_136: Tstd_Map_3e2222ea;
let mut t_137: Arc<Vec<Arc<String>>>;
let mut t_139: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_140: Arc<Vec<Tstrata_types_Json>>;
let mut t_141: u64;
let mut t_142: u64;
let mut t_144: Tstrata_types_Json;
let mut t_145: Tstd_Map_3e2222ea;
let mut r_147: Tstrata_types_Json;
let mut t_148: Tstd_Map_3e2222ea;
let mut t_149: Arc<Vec<Tstrata_types_Json>>;
let mut t_150: Arc<Vec<Tstrata_types_Json>>;
let mut t_152: u64;
let mut t_153: u64;
let mut t_197: Tstrata_types_Json;
let mut t_198: Tstd_Map_3e2222ea;
let mut t_199: Tstrata_types_Json;
let mut r_200: Arc<Vec<Tstrata_types_Json>>;
t_125 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_126 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_127 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_128 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_129 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_130 = k_std_map_empty_0cbb3f3c();
t_131 = t_115.f_0.f_0;
t_132 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_131)) };
t_133 = k_std_map_insert_a965dc39_u(t_129, t_130, __nm_tfde4253a55b7c4de(), t_132);
t_134 = t_115.f_2.f_0;
t_135 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_134)) };
t_136 = k_std_map_insert_a965dc39_u(t_128, t_133, __nm_t9314295f797c7411(), t_135);
t_137 = k_std_set_elements_d9bfcab4(t_115.f_3);
t_139 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_editor_rules_record_rules_3a8d1752_u_l_138(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_140 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_141 = 0u64;
t_142 = (t_137.len() as u64);
'l_L_143: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_141) >= (t_142)) as u8)) != 0 {
break 'l_L_143;
} else {
}
{ let __v = (&*(t_139.clone()))(t_137[__nm_ix(t_141)].clone()); __nm_push("strata.kernel.editor_rules.record_rules", &mut t_140, __v); }
t_141 = (t_141).wrapping_add(1u64);
}
t_144 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_140)) };
t_145 = k_std_map_insert_a965dc39_u(t_127, t_136, __nm_tc9f4472bf05871c6(), t_144);
{ let __nm_s = x_122.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_147 = __nm_c7d9f479e4b67435e();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_146: Arc<String>;
v_146 = __f0.clone();
r_147 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_146)) };
}
_ => {
__nm_trap();
}
}
}
t_148 = k_std_map_insert_a965dc39_u(t_126, t_145, __nm_t9025dcd4ce5da610(), r_147);
t_149 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10d6199e();
t_150 = t_149;
t_152 = 0u64;
t_153 = (t_115.f_4.len() as u64);
'l_L_154: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
let mut t_151: Tstrata_types_WorkflowTransition;
let mut r_156: u8;
let mut r_196: Arc<Vec<Tstrata_types_Json>>;
if ((((t_152) >= (t_153)) as u8)) != 0 {
break 'l_L_154;
} else {
}
t_151 = t_115.f_4[__nm_ix(t_152)].clone();
{ let __nm_s = x_122.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_156 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_155: Arc<String>;
v_155 = __f0.clone();
r_156 = __nm_seq(&*{t_151.f_1.clone()}, &*{v_155});
}
_ => {
__nm_trap();
}
}
}
if (r_156) != 0 {
let mut t_157: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_158: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_159: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_160: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_161: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_162: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_163: Tstd_Map_3e2222ea;
let mut t_164: Tstrata_types_Json;
let mut t_165: Tstd_Map_3e2222ea;
let mut t_166: Tstrata_types_Json;
let mut t_167: Tstd_Map_3e2222ea;
let mut t_168: Tstrata_types_Json;
let mut t_169: Tstd_Map_3e2222ea;
let mut r_174: Tstrata_types_Json;
let mut t_175: Tstd_Map_3e2222ea;
let mut r_179: Tstrata_types_Json;
let mut t_180: Tstd_Map_3e2222ea;
let mut t_184: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>;
let mut t_185: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_186: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_188: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>;
let mut t_189: Arc<Vec<Tstrata_types_Json>>;
let mut t_190: u64;
let mut t_191: u64;
let mut t_193: Tstrata_types_Json;
let mut t_194: Tstd_Map_3e2222ea;
let mut t_195: Tstrata_types_Json;
t_157 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_158 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_159 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_160 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_161 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_162 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_163 = k_std_map_empty_0cbb3f3c();
t_164 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_151.f_0)) };
t_165 = k_std_map_insert_a965dc39_u(t_162, t_163, __nm_tb3567205c278791d(), t_164);
t_166 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_151.f_1)) };
t_167 = k_std_map_insert_a965dc39_u(t_161, t_165, __nm_taa69f3192b956b46(), t_166);
t_168 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_151.f_2)) };
t_169 = k_std_map_insert_a965dc39_u(t_160, t_167, __nm_tda228ee5dc576ee3(), t_168);
{ let __nm_s = t_151.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_174 = __nm_c7d9f479e4b67435e();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_170: Tstrata_types_Expr;
let mut t_171: u8;
let mut r_173: Tstrata_types_Json;
v_170 = __f0.clone();
t_171 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_170.clone(), v_1.clone());
if (t_171) != 0 {
let mut t_172: Arc<String>;
t_172 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_170);
r_173 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_172)) };
} else {
r_173 = __nm_c7d9f479e4b67435e();
}
r_174 = r_173;
}
_ => {
__nm_trap();
}
}
}
t_175 = k_std_map_insert_a965dc39_u(t_159, t_169, __nm_t2e74f616d93a1ef3(), r_174);
{ let __nm_s = t_151.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_179 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k028a44c7();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_176: Tstrata_types_Expr;
let mut t_177: u8;
let mut t_178: u8;
v_176 = __f0;
t_177 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_176, v_1.clone());
t_178 = ((t_177) ^ (1u8));
r_179 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_178)) };
}
_ => {
__nm_trap();
}
}
}
t_180 = k_std_map_insert_a965dc39_u(t_158, t_175, __nm_te11f0e96b6d93957(), r_179);
t_184 = { let __c0 = v_1.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_record_rules_3a8d1752_u_l_181(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_185 = k_std_map_keys_3954ef05(t_151.f_4);
t_186 = k_std_array_filter_39d6e810_u(t_184, t_185);
t_188 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_editor_rules_record_rules_3a8d1752_u_l_187(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_189 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_190 = 0u64;
t_191 = (t_186.len() as u64);
'l_L_192: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_190) >= (t_191)) as u8)) != 0 {
break 'l_L_192;
} else {
}
{ let __v = (&*(t_188.clone()))(t_186[__nm_ix(t_190)].clone()); __nm_push("strata.kernel.editor_rules.record_rules", &mut t_189, __v); }
t_190 = (t_190).wrapping_add(1u64);
}
t_193 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_189)) };
t_194 = k_std_map_insert_a965dc39_u(t_157, t_180, __nm_t5244b624b4c4bab2(), t_193);
t_195 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_194)) };
r_196 = { let mut __t = t_150; let __v = t_195; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
} else {
r_196 = t_150;
}
t_150 = r_196;
t_152 = (t_152).wrapping_add(1u64);
}
t_197 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_150)) };
t_198 = k_std_map_insert_a965dc39_u(t_125, t_148, __nm_tb3a16a0627226fb4(), t_197);
t_199 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_198)) };
r_200 = { let mut __t = t_114; let __v = t_199; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
return r_200;
}

pub fn k_strata_kernel_editor_rules_sendable_de5bc143_u(mut a0: Tstrata_types_Expr, mut a1: Tstd_Set_9f8c6afd) -> u8 {
let mut t_0: Tstd_Set_284063f7;
let mut x_1: Tstd_Tuple2_a8262514;
let mut t_29: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_30: Arc<Vec<Arc<String>>>;
let mut t_31: u8;
t_0 = k_std_set_empty_f00da84b();
x_1 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(a0, t_0);
t_29 = { let __c0 = a1; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_editor_rules_sendable_de5bc143_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_30 = k_std_set_elements_d9bfcab4(x_1.f_1);
t_31 = k_std_array_all_bb915751_u(t_29, t_30);
return ((x_1.f_0) & (t_31));
}

pub fn k_strata_kernel_editor_rules_sendable_de5bc143_u_l_13(mut a0: u32) -> u8 {
let mut t_14: u8;
let mut r_19: u8;
t_14 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_14) != 0 {
r_19 = 1u8;
} else {
let mut t_15: u8;
let mut r_18: u8;
t_15 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_15) != 0 {
r_18 = 1u8;
} else {
let mut t_16: Big;
let mut t_17: Big;
t_16 = k_std_char_code_b1b749bb(a0);
t_17 = Big::S(95i64);
r_18 = __nm_beq(t_16, t_17);
}
r_19 = r_18;
}
return r_19;
}

pub fn k_strata_kernel_editor_rules_sendable_de5bc143_u_l_2(mut cp_25: Tstd_Set_9f8c6afd, mut a0: Arc<String>) -> u8 {
let mut t_3: u8;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_23: u8;
let mut t_24: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_26: Tstrata_types_FieldId;
let mut t_27: u8;
let mut t_28: u8;
t_3 = k_std_str_starts_with_27c40306_u(a0.clone(), __nm_t4a083b85c2f932cb());
t_4 = Big::S(64i64);
t_5 = k_std_str_char_len_96e96389(a0.clone());
t_6 = __nm_blt(t_4, t_5);
if (t_6) != 0 {
r_23 = 0u8;
} else {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: u8;
let mut r_22: u8;
t_7 = k_std_str_char_len_96e96389(a0.clone());
t_8 = Big::S(1i64);
t_9 = __nm_blt(t_7, t_8);
if (t_9) != 0 {
r_22 = 0u8;
} else {
let mut t_10: Big;
let mut t_11: u32;
let mut t_12: u8;
let mut r_21: u8;
t_10 = Big::S(0i64);
t_11 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_10);
t_12 = k_std_char_is_ascii_lower_bf9a6c9e(t_11);
if (t_12) != 0 {
let mut t_20: Arc<dyn Fn(u32) -> u8>;
t_20 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_editor_rules_sendable_de5bc143_u_l_13(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_21 = k_std_str_all_chars_2cab6ee1_u(a0.clone(), t_20);
} else {
r_21 = 0u8;
}
r_22 = r_21;
}
r_23 = r_22;
}
t_24 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_26 = Tstrata_types_FieldId { f_0: a0 };
t_27 = k_std_set_has_f402d93c_u(t_24, cp_25, t_26);
t_28 = ((r_23) & (t_27));
return ((t_3) | (t_28));
}

pub fn k_strata_kernel_editor_rules_shape_68a48684(mut a0: Tstrata_types_FieldType) -> Arc<String> {
let mut r_6: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
r_6 = __nm_t9dc9fd89e92834aa();
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = __nm_t370f94ec1a1f27dc();
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = __nm_t516a6579558651cb();
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
r_6 = __nm_t9e6ccf2bd40ccd73();
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
r_6 = __nm_td0d85b739f0d7558();
}
_ => {
r_6 = __nm_t72e17821cf34695f();
}
}
}
return r_6;
}

struct __nm_Ks {
__nm_c053eefea213274eb: std::cell::RefCell<Option<Tstrata_types_Value>>,
__nm_c2d787708c2e99423: std::cell::RefCell<Option<Tstd_Option_035f9051>>,
__nm_c4522b681b80dd971: std::cell::RefCell<Option<Tstd_Option_3ee93bd4>>,
__nm_c7d9f479e4b67435e: std::cell::RefCell<Option<Tstrata_types_Json>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_t03fc49745f60d1d2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t08bee14e38b0afe1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t10149e258c6bf065: std::cell::RefCell<Option<Arc<String>>>,
__nm_t266c69031958641c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2e74f616d93a1ef3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t34dc1baeaaa6c139: std::cell::RefCell<Option<Arc<String>>>,
__nm_t370f94ec1a1f27dc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3b2a0804af2edf77: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3f7e4ecaad55dada: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4a083b85c2f932cb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4fedd35a5b9918c4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t516a6579558651cb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5244b624b4c4bab2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t58fc7e9a57781487: std::cell::RefCell<Option<Arc<String>>>,
__nm_t691c4287806602f5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t72e17821cf34695f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9025dcd4ce5da610: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9314295f797c7411: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9ca61de1c78201ed: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9dc9fd89e92834aa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9e6ccf2bd40ccd73: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta47c8abb316740f1: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta60ad34fac54a77b: std::cell::RefCell<Option<Arc<String>>>,
__nm_taa69f3192b956b46: std::cell::RefCell<Option<Arc<String>>>,
__nm_tac0ad34c51c30e28: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb1535ee18e138d45: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb3567205c278791d: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb3a16a0627226fb4: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb76ab85461c70eb3: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbccf9675ddb4e96c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc9f4472bf05871c6: std::cell::RefCell<Option<Arc<String>>>,
__nm_tca02761da15ff6e9: std::cell::RefCell<Option<Arc<String>>>,
__nm_td0d85b739f0d7558: std::cell::RefCell<Option<Arc<String>>>,
__nm_td8b9c954427ca3dd: std::cell::RefCell<Option<Arc<String>>>,
__nm_tda228ee5dc576ee3: std::cell::RefCell<Option<Arc<String>>>,
__nm_te11f0e96b6d93957: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfb57c70901b14bad: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfd54bc21bfb4e0e1: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfde4253a55b7c4de: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_editor_rules_record_rules_3a8d1752_k0604a3a8: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_editor_rules_record_rules_3a8d1752_k18fe57aa: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_editor_rules_record_rules_3a8d1752_kc643f265: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Json>>>>,
k_strata_kernel_editor_rules_record_rules_3a8d1752_kc6a9ce6d: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k028a44c7: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10d6199e: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Json>>>>,
k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k3f92a82d: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5c479e49: std::cell::RefCell<Option<Tstrata_types_Json>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c053eefea213274eb: std::cell::RefCell::new(None), __nm_c2d787708c2e99423: std::cell::RefCell::new(None), __nm_c4522b681b80dd971: std::cell::RefCell::new(None), __nm_c7d9f479e4b67435e: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_t03fc49745f60d1d2: std::cell::RefCell::new(None), __nm_t08bee14e38b0afe1: std::cell::RefCell::new(None), __nm_t10149e258c6bf065: std::cell::RefCell::new(None), __nm_t266c69031958641c: std::cell::RefCell::new(None), __nm_t2e74f616d93a1ef3: std::cell::RefCell::new(None), __nm_t34dc1baeaaa6c139: std::cell::RefCell::new(None), __nm_t370f94ec1a1f27dc: std::cell::RefCell::new(None), __nm_t3b2a0804af2edf77: std::cell::RefCell::new(None), __nm_t3f7e4ecaad55dada: std::cell::RefCell::new(None), __nm_t4a083b85c2f932cb: std::cell::RefCell::new(None), __nm_t4fedd35a5b9918c4: std::cell::RefCell::new(None), __nm_t516a6579558651cb: std::cell::RefCell::new(None), __nm_t5244b624b4c4bab2: std::cell::RefCell::new(None), __nm_t58fc7e9a57781487: std::cell::RefCell::new(None), __nm_t691c4287806602f5: std::cell::RefCell::new(None), __nm_t72e17821cf34695f: std::cell::RefCell::new(None), __nm_t9025dcd4ce5da610: std::cell::RefCell::new(None), __nm_t9314295f797c7411: std::cell::RefCell::new(None), __nm_t9ca61de1c78201ed: std::cell::RefCell::new(None), __nm_t9dc9fd89e92834aa: std::cell::RefCell::new(None), __nm_t9e6ccf2bd40ccd73: std::cell::RefCell::new(None), __nm_ta47c8abb316740f1: std::cell::RefCell::new(None), __nm_ta60ad34fac54a77b: std::cell::RefCell::new(None), __nm_taa69f3192b956b46: std::cell::RefCell::new(None), __nm_tac0ad34c51c30e28: std::cell::RefCell::new(None), __nm_tb1535ee18e138d45: std::cell::RefCell::new(None), __nm_tb3567205c278791d: std::cell::RefCell::new(None), __nm_tb3a16a0627226fb4: std::cell::RefCell::new(None), __nm_tb76ab85461c70eb3: std::cell::RefCell::new(None), __nm_tbccf9675ddb4e96c: std::cell::RefCell::new(None), __nm_tc9f4472bf05871c6: std::cell::RefCell::new(None), __nm_tca02761da15ff6e9: std::cell::RefCell::new(None), __nm_td0d85b739f0d7558: std::cell::RefCell::new(None), __nm_td8b9c954427ca3dd: std::cell::RefCell::new(None), __nm_tda228ee5dc576ee3: std::cell::RefCell::new(None), __nm_te11f0e96b6d93957: std::cell::RefCell::new(None), __nm_tfb57c70901b14bad: std::cell::RefCell::new(None), __nm_tfd54bc21bfb4e0e1: std::cell::RefCell::new(None), __nm_tfde4253a55b7c4de: std::cell::RefCell::new(None), k_strata_kernel_editor_rules_record_rules_3a8d1752_k0604a3a8: std::cell::RefCell::new(None), k_strata_kernel_editor_rules_record_rules_3a8d1752_k18fe57aa: std::cell::RefCell::new(None), k_strata_kernel_editor_rules_record_rules_3a8d1752_kc643f265: std::cell::RefCell::new(None), k_strata_kernel_editor_rules_record_rules_3a8d1752_kc6a9ce6d: std::cell::RefCell::new(None), k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k028a44c7: std::cell::RefCell::new(None), k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10d6199e: std::cell::RefCell::new(None), k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k3f92a82d: std::cell::RefCell::new(None), k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5c479e49: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c053eefea213274eb() -> Tstrata_types_Value { __NM_KS.with(|k| __nm_kget(&k.__nm_c053eefea213274eb, || Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }
#[inline]
fn __nm_c2d787708c2e99423() -> Tstd_Option_035f9051 { __NM_KS.with(|k| __nm_kget(&k.__nm_c2d787708c2e99423, || Tstd_Option_035f9051 { v: Arc::new(__nm_Tstd_Option_035f9051::C0) })) }
#[inline]
fn __nm_c4522b681b80dd971() -> Tstd_Option_3ee93bd4 { __NM_KS.with(|k| __nm_kget(&k.__nm_c4522b681b80dd971, || Tstd_Option_3ee93bd4 { v: Arc::new(__nm_Tstd_Option_3ee93bd4::C0) })) }
#[inline]
fn __nm_c7d9f479e4b67435e() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.__nm_c7d9f479e4b67435e, || Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_t03fc49745f60d1d2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t03fc49745f60d1d2, || Arc::new(String::from("workflows")))) }
#[inline]
fn __nm_t08bee14e38b0afe1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t08bee14e38b0afe1, || Arc::new(String::from("rule")))) }
#[inline]
fn __nm_t10149e258c6bf065() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t10149e258c6bf065, || Arc::new(String::from("nfc")))) }
#[inline]
fn __nm_t266c69031958641c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t266c69031958641c, || Arc::new(String::from("type_name")))) }
#[inline]
fn __nm_t2e74f616d93a1ef3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2e74f616d93a1ef3, || Arc::new(String::from("guard")))) }
#[inline]
fn __nm_t34dc1baeaaa6c139() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t34dc1baeaaa6c139, || Arc::new(String::from("emoji")))) }
#[inline]
fn __nm_t370f94ec1a1f27dc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t370f94ec1a1f27dc, || Arc::new(String::from("bool")))) }
#[inline]
fn __nm_t3b2a0804af2edf77() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3b2a0804af2edf77, || Arc::new(String::from("unique_bytes")))) }
#[inline]
fn __nm_t3f7e4ecaad55dada() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3f7e4ecaad55dada, || Arc::new(String::from("label")))) }
#[inline]
fn __nm_t4a083b85c2f932cb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4a083b85c2f932cb, || Arc::new(String::from("$")))) }
#[inline]
fn __nm_t4fedd35a5b9918c4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4fedd35a5b9918c4, || Arc::new(String::from("object")))) }
#[inline]
fn __nm_t516a6579558651cb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t516a6579558651cb, || Arc::new(String::from("time")))) }
#[inline]
fn __nm_t5244b624b4c4bab2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5244b624b4c4bab2, || Arc::new(String::from("sets")))) }
#[inline]
fn __nm_t58fc7e9a57781487() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t58fc7e9a57781487, || Arc::new(String::from("normalise")))) }
#[inline]
fn __nm_t691c4287806602f5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t691c4287806602f5, || Arc::new(String::from("limits")))) }
#[inline]
fn __nm_t72e17821cf34695f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t72e17821cf34695f, || Arc::new(String::from("str")))) }
#[inline]
fn __nm_t9025dcd4ce5da610() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9025dcd4ce5da610, || Arc::new(String::from("state")))) }
#[inline]
fn __nm_t9314295f797c7411() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9314295f797c7411, || Arc::new(String::from("field")))) }
#[inline]
fn __nm_t9ca61de1c78201ed() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9ca61de1c78201ed, || Arc::new(String::from("default_server_decides")))) }
#[inline]
fn __nm_t9dc9fd89e92834aa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9dc9fd89e92834aa, || Arc::new(String::from("int")))) }
#[inline]
fn __nm_t9e6ccf2bd40ccd73() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9e6ccf2bd40ccd73, || Arc::new(String::from("ref")))) }
#[inline]
fn __nm_ta47c8abb316740f1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta47c8abb316740f1, || Arc::new(String::from("default")))) }
#[inline]
fn __nm_ta60ad34fac54a77b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta60ad34fac54a77b, || Arc::new(String::from("unique")))) }
#[inline]
fn __nm_taa69f3192b956b46() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_taa69f3192b956b46, || Arc::new(String::from("from")))) }
#[inline]
fn __nm_tac0ad34c51c30e28() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tac0ad34c51c30e28, || Arc::new(String::from("list_items")))) }
#[inline]
fn __nm_tb1535ee18e138d45() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb1535ee18e138d45, || Arc::new(String::from("message")))) }
#[inline]
fn __nm_tb3567205c278791d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb3567205c278791d, || Arc::new(String::from("name")))) }
#[inline]
fn __nm_tb3a16a0627226fb4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb3a16a0627226fb4, || Arc::new(String::from("transitions")))) }
#[inline]
fn __nm_tb76ab85461c70eb3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb76ab85461c70eb3, || Arc::new(String::from("constraints")))) }
#[inline]
fn __nm_tbccf9675ddb4e96c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbccf9675ddb4e96c, || Arc::new(String::from("required")))) }
#[inline]
fn __nm_tc9f4472bf05871c6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc9f4472bf05871c6, || Arc::new(String::from("initial")))) }
#[inline]
fn __nm_tca02761da15ff6e9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tca02761da15ff6e9, || Arc::new(String::from("record_bytes")))) }
#[inline]
fn __nm_td0d85b739f0d7558() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td0d85b739f0d7558, || Arc::new(String::from("list")))) }
#[inline]
fn __nm_td8b9c954427ca3dd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td8b9c954427ca3dd, || Arc::new(String::from("string_bytes")))) }
#[inline]
fn __nm_tda228ee5dc576ee3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tda228ee5dc576ee3, || Arc::new(String::from("to")))) }
#[inline]
fn __nm_te11f0e96b6d93957() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te11f0e96b6d93957, || Arc::new(String::from("server_decides")))) }
#[inline]
fn __nm_tfb57c70901b14bad() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfb57c70901b14bad, || Arc::new(String::from("fields")))) }
#[inline]
fn __nm_tfd54bc21bfb4e0e1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfd54bc21bfb4e0e1, || Arc::new(String::from("type")))) }
#[inline]
fn __nm_tfde4253a55b7c4de() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfde4253a55b7c4de, || Arc::new(String::from("id")))) }

