#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_char_cyc_2::*;
use nmk_std_char_cyc_3::*;
use nmk_std_char_cyc_4::*;
use nmk_std_char_cyc_5::*;
use nmk_std_char_cyc_6::*;
use nmk_std_char_cyc_7::*;
use nmk_std_char_cyc_8::*;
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
use nmk_strata_kernel_agents_cyc_5::*;
use nmk_strata_kernel_agents_cyc_6::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>>> { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>>>>) };
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_0(mut cp_77: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>>> {
return { let __c0 = cp_77; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>> { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>>>) };
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_1(mut cp_75: Tstrata_kernel_rules_Lookup, mut cp_76: Tstrata_types_Principal, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>> {
return { let __c0 = cp_75; let __c1 = cp_76; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeDef| -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051> { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>>) };
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_18(mut cp_19: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_20: u8 = 0u8;
t_20 = (&*(cp_19))(a0);
return ((t_20) ^ (1u8));
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_2(mut cp_72: Tstrata_kernel_rules_Lookup, mut cp_73: Tstrata_types_Principal, mut cp_74: Tstrata_types_Timestamp, mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051> {
return { let __c0 = a0; let __c1 = cp_72; let __c2 = cp_73; let __c3 = cp_74; (Arc::new(move |_a0: Tstd_Option_f8e46209| -> Tstd_Option_035f9051 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>) };
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_3(mut cp_4: Tstrata_types_ObjectTypeDef, mut cp_51: Tstrata_kernel_rules_Lookup, mut cp_53: Tstrata_types_Principal, mut cp_55: Tstrata_types_Timestamp, mut a0: Tstd_Option_f8e46209) -> Tstd_Option_035f9051 {
let mut x_14: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_15: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_16: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_21: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_22: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_23: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut v_24: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_25: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_27: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_28: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_29: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_33: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_35: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_36: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_37: u8 = 0u8;
let mut t_38: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_39: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_40: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_41: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_42: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_43: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_44: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_46: u64 = 0u64;
let mut t_47: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_48: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_49: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_50: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_52: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_54: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_56: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut v_57: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_58: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_66: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_67: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_68: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut v_69: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_70: Tstd_Option_035f9051 = Tstd_Option_035f9051::__nm_zero();
let mut r_71: Tstd_Option_035f9051 = Tstd_Option_035f9051::__nm_zero();
x_14 = { let __c0 = cp_4.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_5(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_15 = cp_4.f_2.clone();
x_16 = k_std_map_keys_76c50f89(t_15);
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_17 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_21 = { let __c0 = x_14; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_18(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_22 = k_std_array_filter_39d6e810_u(t_21, x_16);
t_23 = k_std_set_of_array_9490bc44_u(t_17, t_22);
r_71 = Tstd_Option_035f9051 { v: Arc::new(__nm_Tstd_Option_035f9051::C1(t_23)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_24 = __f0.clone();
t_25 = cp_4.f_2.clone();
t_26 = k_std_map_values_e3472a93(t_25);
t_27 = v_24.f_6.clone();
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.editor_rules.readable_fields");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_26[__nm_ix(t_30)].clone();
t_33 = t_29.f_6.clone();
{ let __nm_s = t_33;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_42 = t_28;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_34 = __f0.clone();
t_35 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_36 = t_29.f_0.clone();
t_37 = k_std_map_has_2134c802_u(t_35, t_28.clone(), t_36);
if (t_37) != 0 {
r_41 = t_28;
} else {
t_38 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_39 = t_29.f_0.clone();
t_40 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_41 = k_std_map_insert_a112722b_u(t_38, t_28, t_39, t_40);
}
r_42 = r_41;
}
_ => {
__nm_trap();
}
}
}
t_28 = r_42;
t_30 = (t_30).wrapping_add(1u64);
}
x_43 = t_28;
t_44 = v_24.f_0.clone();
t_45 = v_24.f_1.clone();
t_46 = v_24.f_2.clone();
t_47 = v_24.f_3.clone();
t_48 = v_24.f_4.clone();
t_49 = v_24.f_5.clone();
x_50 = Tstrata_types_Record { f_0: t_44, f_1: t_45, f_2: t_46, f_3: t_47, f_4: t_48, f_5: t_49, f_6: x_43 };
t_52 = cp_51.f_0.clone();
x_54 = k_strata_kernel_rules_roles_of_b70b3808_u(t_52, cp_53.clone());
x_56 = k_strata_kernel_read_redact_690b229f_u(cp_51, cp_53, x_54, cp_55, x_50);
{ let __nm_s = x_56;
match &*__nm_s.v {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
v_57 = __f0.clone();
t_58 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_66 = { let __c0 = x_14; let __c1 = v_57.f_6.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_59(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_67 = k_std_array_filter_39d6e810_u(t_66, x_16);
t_68 = k_std_set_of_array_9490bc44_u(t_58, t_67);
r_70 = Tstd_Option_035f9051 { v: Arc::new(__nm_Tstd_Option_035f9051::C1(t_68)) };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_69 = __f0.clone();
r_70 = Tstd_Option_035f9051 { v: Arc::new(__nm_Tstd_Option_035f9051::C0) };
}
_ => {
__nm_trap();
}
}
}
r_71 = r_70;
}
_ => {
__nm_trap();
}
}
}
return r_71;
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_5(mut cp_7: Tstd_Map_32c06dab, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_8: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_10: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_12: u8 = 0u8;
let mut r_13: u8 = 0u8;
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_8 = k_std_map_get_57f6cd71_u(t_6, cp_7, a0);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_13 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_9 = __f0.clone();
t_10 = v_9.f_6.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_12 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_11 = __f0.clone();
r_12 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_13 = r_12;
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_59(mut cp_60: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>, mut cp_64: Tstd_Map_53439446, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_61: u8 = 0u8;
let mut t_62: u8 = 0u8;
let mut t_63: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_65: u8 = 0u8;
t_61 = (&*(cp_60))(a0.clone());
t_62 = ((t_61) ^ (1u8));
t_63 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_65 = k_std_map_has_2134c802_u(t_63, cp_64, a0);
return ((t_62) | (t_65));
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_ObjectTypeDef, mut a4: Tstd_Option_f8e46209) -> Tstd_Option_035f9051 {
let mut x_9: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_10: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_11: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_16: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_17: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_18: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut v_19: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_20: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_21: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_22: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_23: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_24: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_28: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_29: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_30: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_31: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_32: u8 = 0u8;
let mut t_33: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_34: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_35: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_36: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_37: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_38: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_39: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_41: u64 = 0u64;
let mut t_42: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_43: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_44: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_45: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_46: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_47: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_48: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut v_49: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_50: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_58: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_59: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_60: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut v_61: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_62: Tstd_Option_035f9051 = Tstd_Option_035f9051::__nm_zero();
let mut r_63: Tstd_Option_035f9051 = Tstd_Option_035f9051::__nm_zero();
x_9 = { let __c0 = a3.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_10 = a3.f_2.clone();
x_11 = k_std_map_keys_76c50f89(t_10);
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_12 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_16 = { let __c0 = x_9; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_l_13(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_17 = k_std_array_filter_39d6e810_u(t_16, x_11);
t_18 = k_std_set_of_array_9490bc44_u(t_12, t_17);
r_63 = Tstd_Option_035f9051 { v: Arc::new(__nm_Tstd_Option_035f9051::C1(t_18)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_19 = __f0.clone();
t_20 = a3.f_2.clone();
t_21 = k_std_map_values_e3472a93(t_20);
t_22 = v_19.f_6.clone();
t_23 = t_22;
t_25 = 0u64;
t_26 = (t_21.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.editor_rules.readable_fields");
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = t_21[__nm_ix(t_25)].clone();
t_28 = t_24.f_6.clone();
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_37 = t_23;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_29 = __f0.clone();
t_30 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_31 = t_24.f_0.clone();
t_32 = k_std_map_has_2134c802_u(t_30, t_23.clone(), t_31);
if (t_32) != 0 {
r_36 = t_23;
} else {
t_33 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_34 = t_24.f_0.clone();
t_35 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_36 = k_std_map_insert_a112722b_u(t_33, t_23, t_34, t_35);
}
r_37 = r_36;
}
_ => {
__nm_trap();
}
}
}
t_23 = r_37;
t_25 = (t_25).wrapping_add(1u64);
}
x_38 = t_23;
t_39 = v_19.f_0.clone();
t_40 = v_19.f_1.clone();
t_41 = v_19.f_2.clone();
t_42 = v_19.f_3.clone();
t_43 = v_19.f_4.clone();
t_44 = v_19.f_5.clone();
x_45 = Tstrata_types_Record { f_0: t_39, f_1: t_40, f_2: t_41, f_3: t_42, f_4: t_43, f_5: t_44, f_6: x_38 };
t_46 = a0.f_0.clone();
x_47 = k_strata_kernel_rules_roles_of_b70b3808_u(t_46, a1.clone());
x_48 = k_strata_kernel_read_redact_690b229f_u(a0, a1, x_47, a2, x_45);
{ let __nm_s = x_48;
match &*__nm_s.v {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
v_49 = __f0.clone();
t_50 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_58 = { let __c0 = x_9; let __c1 = v_49.f_6.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_l_51(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_59 = k_std_array_filter_39d6e810_u(t_58, x_11);
t_60 = k_std_set_of_array_9490bc44_u(t_50, t_59);
r_62 = Tstd_Option_035f9051 { v: Arc::new(__nm_Tstd_Option_035f9051::C1(t_60)) };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_61 = __f0.clone();
r_62 = Tstd_Option_035f9051 { v: Arc::new(__nm_Tstd_Option_035f9051::C0) };
}
_ => {
__nm_trap();
}
}
}
r_63 = r_62;
}
_ => {
__nm_trap();
}
}
}
return r_63;
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_l_0(mut cp_2: Tstd_Map_32c06dab, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_1: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_5: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_6: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
t_1 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_57f6cd71_u(t_1, cp_2, a0);
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_8 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_4 = __f0.clone();
t_5 = v_4.f_6.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_7 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_6 = __f0.clone();
r_7 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_8 = r_7;
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_l_13(mut cp_14: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_15: u8 = 0u8;
t_15 = (&*(cp_14))(a0);
return ((t_15) ^ (1u8));
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_l_51(mut cp_52: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>, mut cp_56: Tstd_Map_53439446, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut t_55: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_57: u8 = 0u8;
t_53 = (&*(cp_52))(a0.clone());
t_54 = ((t_53) ^ (1u8));
t_55 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_57 = k_std_map_has_2134c802_u(t_55, cp_56, a0);
return ((t_54) | (t_57));
}

pub fn k_strata_kernel_editor_rules_reads_bb6be6ee_u(mut a0: Tstrata_types_Expr, mut a1: Tstd_Set_284063f7) -> Tstd_Tuple2_a8262514 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_5: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_11: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_12: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_13: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: u8 = 0u8;
let mut t_19: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_20: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_21: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_22: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_23: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_28: u8 = 0u8;
let mut t_29: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_30: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_31: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_34: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_35: u8 = 0u8;
let mut t_36: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_37: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_38: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_41: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_42: u8 = 0u8;
let mut t_43: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_44: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_45: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_51: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_52: u8 = 0u8;
let mut t_53: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_54: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_55: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_58: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_59: u8 = 0u8;
let mut t_60: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_61: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_62: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_70: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_71: u8 = 0u8;
let mut t_72: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_73: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_74: u8 = 0u8;
let mut t_75: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_76: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_77: u8 = 0u8;
let mut t_78: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_79: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_80: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_81: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_82: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_83: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_84: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_87: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_88: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_89: u8 = 0u8;
let mut t_90: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_91: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_92: u8 = 0u8;
let mut t_93: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_94: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_95: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_96: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_97: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_98: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_101: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_102: u8 = 0u8;
let mut t_103: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_104: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_105: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_108: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_109: u8 = 0u8;
let mut t_110: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_111: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_112: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_113: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_114: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_115: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_116: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_117: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_118: u8 = 0u8;
let mut t_119: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_120: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_121: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_123: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut tcp_a1: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.editor_rules.reads");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_123 = Tstd_Tuple2_a8262514 { f_0: 1u8, f_1: a1 };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = k_std_set_insert_9d1a40e7_u(t_3, a1, v_2);
r_123 = Tstd_Tuple2_a8262514 { f_0: 1u8, f_1: t_4 };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
v_7 = __f2.clone();
r_123 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: a1 };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_8 = __f0.clone();
r_123 = Tstd_Tuple2_a8262514 { f_0: 1u8, f_1: a1 };
}
__nm_Tstrata_types_Expr::C4 => {
r_123 = Tstd_Tuple2_a8262514 { f_0: 1u8, f_1: a1 };
}
__nm_Tstrata_types_Expr::C5 => {
r_123 = Tstd_Tuple2_a8262514 { f_0: 1u8, f_1: a1 };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_9 = __f0.clone();
r_123 = Tstd_Tuple2_a8262514 { f_0: 1u8, f_1: a1 };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_10 = __f0.clone();
tcp_a0 = v_10;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_11 = __f0.clone();
t_12 = Tstd_Tuple2_a8262514 { f_0: 1u8, f_1: a1 };
t_13 = t_12;
t_15 = 0u64;
t_16 = (v_11.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.editor_rules.reads");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = v_11[__nm_ix(t_15)].clone();
t_18 = t_13.f_0.clone();
if (t_18) != 0 {
t_19 = t_13.f_1.clone();
r_20 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(t_14, t_19);
} else {
r_20 = t_13;
}
t_13 = r_20;
t_15 = (t_15).wrapping_add(1u64);
}
r_123 = t_13;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_21 = __f0.clone();
t_22 = Tstd_Tuple2_a8262514 { f_0: 1u8, f_1: a1 };
t_23 = t_22;
t_25 = 0u64;
t_26 = (v_21.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.editor_rules.reads");
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = v_21[__nm_ix(t_25)].clone();
t_28 = t_23.f_0.clone();
if (t_28) != 0 {
t_29 = t_23.f_1.clone();
r_30 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(t_24, t_29);
} else {
r_30 = t_23;
}
t_23 = r_30;
t_25 = (t_25).wrapping_add(1u64);
}
r_123 = t_23;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
v_33 = __f2.clone();
t_34 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_32, a1);
t_35 = t_34.f_0.clone();
if (t_35) != 0 {
t_36 = t_34.f_1.clone();
tcp_a0 = v_33;
tcp_a1 = t_36;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
t_37 = t_34.f_1.clone();
r_38 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_37 };
}
r_123 = r_38;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
t_41 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_39, a1);
t_42 = t_41.f_0.clone();
if (t_42) != 0 {
t_43 = t_41.f_1.clone();
tcp_a0 = v_40;
tcp_a1 = t_43;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
t_44 = t_41.f_1.clone();
r_45 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_44 };
}
r_123 = r_45;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_46 = __f0.clone();
tcp_a0 = v_46;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_47 = __f0.clone();
tcp_a0 = v_47;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_48 = __f0.clone();
tcp_a0 = v_48;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
t_51 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_49, a1);
t_52 = t_51.f_0.clone();
if (t_52) != 0 {
t_53 = t_51.f_1.clone();
tcp_a0 = v_50;
tcp_a1 = t_53;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
t_54 = t_51.f_1.clone();
r_55 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_54 };
}
r_123 = r_55;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
t_58 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_56, a1);
t_59 = t_58.f_0.clone();
if (t_59) != 0 {
t_60 = t_58.f_1.clone();
tcp_a0 = v_57;
tcp_a1 = t_60;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
t_61 = t_58.f_1.clone();
r_62 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_61 };
}
r_123 = r_62;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_63 = __f0.clone();
tcp_a0 = v_63;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_64 = __f0.clone();
tcp_a0 = v_64;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_65 = __f0.clone();
tcp_a0 = v_65;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_66 = __f0.clone();
v_67 = __f1.clone();
v_68 = __f2.clone();
v_69 = __f3.clone();
t_70 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_66, a1);
t_71 = t_70.f_0.clone();
if (t_71) != 0 {
t_72 = t_70.f_1.clone();
t_73 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_67, t_72);
t_74 = t_73.f_0.clone();
if (t_74) != 0 {
t_75 = t_73.f_1.clone();
t_76 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_68, t_75);
t_77 = t_76.f_0.clone();
if (t_77) != 0 {
t_78 = t_76.f_1.clone();
tcp_a0 = v_69;
tcp_a1 = t_78;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
t_79 = t_76.f_1.clone();
r_80 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_79 };
}
r_82 = r_80;
} else {
t_81 = t_73.f_1.clone();
r_82 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_81 };
}
r_84 = r_82;
} else {
t_83 = t_70.f_1.clone();
r_84 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_83 };
}
r_123 = r_84;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
v_87 = __f2.clone();
t_88 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_85, a1);
t_89 = t_88.f_0.clone();
if (t_89) != 0 {
t_90 = t_88.f_1.clone();
t_91 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_86, t_90);
t_92 = t_91.f_0.clone();
if (t_92) != 0 {
t_93 = t_91.f_1.clone();
tcp_a0 = v_87;
tcp_a1 = t_93;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
t_94 = t_91.f_1.clone();
r_95 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_94 };
}
r_97 = r_95;
} else {
t_96 = t_88.f_1.clone();
r_97 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_96 };
}
r_123 = r_97;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_98 = __f0.clone();
v_99 = __f1.clone();
v_100 = __f2.clone();
t_101 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_99, a1);
t_102 = t_101.f_0.clone();
if (t_102) != 0 {
t_103 = t_101.f_1.clone();
tcp_a0 = v_100;
tcp_a1 = t_103;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
t_104 = t_101.f_1.clone();
r_105 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_104 };
}
r_123 = r_105;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_106 = __f0.clone();
v_107 = __f1.clone();
t_108 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_106, a1);
t_109 = t_108.f_0.clone();
if (t_109) != 0 {
t_110 = t_108.f_1.clone();
tcp_a0 = v_107;
tcp_a1 = t_110;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
t_111 = t_108.f_1.clone();
r_112 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_111 };
}
r_123 = r_112;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_113 = __f0.clone();
v_114 = __f1.clone();
tcp_a0 = v_114;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_115 = __f0.clone();
v_116 = __f1.clone();
t_117 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_115, a1);
t_118 = t_117.f_0.clone();
if (t_118) != 0 {
t_119 = t_117.f_1.clone();
tcp_a0 = v_116;
tcp_a1 = t_119;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
t_120 = t_117.f_1.clone();
r_121 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: t_120 };
}
r_123 = r_121;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_122 = __f0.clone();
tcp_a0 = v_122;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
return r_123;
}
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>>> { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>>>>) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_0(mut cp_251: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>>> {
return { let __c0 = cp_251; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>> { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>>>) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_1(mut cp_249: Tstrata_kernel_rules_Lookup, mut cp_250: Tstrata_types_Principal, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>> {
return { let __c0 = cp_249; let __c1 = cp_250; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeDef| -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4> { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>>) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_170(mut a0: Arc<str>) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a0)) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_2(mut cp_246: Tstrata_kernel_rules_Lookup, mut cp_247: Tstrata_types_Principal, mut cp_248: Tstrata_types_Timestamp, mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4> {
return { let __c0 = a0; let __c1 = cp_246; let __c2 = cp_247; let __c3 = cp_248; (Arc::new(move |_a0: Tstd_Option_f8e46209| -> Tstd_Option_3ee93bd4 { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_220(mut cp_222: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_221: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
t_221 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_221, cp_222, a0);
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_227(mut a0: Tstrata_types_FieldId) -> Tstrata_types_Json {
let mut t_228: Arc<str> = Arc::<str>::from("");
t_228 = a0.f_0.clone();
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_228)) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_3(mut cp_4: Tstrata_types_ObjectTypeDef, mut cp_5: Tstrata_kernel_rules_Lookup, mut cp_6: Tstrata_types_Principal, mut cp_7: Tstrata_types_Timestamp, mut a0: Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4 {
let mut t_8: Tstd_Option_035f9051 = Tstd_Option_035f9051::__nm_zero();
let mut v_9: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_10: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_25: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_30: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_31: u8 = 0u8;
let mut t_32: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_34: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_35: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_36: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_37: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_38: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_39: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_40: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_41: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_42: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_45: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_49: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_52: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_53: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_56: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_57: u8 = 0u8;
let mut t_58: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_59: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_60: u8 = 0u8;
let mut t_61: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_62: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_63: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_65: u8 = 0u8;
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut r_67: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_68: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_69: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_70: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_72: u8 = 0u8;
let mut t_73: u8 = 0u8;
let mut r_74: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_75: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_76: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut v_77: Tstrata_types_Normalisation = Tstrata_types_Normalisation::__nm_zero();
let mut r_78: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_79: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_80: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_81: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_82: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_83: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_84: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_85: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_86: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_87: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_88: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_89: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_90: Big = Big::default();
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_93: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_94: Big = Big::default();
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_97: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_98: Big = Big::default();
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_101: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_102: Big = Big::default();
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_105: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_106: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_107: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_108: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_109: Arc<Vec<Tstrata_types_ConstraintDef>> = Arc::new(Vec::new());
let mut t_110: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_111: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_112: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_113: u64 = 0u64;
let mut t_114: u64 = 0u64;
let mut t_116: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_117: u8 = 0u8;
let mut t_118: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_119: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_120: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_121: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_122: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_125: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_126: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_129: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_132: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_133: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_134: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_135: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_136: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_137: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_138: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_139: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_140: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_141: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_142: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_143: u64 = 0u64;
let mut t_144: u64 = 0u64;
let mut v_146: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_147: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_148: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_149: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_150: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_151: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_152: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_153: u8 = 0u8;
let mut t_154: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_155: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_156: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_157: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_158: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_159: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_160: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_163: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_164: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_167: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_168: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_169: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_171: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_172: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_173: u64 = 0u64;
let mut t_174: u64 = 0u64;
let mut t_176: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_177: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_178: Arc<str> = Arc::<str>::from("");
let mut r_179: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_180: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_181: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_182: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_183: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_184: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_185: u64 = 0u64;
let mut t_186: u64 = 0u64;
let mut v_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut r_190: u8 = 0u8;
let mut t_191: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_192: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_193: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_194: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_195: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_196: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_197: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_200: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut t_202: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_203: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_204: Arc<str> = Arc::<str>::from("");
let mut t_205: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_206: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_207: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_208: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_209: u8 = 0u8;
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut r_211: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_212: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_213: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_214: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_215: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_216: u8 = 0u8;
let mut t_217: u8 = 0u8;
let mut r_218: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_219: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_223: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_224: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_225: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_226: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_229: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_230: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_231: u64 = 0u64;
let mut t_232: u64 = 0u64;
let mut t_234: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_235: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_236: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_237: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_238: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_239: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_240: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_241: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_242: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_243: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_244: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_245: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
t_8 = k_strata_kernel_editor_rules_readable_fiel_9a62f498_u(cp_5.clone(), cp_6, cp_7, cp_4.clone(), a0.clone());
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_035f9051::C0 => {
r_245 = Tstd_Option_3ee93bd4 { v: Arc::new(__nm_Tstd_Option_3ee93bd4::C0) };
}
__nm_Tstd_Option_035f9051::C1(__f0) => {
v_9 = __f0.clone();
t_10 = cp_5.f_0.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = k_std_map_empty_0cbb3f3c();
t_17 = cp_4.f_0.clone();
t_18 = t_17.f_0.clone();
t_19 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_18)) };
t_20 = k_std_map_insert_a965dc39_u(t_15, t_16, Arc::<str>::from("object"), t_19);
t_21 = cp_4.f_2.clone();
t_22 = k_std_map_values_e3472a93(t_21);
t_23 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_24 = t_23;
t_26 = 0u64;
t_27 = (t_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_22[__nm_ix(t_26)].clone();
t_29 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_30 = t_25.f_0.clone();
t_31 = k_std_set_has_f402d93c_u(t_29, v_9.clone(), t_30);
if (t_31) != 0 {
t_32 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_34 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_35 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_36 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_37 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_38 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_39 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_40 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_41 = k_std_map_empty_0cbb3f3c();
t_42 = t_25.f_0.clone();
t_43 = t_42.f_0.clone();
t_44 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_43)) };
t_45 = k_std_map_insert_a965dc39_u(t_40, t_41, Arc::<str>::from("id"), t_44);
t_46 = t_25.f_1.clone();
t_47 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_46)) };
t_48 = k_std_map_insert_a965dc39_u(t_39, t_45, Arc::<str>::from("label"), t_47);
t_49 = t_25.f_2.clone();
t_50 = k_strata_kernel_editor_rules_shape_68a48684(t_49);
t_51 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_50)) };
t_52 = k_std_map_insert_a965dc39_u(t_38, t_48, Arc::<str>::from("type"), t_51);
t_53 = t_25.f_2.clone();
t_54 = k_strata_kernel_types_FieldType_name_f8696b0f(t_53);
t_55 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_54)) };
t_56 = k_std_map_insert_a965dc39_u(t_37, t_52, Arc::<str>::from("type_name"), t_55);
t_57 = t_25.f_3.clone();
t_58 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_57)) };
t_59 = k_std_map_insert_a965dc39_u(t_36, t_56, Arc::<str>::from("required"), t_58);
t_60 = t_25.f_4.clone();
t_61 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_60)) };
t_62 = k_std_map_insert_a965dc39_u(t_35, t_59, Arc::<str>::from("unique"), t_61);
t_63 = t_25.f_5.clone();
{ let __nm_s = t_63;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_68 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_64 = __f0.clone();
t_65 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_64.clone(), v_9.clone());
if (t_65) != 0 {
t_66 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_64);
r_67 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_66)) };
} else {
r_67 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
r_68 = r_67;
}
_ => {
__nm_trap();
}
}
}
t_69 = k_std_map_insert_a965dc39_u(t_34, t_62, Arc::<str>::from("default"), r_68);
t_70 = t_25.f_5.clone();
{ let __nm_s = t_70;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_74 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(0u8)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_71 = __f0.clone();
t_72 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_71, v_9.clone());
t_73 = ((t_72) ^ (1u8));
r_74 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_73)) };
}
_ => {
__nm_trap();
}
}
}
t_75 = k_std_map_insert_a965dc39_u(t_33, t_69, Arc::<str>::from("default_server_decides"), r_74);
t_76 = t_25.f_8.clone();
{ let __nm_s = t_76;
match &*__nm_s.v {
__nm_Tstd_Option_256324a5::C0 => {
r_79 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_256324a5::C1(__f0) => {
v_77 = __f0.clone();
{ let __nm_s = v_77;
match &*__nm_s.v {
__nm_Tstrata_types_Normalisation::C0 => {
r_78 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("nfc"))) };
}
__nm_Tstrata_types_Normalisation::C1 => {
r_78 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("emoji"))) };
}
_ => {
__nm_trap();
}
}
}
r_79 = r_78;
}
_ => {
__nm_trap();
}
}
}
t_80 = k_std_map_insert_a965dc39_u(t_32, t_75, Arc::<str>::from("normalise"), r_79);
t_81 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_80)) };
r_82 = { let mut __t = t_24; let __v = t_81; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
} else {
r_82 = t_24;
}
t_24 = r_82;
t_26 = (t_26).wrapping_add(1u64);
}
t_83 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_24)) };
t_84 = k_std_map_insert_a965dc39_u(t_14, t_20, Arc::<str>::from("fields"), t_83);
t_85 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_86 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_87 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_88 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_89 = k_std_map_empty_0cbb3f3c();
t_90 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_91 = __nm_bdec(t_90);
t_92 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_91)) };
t_93 = k_std_map_insert_a965dc39_u(t_88, t_89, Arc::<str>::from("string_bytes"), t_92);
t_94 = k_strata_kernel_limits_MAX_LIST_LEN_6cffaf8e(0u8);
t_95 = __nm_bdec(t_94);
t_96 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_95)) };
t_97 = k_std_map_insert_a965dc39_u(t_87, t_93, Arc::<str>::from("list_items"), t_96);
t_98 = k_strata_kernel_limits_MAX_UNIQUE_BYTES_068b4933(0u8);
t_99 = __nm_bdec(t_98);
t_100 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_99)) };
t_101 = k_std_map_insert_a965dc39_u(t_86, t_97, Arc::<str>::from("unique_bytes"), t_100);
t_102 = k_strata_kernel_limits_MAX_RECORD_BYTES_71423516(0u8);
t_103 = __nm_bdec(t_102);
t_104 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_103)) };
t_105 = k_std_map_insert_a965dc39_u(t_85, t_101, Arc::<str>::from("record_bytes"), t_104);
t_106 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_105)) };
t_107 = k_std_map_insert_a965dc39_u(t_13, t_84, Arc::<str>::from("limits"), t_106);
t_108 = cp_4.f_3.clone();
t_109 = k_std_map_values_8ee93d36(t_108);
t_110 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_111 = t_110;
t_113 = 0u64;
t_114 = (t_109.len() as u64);
'l_L_115: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_113) >= (t_114)) as u8)) != 0 {
break 'l_L_115;
} else {
}
t_112 = t_109[__nm_ix(t_113)].clone();
t_116 = t_112.f_1.clone();
t_117 = k_strata_kernel_editor_rules_sendable_de5bc143_u(t_116, v_9.clone());
if (t_117) != 0 {
t_118 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_119 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_120 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_121 = k_std_map_empty_0cbb3f3c();
t_122 = t_112.f_0.clone();
t_123 = t_122.f_0.clone();
t_124 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_123)) };
t_125 = k_std_map_insert_a965dc39_u(t_120, t_121, Arc::<str>::from("id"), t_124);
t_126 = t_112.f_1.clone();
t_127 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_126);
t_128 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_127)) };
t_129 = k_std_map_insert_a965dc39_u(t_119, t_125, Arc::<str>::from("rule"), t_128);
t_130 = t_112.f_2.clone();
t_131 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_130)) };
t_132 = k_std_map_insert_a965dc39_u(t_118, t_129, Arc::<str>::from("message"), t_131);
t_133 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_132)) };
r_134 = { let mut __t = t_111; let __v = t_133; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
} else {
r_134 = t_111;
}
t_111 = r_134;
t_113 = (t_113).wrapping_add(1u64);
}
t_135 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_111)) };
t_136 = k_std_map_insert_a965dc39_u(t_12, t_107, Arc::<str>::from("constraints"), t_135);
t_137 = t_10.f_5.clone();
t_138 = cp_4.f_0.clone();
t_139 = k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(t_137, t_138);
t_140 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_141 = t_140;
t_143 = 0u64;
t_144 = (t_139.len() as u64);
'l_L_145: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_143) >= (t_144)) as u8)) != 0 {
break 'l_L_145;
} else {
}
t_142 = t_139[__nm_ix(t_143)].clone();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_149 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_146 = __f0.clone();
t_147 = t_142.f_2.clone();
t_148 = k_strata_kernel_state_Record_get_4ef205d7_u(v_146, t_147);
r_149 = k_strata_kernel_types_Value_as_str_0cf6370d(t_148);
}
_ => {
__nm_trap();
}
}
}
x_150 = r_149;
t_151 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_152 = t_142.f_2.clone();
t_153 = k_std_set_has_f402d93c_u(t_151, v_9.clone(), t_152);
if (t_153) != 0 {
t_154 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_155 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_156 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_157 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_158 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_159 = k_std_map_empty_0cbb3f3c();
t_160 = t_142.f_0.clone();
t_161 = t_160.f_0.clone();
t_162 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_161)) };
t_163 = k_std_map_insert_a965dc39_u(t_158, t_159, Arc::<str>::from("id"), t_162);
t_164 = t_142.f_2.clone();
t_165 = t_164.f_0.clone();
t_166 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_165)) };
t_167 = k_std_map_insert_a965dc39_u(t_157, t_163, Arc::<str>::from("field"), t_166);
t_168 = t_142.f_3.clone();
t_169 = k_std_set_elements_d9bfcab4(t_168);
t_171 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_170(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_172 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_173 = 0u64;
t_174 = (t_169.len() as u64);
'l_L_175: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_173) >= (t_174)) as u8)) != 0 {
break 'l_L_175;
} else {
}
{ let __v = (&*(t_171.clone()))(t_169[__nm_ix(t_173)].clone()); __nm_push("strata.kernel.editor_rules.record_rules", &mut t_172, __v); }
t_173 = (t_173).wrapping_add(1u64);
}
t_176 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_172)) };
t_177 = k_std_map_insert_a965dc39_u(t_156, t_167, Arc::<str>::from("initial"), t_176);
{ let __nm_s = x_150.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_179 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_178 = __f0.clone();
r_179 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_178)) };
}
_ => {
__nm_trap();
}
}
}
t_180 = k_std_map_insert_a965dc39_u(t_155, t_177, Arc::<str>::from("state"), r_179);
t_181 = t_142.f_4.clone();
t_182 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_183 = t_182;
t_185 = 0u64;
t_186 = (t_181.len() as u64);
'l_L_187: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_185) >= (t_186)) as u8)) != 0 {
break 'l_L_187;
} else {
}
t_184 = t_181[__nm_ix(t_185)].clone();
{ let __nm_s = x_150.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_190 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_188 = __f0.clone();
t_189 = t_184.f_1.clone();
r_190 = __nm_seq(&*(t_189), &*(v_188));
}
_ => {
__nm_trap();
}
}
}
if (r_190) != 0 {
t_191 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_192 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_193 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_194 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_195 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_196 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_197 = k_std_map_empty_0cbb3f3c();
t_198 = t_184.f_0.clone();
t_199 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_198)) };
t_200 = k_std_map_insert_a965dc39_u(t_196, t_197, Arc::<str>::from("name"), t_199);
t_201 = t_184.f_1.clone();
t_202 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_201)) };
t_203 = k_std_map_insert_a965dc39_u(t_195, t_200, Arc::<str>::from("from"), t_202);
t_204 = t_184.f_2.clone();
t_205 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_204)) };
t_206 = k_std_map_insert_a965dc39_u(t_194, t_203, Arc::<str>::from("to"), t_205);
t_207 = t_184.f_3.clone();
{ let __nm_s = t_207;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_212 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_208 = __f0.clone();
t_209 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_208.clone(), v_9.clone());
if (t_209) != 0 {
t_210 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_208);
r_211 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_210)) };
} else {
r_211 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
r_212 = r_211;
}
_ => {
__nm_trap();
}
}
}
t_213 = k_std_map_insert_a965dc39_u(t_193, t_206, Arc::<str>::from("guard"), r_212);
t_214 = t_184.f_3.clone();
{ let __nm_s = t_214;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_218 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(0u8)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_215 = __f0.clone();
t_216 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_215, v_9.clone());
t_217 = ((t_216) ^ (1u8));
r_218 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_217)) };
}
_ => {
__nm_trap();
}
}
}
t_219 = k_std_map_insert_a965dc39_u(t_192, t_213, Arc::<str>::from("server_decides"), r_218);
t_223 = { let __c0 = v_9.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_220(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_224 = t_184.f_4.clone();
t_225 = k_std_map_keys_3954ef05(t_224);
t_226 = k_std_array_filter_39d6e810_u(t_223, t_225);
t_229 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_227(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_230 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_231 = 0u64;
t_232 = (t_226.len() as u64);
'l_L_233: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_231) >= (t_232)) as u8)) != 0 {
break 'l_L_233;
} else {
}
{ let __v = (&*(t_229.clone()))(t_226[__nm_ix(t_231)].clone()); __nm_push("strata.kernel.editor_rules.record_rules", &mut t_230, __v); }
t_231 = (t_231).wrapping_add(1u64);
}
t_234 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_230)) };
t_235 = k_std_map_insert_a965dc39_u(t_191, t_219, Arc::<str>::from("sets"), t_234);
t_236 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_235)) };
r_237 = { let mut __t = t_183; let __v = t_236; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
} else {
r_237 = t_183;
}
t_183 = r_237;
t_185 = (t_185).wrapping_add(1u64);
}
t_238 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_183)) };
t_239 = k_std_map_insert_a965dc39_u(t_154, t_180, Arc::<str>::from("transitions"), t_238);
t_240 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_239)) };
r_241 = { let mut __t = t_141; let __v = t_240; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
} else {
r_241 = t_141;
}
t_141 = r_241;
t_143 = (t_143).wrapping_add(1u64);
}
t_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_141)) };
t_243 = k_std_map_insert_a965dc39_u(t_11, t_136, Arc::<str>::from("workflows"), t_242);
t_244 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_243)) };
r_245 = Tstd_Option_3ee93bd4 { v: Arc::new(__nm_Tstd_Option_3ee93bd4::C1(t_244)) };
}
_ => {
__nm_trap();
}
}
}
return r_245;
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_ObjectTypeDef, mut a4: Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4 {
let mut t_0: Tstd_Option_035f9051 = Tstd_Option_035f9051::__nm_zero();
let mut v_1: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_2: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_17: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_21: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_22: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_27: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_28: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_29: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_30: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_31: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_32: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_33: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_34: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_37: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_41: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_45: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_49: u8 = 0u8;
let mut t_50: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_51: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_52: u8 = 0u8;
let mut t_53: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_54: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_55: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_57: u8 = 0u8;
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut r_59: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_60: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_61: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_62: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_64: u8 = 0u8;
let mut t_65: u8 = 0u8;
let mut r_66: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_67: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_68: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut v_69: Tstrata_types_Normalisation = Tstrata_types_Normalisation::__nm_zero();
let mut r_70: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_71: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_72: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_73: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_74: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_75: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_76: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_77: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_78: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_79: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_80: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_81: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_82: Big = Big::default();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_85: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_86: Big = Big::default();
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_89: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_90: Big = Big::default();
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_93: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_94: Big = Big::default();
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_97: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_98: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_99: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_100: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_101: Arc<Vec<Tstrata_types_ConstraintDef>> = Arc::new(Vec::new());
let mut t_102: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_103: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_104: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_105: u64 = 0u64;
let mut t_106: u64 = 0u64;
let mut t_108: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_109: u8 = 0u8;
let mut t_110: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_111: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_112: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_113: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_114: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_117: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_118: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_121: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_124: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_125: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_126: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_127: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_128: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_129: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_130: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_131: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_132: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_133: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_134: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_135: u64 = 0u64;
let mut t_136: u64 = 0u64;
let mut v_138: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_139: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_140: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_141: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_142: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_143: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_144: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_145: u8 = 0u8;
let mut t_146: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_147: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_148: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_149: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_150: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_151: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_152: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_153: Arc<str> = Arc::<str>::from("");
let mut t_154: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_155: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_156: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_159: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_160: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_161: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_163: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_164: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_165: u64 = 0u64;
let mut t_166: u64 = 0u64;
let mut t_168: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_169: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_170: Arc<str> = Arc::<str>::from("");
let mut r_171: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_172: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_173: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_174: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_175: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_176: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_177: u64 = 0u64;
let mut t_178: u64 = 0u64;
let mut v_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut r_182: u8 = 0u8;
let mut t_183: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_184: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_185: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_186: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_187: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_188: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_189: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_190: Arc<str> = Arc::<str>::from("");
let mut t_191: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_192: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_195: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_198: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_199: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_200: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_201: u8 = 0u8;
let mut t_202: Arc<str> = Arc::<str>::from("");
let mut r_203: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_204: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_205: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_206: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_207: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_208: u8 = 0u8;
let mut t_209: u8 = 0u8;
let mut r_210: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_211: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_215: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_216: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_217: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_218: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_221: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_222: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_223: u64 = 0u64;
let mut t_224: u64 = 0u64;
let mut t_226: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_227: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_228: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_229: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_230: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_231: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_232: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_233: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_234: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_235: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_236: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_237: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
t_0 = k_strata_kernel_editor_rules_readable_fiel_9a62f498_u(a0.clone(), a1, a2, a3.clone(), a4.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_035f9051::C0 => {
r_237 = Tstd_Option_3ee93bd4 { v: Arc::new(__nm_Tstd_Option_3ee93bd4::C0) };
}
__nm_Tstd_Option_035f9051::C1(__f0) => {
v_1 = __f0.clone();
t_2 = a0.f_0.clone();
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_std_map_empty_0cbb3f3c();
t_9 = a3.f_0.clone();
t_10 = t_9.f_0.clone();
t_11 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_10)) };
t_12 = k_std_map_insert_a965dc39_u(t_7, t_8, Arc::<str>::from("object"), t_11);
t_13 = a3.f_2.clone();
t_14 = k_std_map_values_e3472a93(t_13);
t_15 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_16 = t_15;
t_18 = 0u64;
t_19 = (t_14.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = t_14[__nm_ix(t_18)].clone();
t_21 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_22 = t_17.f_0.clone();
t_23 = k_std_set_has_f402d93c_u(t_21, v_1.clone(), t_22);
if (t_23) != 0 {
t_24 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_28 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_29 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_30 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_31 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_32 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_33 = k_std_map_empty_0cbb3f3c();
t_34 = t_17.f_0.clone();
t_35 = t_34.f_0.clone();
t_36 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_35)) };
t_37 = k_std_map_insert_a965dc39_u(t_32, t_33, Arc::<str>::from("id"), t_36);
t_38 = t_17.f_1.clone();
t_39 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_38)) };
t_40 = k_std_map_insert_a965dc39_u(t_31, t_37, Arc::<str>::from("label"), t_39);
t_41 = t_17.f_2.clone();
t_42 = k_strata_kernel_editor_rules_shape_68a48684(t_41);
t_43 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_42)) };
t_44 = k_std_map_insert_a965dc39_u(t_30, t_40, Arc::<str>::from("type"), t_43);
t_45 = t_17.f_2.clone();
t_46 = k_strata_kernel_types_FieldType_name_f8696b0f(t_45);
t_47 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_46)) };
t_48 = k_std_map_insert_a965dc39_u(t_29, t_44, Arc::<str>::from("type_name"), t_47);
t_49 = t_17.f_3.clone();
t_50 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_49)) };
t_51 = k_std_map_insert_a965dc39_u(t_28, t_48, Arc::<str>::from("required"), t_50);
t_52 = t_17.f_4.clone();
t_53 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_52)) };
t_54 = k_std_map_insert_a965dc39_u(t_27, t_51, Arc::<str>::from("unique"), t_53);
t_55 = t_17.f_5.clone();
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_60 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_56 = __f0.clone();
t_57 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_56.clone(), v_1.clone());
if (t_57) != 0 {
t_58 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_56);
r_59 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_58)) };
} else {
r_59 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
r_60 = r_59;
}
_ => {
__nm_trap();
}
}
}
t_61 = k_std_map_insert_a965dc39_u(t_26, t_54, Arc::<str>::from("default"), r_60);
t_62 = t_17.f_5.clone();
{ let __nm_s = t_62;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_66 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(0u8)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_63 = __f0.clone();
t_64 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_63, v_1.clone());
t_65 = ((t_64) ^ (1u8));
r_66 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_65)) };
}
_ => {
__nm_trap();
}
}
}
t_67 = k_std_map_insert_a965dc39_u(t_25, t_61, Arc::<str>::from("default_server_decides"), r_66);
t_68 = t_17.f_8.clone();
{ let __nm_s = t_68;
match &*__nm_s.v {
__nm_Tstd_Option_256324a5::C0 => {
r_71 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_256324a5::C1(__f0) => {
v_69 = __f0.clone();
{ let __nm_s = v_69;
match &*__nm_s.v {
__nm_Tstrata_types_Normalisation::C0 => {
r_70 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("nfc"))) };
}
__nm_Tstrata_types_Normalisation::C1 => {
r_70 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("emoji"))) };
}
_ => {
__nm_trap();
}
}
}
r_71 = r_70;
}
_ => {
__nm_trap();
}
}
}
t_72 = k_std_map_insert_a965dc39_u(t_24, t_67, Arc::<str>::from("normalise"), r_71);
t_73 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_72)) };
r_74 = { let mut __t = t_16; let __v = t_73; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
} else {
r_74 = t_16;
}
t_16 = r_74;
t_18 = (t_18).wrapping_add(1u64);
}
t_75 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_16)) };
t_76 = k_std_map_insert_a965dc39_u(t_6, t_12, Arc::<str>::from("fields"), t_75);
t_77 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_78 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_79 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_80 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_81 = k_std_map_empty_0cbb3f3c();
t_82 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_83 = __nm_bdec(t_82);
t_84 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_83)) };
t_85 = k_std_map_insert_a965dc39_u(t_80, t_81, Arc::<str>::from("string_bytes"), t_84);
t_86 = k_strata_kernel_limits_MAX_LIST_LEN_6cffaf8e(0u8);
t_87 = __nm_bdec(t_86);
t_88 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_87)) };
t_89 = k_std_map_insert_a965dc39_u(t_79, t_85, Arc::<str>::from("list_items"), t_88);
t_90 = k_strata_kernel_limits_MAX_UNIQUE_BYTES_068b4933(0u8);
t_91 = __nm_bdec(t_90);
t_92 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_91)) };
t_93 = k_std_map_insert_a965dc39_u(t_78, t_89, Arc::<str>::from("unique_bytes"), t_92);
t_94 = k_strata_kernel_limits_MAX_RECORD_BYTES_71423516(0u8);
t_95 = __nm_bdec(t_94);
t_96 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_95)) };
t_97 = k_std_map_insert_a965dc39_u(t_77, t_93, Arc::<str>::from("record_bytes"), t_96);
t_98 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_97)) };
t_99 = k_std_map_insert_a965dc39_u(t_5, t_76, Arc::<str>::from("limits"), t_98);
t_100 = a3.f_3.clone();
t_101 = k_std_map_values_8ee93d36(t_100);
t_102 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_103 = t_102;
t_105 = 0u64;
t_106 = (t_101.len() as u64);
'l_L_107: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_105) >= (t_106)) as u8)) != 0 {
break 'l_L_107;
} else {
}
t_104 = t_101[__nm_ix(t_105)].clone();
t_108 = t_104.f_1.clone();
t_109 = k_strata_kernel_editor_rules_sendable_de5bc143_u(t_108, v_1.clone());
if (t_109) != 0 {
t_110 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_111 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_112 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_113 = k_std_map_empty_0cbb3f3c();
t_114 = t_104.f_0.clone();
t_115 = t_114.f_0.clone();
t_116 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_115)) };
t_117 = k_std_map_insert_a965dc39_u(t_112, t_113, Arc::<str>::from("id"), t_116);
t_118 = t_104.f_1.clone();
t_119 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_118);
t_120 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_119)) };
t_121 = k_std_map_insert_a965dc39_u(t_111, t_117, Arc::<str>::from("rule"), t_120);
t_122 = t_104.f_2.clone();
t_123 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_122)) };
t_124 = k_std_map_insert_a965dc39_u(t_110, t_121, Arc::<str>::from("message"), t_123);
t_125 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_124)) };
r_126 = { let mut __t = t_103; let __v = t_125; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
} else {
r_126 = t_103;
}
t_103 = r_126;
t_105 = (t_105).wrapping_add(1u64);
}
t_127 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_103)) };
t_128 = k_std_map_insert_a965dc39_u(t_4, t_99, Arc::<str>::from("constraints"), t_127);
t_129 = t_2.f_5.clone();
t_130 = a3.f_0.clone();
t_131 = k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(t_129, t_130);
t_132 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_133 = t_132;
t_135 = 0u64;
t_136 = (t_131.len() as u64);
'l_L_137: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_135) >= (t_136)) as u8)) != 0 {
break 'l_L_137;
} else {
}
t_134 = t_131[__nm_ix(t_135)].clone();
{ let __nm_s = a4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_141 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_138 = __f0.clone();
t_139 = t_134.f_2.clone();
t_140 = k_strata_kernel_state_Record_get_4ef205d7_u(v_138, t_139);
r_141 = k_strata_kernel_types_Value_as_str_0cf6370d(t_140);
}
_ => {
__nm_trap();
}
}
}
x_142 = r_141;
t_143 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_144 = t_134.f_2.clone();
t_145 = k_std_set_has_f402d93c_u(t_143, v_1.clone(), t_144);
if (t_145) != 0 {
t_146 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_147 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_148 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_149 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_150 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_151 = k_std_map_empty_0cbb3f3c();
t_152 = t_134.f_0.clone();
t_153 = t_152.f_0.clone();
t_154 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_153)) };
t_155 = k_std_map_insert_a965dc39_u(t_150, t_151, Arc::<str>::from("id"), t_154);
t_156 = t_134.f_2.clone();
t_157 = t_156.f_0.clone();
t_158 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_157)) };
t_159 = k_std_map_insert_a965dc39_u(t_149, t_155, Arc::<str>::from("field"), t_158);
t_160 = t_134.f_3.clone();
t_161 = k_std_set_elements_d9bfcab4(t_160);
t_163 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_editor_rules_record_rules_3a8d1752_u_l_162(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_164 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_165 = 0u64;
t_166 = (t_161.len() as u64);
'l_L_167: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_165) >= (t_166)) as u8)) != 0 {
break 'l_L_167;
} else {
}
{ let __v = (&*(t_163.clone()))(t_161[__nm_ix(t_165)].clone()); __nm_push("strata.kernel.editor_rules.record_rules", &mut t_164, __v); }
t_165 = (t_165).wrapping_add(1u64);
}
t_168 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_164)) };
t_169 = k_std_map_insert_a965dc39_u(t_148, t_159, Arc::<str>::from("initial"), t_168);
{ let __nm_s = x_142.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_171 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_170 = __f0.clone();
r_171 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_170)) };
}
_ => {
__nm_trap();
}
}
}
t_172 = k_std_map_insert_a965dc39_u(t_147, t_169, Arc::<str>::from("state"), r_171);
t_173 = t_134.f_4.clone();
t_174 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_175 = t_174;
t_177 = 0u64;
t_178 = (t_173.len() as u64);
'l_L_179: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_177) >= (t_178)) as u8)) != 0 {
break 'l_L_179;
} else {
}
t_176 = t_173[__nm_ix(t_177)].clone();
{ let __nm_s = x_142.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_182 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_180 = __f0.clone();
t_181 = t_176.f_1.clone();
r_182 = __nm_seq(&*(t_181), &*(v_180));
}
_ => {
__nm_trap();
}
}
}
if (r_182) != 0 {
t_183 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_184 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_185 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_186 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_187 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_188 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_189 = k_std_map_empty_0cbb3f3c();
t_190 = t_176.f_0.clone();
t_191 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_190)) };
t_192 = k_std_map_insert_a965dc39_u(t_188, t_189, Arc::<str>::from("name"), t_191);
t_193 = t_176.f_1.clone();
t_194 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_193)) };
t_195 = k_std_map_insert_a965dc39_u(t_187, t_192, Arc::<str>::from("from"), t_194);
t_196 = t_176.f_2.clone();
t_197 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_196)) };
t_198 = k_std_map_insert_a965dc39_u(t_186, t_195, Arc::<str>::from("to"), t_197);
t_199 = t_176.f_3.clone();
{ let __nm_s = t_199;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_204 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_200 = __f0.clone();
t_201 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_200.clone(), v_1.clone());
if (t_201) != 0 {
t_202 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_200);
r_203 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_202)) };
} else {
r_203 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
r_204 = r_203;
}
_ => {
__nm_trap();
}
}
}
t_205 = k_std_map_insert_a965dc39_u(t_185, t_198, Arc::<str>::from("guard"), r_204);
t_206 = t_176.f_3.clone();
{ let __nm_s = t_206;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_210 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(0u8)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_207 = __f0.clone();
t_208 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_207, v_1.clone());
t_209 = ((t_208) ^ (1u8));
r_210 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_209)) };
}
_ => {
__nm_trap();
}
}
}
t_211 = k_std_map_insert_a965dc39_u(t_184, t_205, Arc::<str>::from("server_decides"), r_210);
t_215 = { let __c0 = v_1.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_record_rules_3a8d1752_u_l_212(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_216 = t_176.f_4.clone();
t_217 = k_std_map_keys_3954ef05(t_216);
t_218 = k_std_array_filter_39d6e810_u(t_215, t_217);
t_221 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_editor_rules_record_rules_3a8d1752_u_l_219(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_222 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_223 = 0u64;
t_224 = (t_218.len() as u64);
'l_L_225: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_223) >= (t_224)) as u8)) != 0 {
break 'l_L_225;
} else {
}
{ let __v = (&*(t_221.clone()))(t_218[__nm_ix(t_223)].clone()); __nm_push("strata.kernel.editor_rules.record_rules", &mut t_222, __v); }
t_223 = (t_223).wrapping_add(1u64);
}
t_226 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_222)) };
t_227 = k_std_map_insert_a965dc39_u(t_183, t_211, Arc::<str>::from("sets"), t_226);
t_228 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_227)) };
r_229 = { let mut __t = t_175; let __v = t_228; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
} else {
r_229 = t_175;
}
t_175 = r_229;
t_177 = (t_177).wrapping_add(1u64);
}
t_230 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_175)) };
t_231 = k_std_map_insert_a965dc39_u(t_146, t_172, Arc::<str>::from("transitions"), t_230);
t_232 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_231)) };
r_233 = { let mut __t = t_133; let __v = t_232; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
} else {
r_233 = t_133;
}
t_133 = r_233;
t_135 = (t_135).wrapping_add(1u64);
}
t_234 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_133)) };
t_235 = k_std_map_insert_a965dc39_u(t_3, t_128, Arc::<str>::from("workflows"), t_234);
t_236 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_235)) };
r_237 = Tstd_Option_3ee93bd4 { v: Arc::new(__nm_Tstd_Option_3ee93bd4::C1(t_236)) };
}
_ => {
__nm_trap();
}
}
}
return r_237;
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_l_162(mut a0: Arc<str>) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a0)) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_l_212(mut cp_214: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_213: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
t_213 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_213, cp_214, a0);
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_l_219(mut a0: Tstrata_types_FieldId) -> Tstrata_types_Json {
let mut t_220: Arc<str> = Arc::<str>::from("");
t_220 = a0.f_0.clone();
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_220)) };
}

pub fn k_strata_kernel_editor_rules_sendable_de5bc143_u(mut a0: Tstrata_types_Expr, mut a1: Tstd_Set_9f8c6afd) -> u8 {
let mut t_0: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_1: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_30: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_31: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_33: u8 = 0u8;
t_0 = k_std_set_empty_f00da84b();
x_1 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(a0, t_0);
t_2 = x_1.f_0.clone();
t_30 = { let __c0 = a1; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_editor_rules_sendable_de5bc143_u_l_3(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_31 = x_1.f_1.clone();
t_32 = k_std_set_elements_d9bfcab4(t_31);
t_33 = k_std_array_all_bb915751_u(t_30, t_32);
return ((t_2) & (t_33));
}

pub fn k_strata_kernel_editor_rules_sendable_de5bc143_u_l_14(mut a0: u32) -> u8 {
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
t_15 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_15) != 0 {
r_20 = 1u8;
} else {
t_16 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_16) != 0 {
r_19 = 1u8;
} else {
t_17 = k_std_char_code_b1b749bb(a0);
t_18 = Big::S(95i64);
r_19 = __nm_beq(t_17, t_18);
}
r_20 = r_19;
}
return r_20;
}

pub fn k_strata_kernel_editor_rules_sendable_de5bc143_u_l_3(mut cp_26: Tstd_Set_9f8c6afd, mut a0: Arc<str>) -> u8 {
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: u32 = 0u32;
let mut t_13: u8 = 0u8;
let mut t_21: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_22: u8 = 0u8;
let mut r_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
let mut t_25: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_27: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
t_4 = k_std_str_starts_with_27c40306_u(a0.clone(), Arc::<str>::from("$"));
t_5 = Big::S(64i64);
t_6 = k_std_str_char_len_96e96389(a0.clone());
t_7 = __nm_blt(t_5, t_6);
if (t_7) != 0 {
r_24 = 0u8;
} else {
t_8 = k_std_str_char_len_96e96389(a0.clone());
t_9 = Big::S(1i64);
t_10 = __nm_blt(t_8, t_9);
if (t_10) != 0 {
r_23 = 0u8;
} else {
t_11 = Big::S(0i64);
t_12 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_11);
t_13 = k_std_char_is_ascii_lower_bf9a6c9e(t_12);
if (t_13) != 0 {
t_21 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_editor_rules_sendable_de5bc143_u_l_14(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_22 = k_std_str_all_chars_2cab6ee1_u(a0.clone(), t_21);
} else {
r_22 = 0u8;
}
r_23 = r_22;
}
r_24 = r_23;
}
t_25 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_27 = Tstrata_types_FieldId { f_0: a0 };
t_28 = k_std_set_has_f402d93c_u(t_25, cp_26, t_27);
t_29 = ((r_24) & (t_28));
return ((t_4) | (t_29));
}

pub fn k_strata_kernel_editor_rules_shape_68a48684(mut a0: Tstrata_types_FieldType) -> Arc<str> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = Arc::<str>::from("str");
}
__nm_Tstrata_types_FieldType::C1 => {
r_6 = Arc::<str>::from("int");
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = Arc::<str>::from("bool");
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = Arc::<str>::from("time");
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_6 = Arc::<str>::from("ref");
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0.clone();
r_6 = Arc::<str>::from("list");
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_6 = Arc::<str>::from("str");
}
__nm_Tstrata_types_FieldType::C7 => {
r_6 = Arc::<str>::from("str");
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

