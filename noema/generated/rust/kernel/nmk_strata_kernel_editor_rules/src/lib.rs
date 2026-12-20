#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc::*;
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
use nmk_strata_kernel_blocks::*;
use nmk_strata_kernel_canon::*;
use nmk_strata_kernel_capabilities::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_declared_types::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_json_de::*;
use nmk_strata_kernel_json_decodes::*;
use nmk_strata_kernel_json_str::*;
use nmk_strata_kernel_json_types_1::*;
use nmk_strata_kernel_limits::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_query_plan::*;
use nmk_strata_kernel_search::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_templates::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>>> { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>>>>) };
}

fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_kcd8bbbd8__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_kcd8bbbd8() -> Tstrata_types_Value { __nm_konst(18246279392805444983u64, "k_strata_kernel_editor_rules_readable_fiel_9a62f498_kcd8bbbd8", k_strata_kernel_editor_rules_readable_fiel_9a62f498_kcd8bbbd8__nm_init) }

fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_kd8efe536__nm_init() -> Tstd_Option_035f9051 {
return Tstd_Option_035f9051 { v: Arc::new(__nm_Tstd_Option_035f9051::C0) };
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_kd8efe536() -> Tstd_Option_035f9051 { __nm_konst(10723833937361532565u64, "k_strata_kernel_editor_rules_readable_fiel_9a62f498_kd8efe536", k_strata_kernel_editor_rules_readable_fiel_9a62f498_kd8efe536__nm_init) }

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_0(mut cp_63: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>>> {
return { let __c0 = cp_63; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>> { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>>>) };
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_1(mut cp_61: Tstrata_kernel_rules_Lookup, mut cp_62: Tstrata_types_Principal, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>> {
return { let __c0 = cp_61; let __c1 = cp_62; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeDef| -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051> { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>>) };
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_16(mut cp_17: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_18: u8 = 0u8;
t_18 = (&*(cp_17))(a0);
return ((t_18) ^ (1u8));
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_2(mut cp_58: Tstrata_kernel_rules_Lookup, mut cp_59: Tstrata_types_Principal, mut cp_60: Tstrata_types_Timestamp, mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051> {
return { let __c0 = a0; let __c1 = cp_58; let __c2 = cp_59; let __c3 = cp_60; (Arc::new(move |_a0: Tstd_Option_f8e46209| -> Tstd_Option_035f9051 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_035f9051>) };
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_3(mut cp_4: Tstrata_types_ObjectTypeDef, mut cp_38: Tstrata_kernel_rules_Lookup, mut cp_39: Tstrata_types_Principal, mut cp_41: Tstrata_types_Timestamp, mut a0: Tstd_Option_f8e46209) -> Tstd_Option_035f9051 {
let mut x_13: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut x_14: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_15: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_19: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_20: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_21: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut v_22: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_24: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_25: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut v_29: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_30: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_31: u8 = 0u8;
let mut t_32: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_33: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_34: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_35: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_36: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_37: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_40: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_42: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut v_43: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_44: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_52: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_53: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_54: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut v_55: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_56: Tstd_Option_035f9051 = Tstd_Option_035f9051::__nm_zero();
let mut r_57: Tstd_Option_035f9051 = Tstd_Option_035f9051::__nm_zero();
x_13 = { let __c0 = cp_4.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_5(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
x_14 = k_std_map_keys_76c50f89(cp_4.f_2.clone());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
t_15 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_19 = { let __c0 = x_13; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_16(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_20 = k_std_array_filter_39d6e810_u(t_19, x_14);
t_21 = k_std_set_of_array_9490bc44_u(t_15, t_20);
r_57 = Tstd_Option_035f9051 { v: Arc::new(__nm_Tstd_Option_035f9051::C1(t_21)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_22 = __f0;
t_23 = k_std_map_values_e3472a93(cp_4.f_2);
t_24 = v_22.f_6;
t_26 = 0u64;
t_27 = (t_23.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.editor_rules.readable_fields");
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
v_29 = __f0;
t_30 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_31 = k_std_map_has_2134c802_u(t_30, t_24.clone(), t_25.f_0.clone());
if (t_31) != 0 {
r_34 = t_24;
} else {
t_32 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_33 = k_strata_kernel_editor_rules_readable_fiel_9a62f498_kcd8bbbd8();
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
v_43 = __f0;
t_44 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_52 = { let __c0 = x_13; let __c1 = v_43.f_6; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_45(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_53 = k_std_array_filter_39d6e810_u(t_52, x_14);
t_54 = k_std_set_of_array_9490bc44_u(t_44, t_53);
r_56 = Tstd_Option_035f9051 { v: Arc::new(__nm_Tstd_Option_035f9051::C1(t_54)) };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_55 = __f0;
r_56 = k_strata_kernel_editor_rules_readable_fiel_9a62f498_kd8efe536();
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
let mut t_47: u8 = 0u8;
let mut t_48: u8 = 0u8;
let mut t_49: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_51: u8 = 0u8;
t_47 = (&*(cp_46))(a0.clone());
t_48 = ((t_47) ^ (1u8));
t_49 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_51 = k_std_map_has_2134c802_u(t_49, cp_50, a0);
return ((t_48) | (t_51));
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_l_5(mut cp_7: Tstd_Map_32c06dab, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_8: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_8 = k_std_map_get_57f6cd71_u(t_6, cp_7, a0);
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_12 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_9 = __f0;
{ let __nm_s = v_9.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_11 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_10 = __f0;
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
let mut x_8: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut x_9: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_15: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_16: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut v_17: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_19: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_20: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_25: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_26: u8 = 0u8;
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_28: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_29: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_30: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_31: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_32: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_33: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_34: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut v_35: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_36: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_44: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_45: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_46: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut v_47: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_48: Tstd_Option_035f9051 = Tstd_Option_035f9051::__nm_zero();
let mut r_49: Tstd_Option_035f9051 = Tstd_Option_035f9051::__nm_zero();
x_8 = { let __c0 = a3.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
x_9 = k_std_map_keys_76c50f89(a3.f_2.clone());
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
t_10 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_14 = { let __c0 = x_8; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_l_11(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_15 = k_std_array_filter_39d6e810_u(t_14, x_9);
t_16 = k_std_set_of_array_9490bc44_u(t_10, t_15);
r_49 = Tstd_Option_035f9051 { v: Arc::new(__nm_Tstd_Option_035f9051::C1(t_16)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_17 = __f0;
t_18 = k_std_map_values_e3472a93(a3.f_2);
t_19 = v_17.f_6;
t_21 = 0u64;
t_22 = (t_18.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.editor_rules.readable_fields");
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
v_24 = __f0;
t_25 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_26 = k_std_map_has_2134c802_u(t_25, t_19.clone(), t_20.f_0.clone());
if (t_26) != 0 {
r_29 = t_19;
} else {
t_27 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_k1e31ab81();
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
v_35 = __f0;
t_36 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_44 = { let __c0 = x_8; let __c1 = v_35.f_6; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_l_37(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_45 = k_std_array_filter_39d6e810_u(t_44, x_9);
t_46 = k_std_set_of_array_9490bc44_u(t_36, t_45);
r_48 = Tstd_Option_035f9051 { v: Arc::new(__nm_Tstd_Option_035f9051::C1(t_46)) };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_47 = __f0;
r_48 = k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_k67132235();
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

fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_k1e31ab81__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_k1e31ab81() -> Tstrata_types_Value { __nm_konst(4421159450331051186u64, "k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_k1e31ab81", k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_k1e31ab81__nm_init) }

fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_k67132235__nm_init() -> Tstd_Option_035f9051 {
return Tstd_Option_035f9051 { v: Arc::new(__nm_Tstd_Option_035f9051::C0) };
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_k67132235() -> Tstd_Option_035f9051 { __nm_konst(13995280651404764571u64, "k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_k67132235", k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_k67132235__nm_init) }

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_l_0(mut cp_2: Tstd_Map_32c06dab, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_1: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
t_1 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_57f6cd71_u(t_1, cp_2, a0);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_7 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_4 = __f0;
{ let __nm_s = v_4.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_6 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_5 = __f0;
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
let mut t_13: u8 = 0u8;
t_13 = (&*(cp_12))(a0);
return ((t_13) ^ (1u8));
}

pub fn k_strata_kernel_editor_rules_readable_fiel_9a62f498_u_l_37(mut cp_38: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>, mut cp_42: Tstd_Map_53439446, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut t_41: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_43: u8 = 0u8;
t_39 = (&*(cp_38))(a0.clone());
t_40 = ((t_39) ^ (1u8));
t_41 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_43 = k_std_map_has_2134c802_u(t_41, cp_42, a0);
return ((t_40) | (t_43));
}

pub fn k_strata_kernel_editor_rules_reads_bb6be6ee_u(mut a0: Tstrata_types_Expr, mut a1: Tstd_Set_284063f7) -> Tstd_Tuple2_a8262514 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_4: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_5: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_11: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_12: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_13: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut r_18: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_19: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_20: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_21: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_23: u64 = 0u64;
let mut t_24: u64 = 0u64;
let mut r_26: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_27: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_29: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_30: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut r_31: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_34: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut r_35: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_41: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut r_42: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_45: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut r_46: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_54: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_55: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_56: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut r_57: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut r_58: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut r_59: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_63: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_64: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut r_65: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut r_66: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_67: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_70: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut r_71: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_72: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_74: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut r_75: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_76: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_77: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_79: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_80: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut r_81: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut v_82: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_83: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut tcp_a1: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.editor_rules.reads");
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_83 = Tstd_Tuple2_a8262514 { f_0: 1u8, f_1: a1 };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_std_set_insert_9d1a40e7_u(t_3, a1, v_2);
r_83 = Tstd_Tuple2_a8262514 { f_0: 1u8, f_1: t_4 };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_5 = __f0;
v_6 = __f1;
v_7 = __f2;
r_83 = Tstd_Tuple2_a8262514 { f_0: 0u8, f_1: a1 };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_8 = __f0;
r_83 = Tstd_Tuple2_a8262514 { f_0: 1u8, f_1: a1 };
}
__nm_Tstrata_types_Expr::C4 => {
r_83 = Tstd_Tuple2_a8262514 { f_0: 1u8, f_1: a1 };
}
__nm_Tstrata_types_Expr::C5 => {
r_83 = Tstd_Tuple2_a8262514 { f_0: 1u8, f_1: a1 };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_9 = __f0;
r_83 = Tstd_Tuple2_a8262514 { f_0: 1u8, f_1: a1 };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_10 = __f0;
tcp_a0 = v_10;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_11 = __f0;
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
if (t_13.f_0.clone()) != 0 {
r_18 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(t_14, t_13.f_1);
} else {
r_18 = t_13;
}
t_13 = r_18;
t_15 = (t_15).wrapping_add(1u64);
}
r_83 = t_13;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_19 = __f0;
t_20 = Tstd_Tuple2_a8262514 { f_0: 1u8, f_1: a1 };
t_21 = t_20;
t_23 = 0u64;
t_24 = (v_19.len() as u64);
'l_L_25: loop {
__nm_tick("strata.kernel.editor_rules.reads");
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
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_27 = __f0;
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
v_36 = __f0;
tcp_a0 = v_36;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_37 = __f0;
tcp_a0 = v_37;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_38 = __f0;
tcp_a0 = v_38;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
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
v_47 = __f0;
tcp_a0 = v_47;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_48 = __f0;
tcp_a0 = v_48;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_49 = __f0;
tcp_a0 = v_49;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_50 = __f0;
v_51 = __f1;
v_52 = __f2;
v_53 = __f3;
t_54 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_50, a1);
if (t_54.f_0) != 0 {
t_55 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_51, t_54.f_1);
if (t_55.f_0) != 0 {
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
v_60 = __f0;
v_61 = __f1;
v_62 = __f2;
t_63 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(v_60, a1);
if (t_63.f_0) != 0 {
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
v_67 = __f0;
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
v_76 = __f0;
v_77 = __f1;
tcp_a0 = v_77;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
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
v_82 = __f0;
tcp_a0 = v_82;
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
return r_83;
}
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>>> { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>>>>) };
}

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k0604a3a8__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(0u8)) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k0604a3a8() -> Tstrata_types_Json { __nm_konst(9745813896106748085u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k0604a3a8", k_strata_kernel_editor_rules_record_rules_3a8d1752_k0604a3a8__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k16384fdf__nm_init() -> Arc<String> {
return Arc::new(String::from("string_bytes"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k16384fdf() -> Arc<String> { __nm_konst(5743285601001173839u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k16384fdf", k_strata_kernel_editor_rules_record_rules_3a8d1752_k16384fdf__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k18662dd1__nm_init() -> Arc<String> {
return Arc::new(String::from("server_decides"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k18662dd1() -> Arc<String> { __nm_konst(15675302131852514493u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k18662dd1", k_strata_kernel_editor_rules_record_rules_3a8d1752_k18662dd1__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k18fe57aa__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("nfc")))) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k18fe57aa() -> Tstrata_types_Json { __nm_konst(14017269672488716786u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k18fe57aa", k_strata_kernel_editor_rules_record_rules_3a8d1752_k18fe57aa__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k2e8632f1__nm_init() -> Arc<String> {
return Arc::new(String::from("initial"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k2e8632f1() -> Arc<String> { __nm_konst(13558990874197480610u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k2e8632f1", k_strata_kernel_editor_rules_record_rules_3a8d1752_k2e8632f1__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k3deef430__nm_init() -> Arc<String> {
return Arc::new(String::from("from"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k3deef430() -> Arc<String> { __nm_konst(66000567969205341u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k3deef430", k_strata_kernel_editor_rules_record_rules_3a8d1752_k3deef430__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k4107dd48__nm_init() -> Arc<String> {
return Arc::new(String::from("list_items"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k4107dd48() -> Arc<String> { __nm_konst(15913143614038985063u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k4107dd48", k_strata_kernel_editor_rules_record_rules_3a8d1752_k4107dd48__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k498ab13d__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k498ab13d() -> Tstd_Option_ac72a09a { __nm_konst(1566922772887854685u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k498ab13d", k_strata_kernel_editor_rules_record_rules_3a8d1752_k498ab13d__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k5698c1a1__nm_init() -> Arc<String> {
return Arc::new(String::from("rule"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k5698c1a1() -> Arc<String> { __nm_konst(2255353717073009057u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k5698c1a1", k_strata_kernel_editor_rules_record_rules_3a8d1752_k5698c1a1__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k59a312f8__nm_init() -> Arc<String> {
return Arc::new(String::from("normalise"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k59a312f8() -> Arc<String> { __nm_konst(9162413694441379081u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k59a312f8", k_strata_kernel_editor_rules_record_rules_3a8d1752_k59a312f8__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k5ae916b8__nm_init() -> Arc<String> {
return Arc::new(String::from("limits"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k5ae916b8() -> Arc<String> { __nm_konst(9356840474667962685u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k5ae916b8", k_strata_kernel_editor_rules_record_rules_3a8d1752_k5ae916b8__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k61150ed8__nm_init() -> Arc<String> {
return Arc::new(String::from("message"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k61150ed8() -> Arc<String> { __nm_konst(13426613821520603986u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k61150ed8", k_strata_kernel_editor_rules_record_rules_3a8d1752_k61150ed8__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k629e0d0a__nm_init() -> Arc<String> {
return Arc::new(String::from("to"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k629e0d0a() -> Arc<String> { __nm_konst(16242305085963998588u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k629e0d0a", k_strata_kernel_editor_rules_record_rules_3a8d1752_k629e0d0a__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k635b0abd__nm_init() -> Arc<String> {
return Arc::new(String::from("record_bytes"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k635b0abd() -> Arc<String> { __nm_konst(2452416572679381012u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k635b0abd", k_strata_kernel_editor_rules_record_rules_3a8d1752_k635b0abd__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k75f01159__nm_init() -> Arc<String> {
return Arc::new(String::from("state"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k75f01159() -> Arc<String> { __nm_konst(13038122110491545717u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k75f01159", k_strata_kernel_editor_rules_record_rules_3a8d1752_k75f01159__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k761cb499__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k761cb499() -> Tstrata_types_Json { __nm_konst(13419667703285003063u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k761cb499", k_strata_kernel_editor_rules_record_rules_3a8d1752_k761cb499__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k81c73bcd__nm_init() -> Arc<String> {
return Arc::new(String::from("unique"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k81c73bcd() -> Arc<String> { __nm_konst(1406778516458817024u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k81c73bcd", k_strata_kernel_editor_rules_record_rules_3a8d1752_k81c73bcd__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k8b77c7b2__nm_init() -> Arc<String> {
return Arc::new(String::from("field"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k8b77c7b2() -> Arc<String> { __nm_konst(13226696086176369658u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k8b77c7b2", k_strata_kernel_editor_rules_record_rules_3a8d1752_k8b77c7b2__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k8b85b107__nm_init() -> Arc<String> {
return Arc::new(String::from("constraints"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k8b85b107() -> Arc<String> { __nm_konst(2222376032497389551u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k8b85b107", k_strata_kernel_editor_rules_record_rules_3a8d1752_k8b85b107__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k9298d325__nm_init() -> Arc<String> {
return Arc::new(String::from("sets"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k9298d325() -> Arc<String> { __nm_konst(11301957716564134180u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k9298d325", k_strata_kernel_editor_rules_record_rules_3a8d1752_k9298d325__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k9464541a__nm_init() -> Tstd_Option_3ee93bd4 {
return Tstd_Option_3ee93bd4 { v: Arc::new(__nm_Tstd_Option_3ee93bd4::C0) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k9464541a() -> Tstd_Option_3ee93bd4 { __nm_konst(5664794997259986488u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k9464541a", k_strata_kernel_editor_rules_record_rules_3a8d1752_k9464541a__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k94c88bc3__nm_init() -> Arc<String> {
return Arc::new(String::from("workflows"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_k94c88bc3() -> Arc<String> { __nm_konst(10818832637535298241u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_k94c88bc3", k_strata_kernel_editor_rules_record_rules_3a8d1752_k94c88bc3__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kb13cedf9__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kb13cedf9() -> Arc<String> { __nm_konst(4907269252567122433u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_kb13cedf9", k_strata_kernel_editor_rules_record_rules_3a8d1752_kb13cedf9__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kc3b70180__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kc3b70180() -> Arc<String> { __nm_konst(1223663496635709255u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_kc3b70180", k_strata_kernel_editor_rules_record_rules_3a8d1752_kc3b70180__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kc643f265__nm_init() -> Arc<Vec<Tstrata_types_Json>> {
return Arc::new(Vec::<Tstrata_types_Json>::new());
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kc643f265() -> Arc<Vec<Tstrata_types_Json>> { __nm_konst(2118142844127541743u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_kc643f265", k_strata_kernel_editor_rules_record_rules_3a8d1752_kc643f265__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kc6a9ce6d__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("emoji")))) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kc6a9ce6d() -> Tstrata_types_Json { __nm_konst(13095770567473531307u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_kc6a9ce6d", k_strata_kernel_editor_rules_record_rules_3a8d1752_kc6a9ce6d__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kc78b86a9__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kc78b86a9() -> Arc<String> { __nm_konst(2581010946136805273u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_kc78b86a9", k_strata_kernel_editor_rules_record_rules_3a8d1752_kc78b86a9__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kcb8d4970__nm_init() -> Arc<String> {
return Arc::new(String::from("unique_bytes"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kcb8d4970() -> Arc<String> { __nm_konst(2239430332336319039u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_kcb8d4970", k_strata_kernel_editor_rules_record_rules_3a8d1752_kcb8d4970__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kcf9938c5__nm_init() -> Arc<String> {
return Arc::new(String::from("default_server_decides"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kcf9938c5() -> Arc<String> { __nm_konst(11513295586673916010u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_kcf9938c5", k_strata_kernel_editor_rules_record_rules_3a8d1752_kcf9938c5__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kdf3fc636__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kdf3fc636() -> Arc<String> { __nm_konst(2313796111608969545u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_kdf3fc636", k_strata_kernel_editor_rules_record_rules_3a8d1752_kdf3fc636__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_ke3f0483a__nm_init() -> Arc<String> {
return Arc::new(String::from("guard"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_ke3f0483a() -> Arc<String> { __nm_konst(11386156093591003550u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_ke3f0483a", k_strata_kernel_editor_rules_record_rules_3a8d1752_ke3f0483a__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_ke4291cc5__nm_init() -> Arc<String> {
return Arc::new(String::from("type_name"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_ke4291cc5() -> Arc<String> { __nm_konst(6730514404308174166u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_ke4291cc5", k_strata_kernel_editor_rules_record_rules_3a8d1752_ke4291cc5__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_ke6be4830__nm_init() -> Arc<String> {
return Arc::new(String::from("type"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_ke6be4830() -> Arc<String> { __nm_konst(16801785466920997717u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_ke6be4830", k_strata_kernel_editor_rules_record_rules_3a8d1752_ke6be4830__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kefbbaedb__nm_init() -> Arc<String> {
return Arc::new(String::from("transitions"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kefbbaedb() -> Arc<String> { __nm_konst(13643248586339171942u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_kefbbaedb", k_strata_kernel_editor_rules_record_rules_3a8d1752_kefbbaedb__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kf2757b9c__nm_init() -> Arc<String> {
return Arc::new(String::from("required"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kf2757b9c() -> Arc<String> { __nm_konst(9823430020860752288u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_kf2757b9c", k_strata_kernel_editor_rules_record_rules_3a8d1752_kf2757b9c__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kf704779e__nm_init() -> Arc<String> {
return Arc::new(String::from("fields"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kf704779e() -> Arc<String> { __nm_konst(15540188548080786148u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_kf704779e", k_strata_kernel_editor_rules_record_rules_3a8d1752_kf704779e__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kf927f077__nm_init() -> Arc<String> {
return Arc::new(String::from("default"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_kf927f077() -> Arc<String> { __nm_konst(15045634369681343957u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_kf927f077", k_strata_kernel_editor_rules_record_rules_3a8d1752_kf927f077__nm_init) }

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_0(mut cp_250: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>>> {
return { let __c0 = cp_250; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>> { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>>>) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_1(mut cp_248: Tstrata_kernel_rules_Lookup, mut cp_249: Tstrata_types_Principal, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>> {
return { let __c0 = cp_248; let __c1 = cp_249; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeDef| -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4> { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>>) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_170(mut a0: Arc<String>) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a0)) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_2(mut cp_245: Tstrata_kernel_rules_Lookup, mut cp_246: Tstrata_types_Principal, mut cp_247: Tstrata_types_Timestamp, mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4> {
return { let __c0 = a0; let __c1 = cp_245; let __c2 = cp_246; let __c3 = cp_247; (Arc::new(move |_a0: Tstd_Option_f8e46209| -> Tstd_Option_3ee93bd4 { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4>) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_221(mut cp_223: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_222: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
t_222 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_222, cp_223, a0);
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_227(mut a0: Tstrata_types_FieldId) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a0.f_0)) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_l_3(mut cp_4: Tstrata_types_ObjectTypeDef, mut cp_5: Tstrata_kernel_rules_Lookup, mut cp_6: Tstrata_types_Principal, mut cp_7: Tstrata_types_Timestamp, mut a0: Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4 {
let mut t_8: Tstd_Option_035f9051 = Tstd_Option_035f9051::__nm_zero();
let mut v_9: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_28: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_29: u8 = 0u8;
let mut t_30: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_34: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_36: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_37: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_39: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_43: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_46: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_50: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_54: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_57: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_60: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_61: Arc<String> = Arc::new(String::new());
let mut v_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_63: u8 = 0u8;
let mut t_64: Arc<String> = Arc::new(String::new());
let mut r_65: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_66: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_67: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_68: Arc<String> = Arc::new(String::new());
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_70: u8 = 0u8;
let mut t_71: u8 = 0u8;
let mut r_72: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_73: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_74: Arc<String> = Arc::new(String::new());
let mut v_75: Tstrata_types_Normalisation = Tstrata_types_Normalisation::__nm_zero();
let mut r_76: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_77: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_78: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_79: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_80: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_81: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_82: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_85: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_86: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_87: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_88: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Big = Big::default();
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_93: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Big = Big::default();
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_98: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Big = Big::default();
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_103: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Big = Big::default();
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_108: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_109: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_110: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<Vec<Tstrata_types_ConstraintDef>> = Arc::new(Vec::new());
let mut t_113: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_114: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_115: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_116: u64 = 0u64;
let mut t_117: u64 = 0u64;
let mut t_119: u8 = 0u8;
let mut t_120: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_121: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_122: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_123: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_127: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_131: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_134: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_135: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_136: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_137: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_138: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_141: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_142: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_143: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_144: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_145: u64 = 0u64;
let mut t_146: u64 = 0u64;
let mut v_148: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_149: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_150: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_151: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_152: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_153: u8 = 0u8;
let mut t_154: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_155: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_156: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_157: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_158: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_159: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_163: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_167: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_168: Arc<String> = Arc::new(String::new());
let mut t_169: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_171: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_172: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_173: u64 = 0u64;
let mut t_174: u64 = 0u64;
let mut t_176: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_177: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_178: Arc<String> = Arc::new(String::new());
let mut v_179: Arc<String> = Arc::new(String::new());
let mut r_180: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_181: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_184: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_185: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_186: u64 = 0u64;
let mut t_187: u64 = 0u64;
let mut v_189: Arc<String> = Arc::new(String::new());
let mut r_190: u8 = 0u8;
let mut t_191: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_192: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_193: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_194: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_195: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_196: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_197: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_200: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_201: Arc<String> = Arc::new(String::new());
let mut t_202: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_203: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_206: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_207: Arc<String> = Arc::new(String::new());
let mut v_208: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_209: u8 = 0u8;
let mut t_210: Arc<String> = Arc::new(String::new());
let mut r_211: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_212: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_213: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_214: Arc<String> = Arc::new(String::new());
let mut v_215: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_216: u8 = 0u8;
let mut t_217: u8 = 0u8;
let mut r_218: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_219: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_220: Arc<String> = Arc::new(String::new());
let mut t_224: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_225: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_226: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_228: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_229: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_230: u64 = 0u64;
let mut t_231: u64 = 0u64;
let mut t_233: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_234: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_235: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_236: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_237: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_238: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_239: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_240: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_241: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_242: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_243: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_244: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
t_8 = k_strata_kernel_editor_rules_readable_fiel_9a62f498_u(cp_5.clone(), cp_6, cp_7, cp_4.clone(), a0.clone());
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_035f9051::C0 => {
r_244 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k9464541a();
}
__nm_Tstd_Option_035f9051::C1(__f0) => {
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_std_map_empty_0cbb3f3c();
t_16 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kdf3fc636();
t_17 = cp_4.f_0.f_0.clone();
t_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_17)) };
t_19 = k_std_map_insert_a965dc39_u(t_14, t_15, t_16, t_18);
t_20 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kf704779e();
t_21 = k_std_map_values_e3472a93(cp_4.f_2);
t_22 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kc643f265();
t_23 = t_22;
t_25 = 0u64;
t_26 = (t_21.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = t_21[__nm_ix(t_25)].clone();
t_28 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_29 = k_std_set_has_f402d93c_u(t_28, v_9.clone(), t_24.f_0.clone());
if (t_29) != 0 {
t_30 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_33 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_34 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_35 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_36 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_37 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_38 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_39 = k_std_map_empty_0cbb3f3c();
t_40 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kc3b70180();
t_41 = t_24.f_0.f_0;
t_42 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_41)) };
t_43 = k_std_map_insert_a965dc39_u(t_38, t_39, t_40, t_42);
t_44 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kc78b86a9();
t_45 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_24.f_1)) };
t_46 = k_std_map_insert_a965dc39_u(t_37, t_43, t_44, t_45);
t_47 = k_strata_kernel_editor_rules_record_rules_3a8d1752_ke6be4830();
t_48 = k_strata_kernel_editor_rules_shape_68a48684(t_24.f_2.clone());
t_49 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_48)) };
t_50 = k_std_map_insert_a965dc39_u(t_36, t_46, t_47, t_49);
t_51 = k_strata_kernel_editor_rules_record_rules_3a8d1752_ke4291cc5();
t_52 = k_strata_kernel_types_FieldType_name_f8696b0f(t_24.f_2);
t_53 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_52)) };
t_54 = k_std_map_insert_a965dc39_u(t_35, t_50, t_51, t_53);
t_55 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kf2757b9c();
t_56 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_24.f_3)) };
t_57 = k_std_map_insert_a965dc39_u(t_34, t_54, t_55, t_56);
t_58 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k81c73bcd();
t_59 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_24.f_4)) };
t_60 = k_std_map_insert_a965dc39_u(t_33, t_57, t_58, t_59);
t_61 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kf927f077();
{ let __nm_s = t_24.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_66 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k761cb499();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_62 = __f0.clone();
t_63 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_62.clone(), v_9.clone());
if (t_63) != 0 {
t_64 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_62);
r_65 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_64)) };
} else {
r_65 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k761cb499();
}
r_66 = r_65;
}
_ => {
__nm_trap();
}
}
}
t_67 = k_std_map_insert_a965dc39_u(t_32, t_60, t_61, r_66);
t_68 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kcf9938c5();
{ let __nm_s = t_24.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_72 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k0604a3a8();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_69 = __f0;
t_70 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_69, v_9.clone());
t_71 = ((t_70) ^ (1u8));
r_72 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_71)) };
}
_ => {
__nm_trap();
}
}
}
t_73 = k_std_map_insert_a965dc39_u(t_31, t_67, t_68, r_72);
t_74 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k59a312f8();
{ let __nm_s = t_24.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_256324a5::C0 => {
r_77 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k761cb499();
}
__nm_Tstd_Option_256324a5::C1(__f0) => {
v_75 = __f0;
{ let __nm_s = v_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Normalisation::C0 => {
r_76 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k18fe57aa();
}
__nm_Tstrata_types_Normalisation::C1 => {
r_76 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kc6a9ce6d();
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
t_78 = k_std_map_insert_a965dc39_u(t_30, t_73, t_74, r_77);
t_79 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_78)) };
r_80 = { let mut __t = t_23; let __v = t_79; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
} else {
r_80 = t_23;
}
t_23 = r_80;
t_25 = (t_25).wrapping_add(1u64);
}
t_81 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_23)) };
t_82 = k_std_map_insert_a965dc39_u(t_13, t_19, t_20, t_81);
t_83 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k5ae916b8();
t_84 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_85 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_86 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_87 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_88 = k_std_map_empty_0cbb3f3c();
t_89 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k16384fdf();
t_90 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_91 = __nm_bdec(t_90);
t_92 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_91)) };
t_93 = k_std_map_insert_a965dc39_u(t_87, t_88, t_89, t_92);
t_94 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k4107dd48();
t_95 = k_strata_kernel_limits_MAX_LIST_LEN_6cffaf8e(0u8);
t_96 = __nm_bdec(t_95);
t_97 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_96)) };
t_98 = k_std_map_insert_a965dc39_u(t_86, t_93, t_94, t_97);
t_99 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kcb8d4970();
t_100 = k_strata_kernel_limits_MAX_UNIQUE_BYTES_068b4933(0u8);
t_101 = __nm_bdec(t_100);
t_102 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_101)) };
t_103 = k_std_map_insert_a965dc39_u(t_85, t_98, t_99, t_102);
t_104 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k635b0abd();
t_105 = k_strata_kernel_limits_MAX_RECORD_BYTES_71423516(0u8);
t_106 = __nm_bdec(t_105);
t_107 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_106)) };
t_108 = k_std_map_insert_a965dc39_u(t_84, t_103, t_104, t_107);
t_109 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_108)) };
t_110 = k_std_map_insert_a965dc39_u(t_12, t_82, t_83, t_109);
t_111 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k8b85b107();
t_112 = k_std_map_values_8ee93d36(cp_4.f_3);
t_113 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kc643f265();
t_114 = t_113;
t_116 = 0u64;
t_117 = (t_112.len() as u64);
'l_L_118: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_116) >= (t_117)) as u8)) != 0 {
break 'l_L_118;
} else {
}
t_115 = t_112[__nm_ix(t_116)].clone();
t_119 = k_strata_kernel_editor_rules_sendable_de5bc143_u(t_115.f_1.clone(), v_9.clone());
if (t_119) != 0 {
t_120 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_121 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_122 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_123 = k_std_map_empty_0cbb3f3c();
t_124 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kc3b70180();
t_125 = t_115.f_0.f_0;
t_126 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_125)) };
t_127 = k_std_map_insert_a965dc39_u(t_122, t_123, t_124, t_126);
t_128 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k5698c1a1();
t_129 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_115.f_1);
t_130 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_129)) };
t_131 = k_std_map_insert_a965dc39_u(t_121, t_127, t_128, t_130);
t_132 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k61150ed8();
t_133 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_115.f_2)) };
t_134 = k_std_map_insert_a965dc39_u(t_120, t_131, t_132, t_133);
t_135 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_134)) };
r_136 = { let mut __t = t_114; let __v = t_135; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
} else {
r_136 = t_114;
}
t_114 = r_136;
t_116 = (t_116).wrapping_add(1u64);
}
t_137 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_114)) };
t_138 = k_std_map_insert_a965dc39_u(t_11, t_110, t_111, t_137);
t_139 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k94c88bc3();
t_140 = cp_5.f_0.f_5;
t_141 = k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(t_140, cp_4.f_0);
t_142 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kc643f265();
t_143 = t_142;
t_145 = 0u64;
t_146 = (t_141.len() as u64);
'l_L_147: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_145) >= (t_146)) as u8)) != 0 {
break 'l_L_147;
} else {
}
t_144 = t_141[__nm_ix(t_145)].clone();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_150 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k498ab13d();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_148 = __f0.clone();
t_149 = k_strata_kernel_state_Record_get_4ef205d7_u(v_148, t_144.f_2.clone());
r_150 = k_strata_kernel_types_Value_as_str_0cf6370d(t_149);
}
_ => {
__nm_trap();
}
}
}
x_151 = r_150;
t_152 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_153 = k_std_set_has_f402d93c_u(t_152, v_9.clone(), t_144.f_2.clone());
if (t_153) != 0 {
t_154 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_155 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_156 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_157 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_158 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_159 = k_std_map_empty_0cbb3f3c();
t_160 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kc3b70180();
t_161 = t_144.f_0.f_0;
t_162 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_161)) };
t_163 = k_std_map_insert_a965dc39_u(t_158, t_159, t_160, t_162);
t_164 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k8b77c7b2();
t_165 = t_144.f_2.f_0;
t_166 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_165)) };
t_167 = k_std_map_insert_a965dc39_u(t_157, t_163, t_164, t_166);
t_168 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k2e8632f1();
t_169 = k_std_set_elements_d9bfcab4(t_144.f_3);
t_171 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_170(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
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
t_177 = k_std_map_insert_a965dc39_u(t_156, t_167, t_168, t_176);
t_178 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k75f01159();
{ let __nm_s = x_151.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_180 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k761cb499();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_179 = __f0.clone();
r_180 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_179)) };
}
_ => {
__nm_trap();
}
}
}
t_181 = k_std_map_insert_a965dc39_u(t_155, t_177, t_178, r_180);
t_182 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kefbbaedb();
t_183 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kc643f265();
t_184 = t_183;
t_186 = 0u64;
t_187 = (t_144.f_4.len() as u64);
'l_L_188: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_186) >= (t_187)) as u8)) != 0 {
break 'l_L_188;
} else {
}
t_185 = t_144.f_4[__nm_ix(t_186)].clone();
{ let __nm_s = x_151.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_190 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_189 = __f0.clone();
r_190 = __nm_seq(&*{t_185.f_1.clone()}, &*{v_189});
}
_ => {
__nm_trap();
}
}
}
if (r_190) != 0 {
t_191 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_192 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_193 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_194 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_195 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_196 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_197 = k_std_map_empty_0cbb3f3c();
t_198 = k_strata_kernel_editor_rules_record_rules_3a8d1752_kb13cedf9();
t_199 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_185.f_0)) };
t_200 = k_std_map_insert_a965dc39_u(t_196, t_197, t_198, t_199);
t_201 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k3deef430();
t_202 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_185.f_1)) };
t_203 = k_std_map_insert_a965dc39_u(t_195, t_200, t_201, t_202);
t_204 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k629e0d0a();
t_205 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_185.f_2)) };
t_206 = k_std_map_insert_a965dc39_u(t_194, t_203, t_204, t_205);
t_207 = k_strata_kernel_editor_rules_record_rules_3a8d1752_ke3f0483a();
{ let __nm_s = t_185.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_212 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k761cb499();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_208 = __f0.clone();
t_209 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_208.clone(), v_9.clone());
if (t_209) != 0 {
t_210 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_208);
r_211 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_210)) };
} else {
r_211 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k761cb499();
}
r_212 = r_211;
}
_ => {
__nm_trap();
}
}
}
t_213 = k_std_map_insert_a965dc39_u(t_193, t_206, t_207, r_212);
t_214 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k18662dd1();
{ let __nm_s = t_185.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_218 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k0604a3a8();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_215 = __f0;
t_216 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_215, v_9.clone());
t_217 = ((t_216) ^ (1u8));
r_218 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_217)) };
}
_ => {
__nm_trap();
}
}
}
t_219 = k_std_map_insert_a965dc39_u(t_192, t_213, t_214, r_218);
t_220 = k_strata_kernel_editor_rules_record_rules_3a8d1752_k9298d325();
t_224 = { let __c0 = v_9.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_221(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_225 = k_std_map_keys_3954ef05(t_185.f_4);
t_226 = k_std_array_filter_39d6e810_u(t_224, t_225);
t_228 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_editor_rules_record_rules_3a8d1752_l_227(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_229 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_230 = 0u64;
t_231 = (t_226.len() as u64);
'l_L_232: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_230) >= (t_231)) as u8)) != 0 {
break 'l_L_232;
} else {
}
{ let __v = (&*(t_228.clone()))(t_226[__nm_ix(t_230)].clone()); __nm_push("strata.kernel.editor_rules.record_rules", &mut t_229, __v); }
t_230 = (t_230).wrapping_add(1u64);
}
t_233 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_229)) };
t_234 = k_std_map_insert_a965dc39_u(t_191, t_219, t_220, t_233);
t_235 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_234)) };
r_236 = { let mut __t = t_184; let __v = t_235; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
} else {
r_236 = t_184;
}
t_184 = r_236;
t_186 = (t_186).wrapping_add(1u64);
}
t_237 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_184)) };
t_238 = k_std_map_insert_a965dc39_u(t_154, t_181, t_182, t_237);
t_239 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_238)) };
r_240 = { let mut __t = t_143; let __v = t_239; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
} else {
r_240 = t_143;
}
t_143 = r_240;
t_145 = (t_145).wrapping_add(1u64);
}
t_241 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_143)) };
t_242 = k_std_map_insert_a965dc39_u(t_10, t_138, t_139, t_241);
t_243 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_242)) };
r_244 = Tstd_Option_3ee93bd4 { v: Arc::new(__nm_Tstd_Option_3ee93bd4::C1(t_243)) };
}
_ => {
__nm_trap();
}
}
}
return r_244;
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_ObjectTypeDef, mut a4: Tstd_Option_f8e46209) -> Tstd_Option_3ee93bd4 {
let mut t_0: Tstd_Option_035f9051 = Tstd_Option_035f9051::__nm_zero();
let mut v_1: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_21: u8 = 0u8;
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_23: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_24: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_28: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_29: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_30: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_38: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_42: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_46: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_49: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_52: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_53: Arc<String> = Arc::new(String::new());
let mut v_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_55: u8 = 0u8;
let mut t_56: Arc<String> = Arc::new(String::new());
let mut r_57: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_58: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_59: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_60: Arc<String> = Arc::new(String::new());
let mut v_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_62: u8 = 0u8;
let mut t_63: u8 = 0u8;
let mut r_64: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_65: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_66: Arc<String> = Arc::new(String::new());
let mut v_67: Tstrata_types_Normalisation = Tstrata_types_Normalisation::__nm_zero();
let mut r_68: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_69: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_70: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_71: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_72: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_73: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_74: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_77: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_78: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_79: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_80: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Big = Big::default();
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_85: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Big = Big::default();
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_90: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Big = Big::default();
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_95: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Big = Big::default();
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_100: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_101: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_102: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<Vec<Tstrata_types_ConstraintDef>> = Arc::new(Vec::new());
let mut t_105: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_106: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_107: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_108: u64 = 0u64;
let mut t_109: u64 = 0u64;
let mut t_111: u8 = 0u8;
let mut t_112: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_113: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_114: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_115: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_119: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_123: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_126: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_127: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_128: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_129: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_130: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_133: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_134: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_135: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_136: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_137: u64 = 0u64;
let mut t_138: u64 = 0u64;
let mut v_140: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_141: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_142: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_143: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_144: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_145: u8 = 0u8;
let mut t_146: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_147: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_148: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_149: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_150: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_151: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_155: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_159: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_163: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_164: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_165: u64 = 0u64;
let mut t_166: u64 = 0u64;
let mut t_168: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_169: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_170: Arc<String> = Arc::new(String::new());
let mut v_171: Arc<String> = Arc::new(String::new());
let mut r_172: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_173: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_176: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_177: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_178: u64 = 0u64;
let mut t_179: u64 = 0u64;
let mut v_181: Arc<String> = Arc::new(String::new());
let mut r_182: u8 = 0u8;
let mut t_183: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_184: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_185: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_186: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_187: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_188: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_189: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_190: Arc<String> = Arc::new(String::new());
let mut t_191: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_192: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_193: Arc<String> = Arc::new(String::new());
let mut t_194: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_195: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_198: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_199: Arc<String> = Arc::new(String::new());
let mut v_200: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_201: u8 = 0u8;
let mut t_202: Arc<String> = Arc::new(String::new());
let mut r_203: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_204: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_205: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_206: Arc<String> = Arc::new(String::new());
let mut v_207: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_208: u8 = 0u8;
let mut t_209: u8 = 0u8;
let mut r_210: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_211: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_216: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_217: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_218: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_220: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_221: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_222: u64 = 0u64;
let mut t_223: u64 = 0u64;
let mut t_225: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_226: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_227: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_228: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_229: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_230: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_231: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_232: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_233: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_234: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_235: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_236: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
t_0 = k_strata_kernel_editor_rules_readable_fiel_9a62f498_u(a0.clone(), a1, a2, a3.clone(), a4.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_035f9051::C0 => {
r_236 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k4fab7341();
}
__nm_Tstd_Option_035f9051::C1(__f0) => {
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = k_std_map_empty_0cbb3f3c();
t_8 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kde42e58c();
t_9 = a3.f_0.f_0.clone();
t_10 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_9)) };
t_11 = k_std_map_insert_a965dc39_u(t_6, t_7, t_8, t_10);
t_12 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kd68e982e();
t_13 = k_std_map_values_e3472a93(a3.f_2);
t_14 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10d6199e();
t_15 = t_14;
t_17 = 0u64;
t_18 = (t_13.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_13[__nm_ix(t_17)].clone();
t_20 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_21 = k_std_set_has_f402d93c_u(t_20, v_1.clone(), t_16.f_0.clone());
if (t_21) != 0 {
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_24 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_30 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_31 = k_std_map_empty_0cbb3f3c();
t_32 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kaed6bef2();
t_33 = t_16.f_0.f_0;
t_34 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_33)) };
t_35 = k_std_map_insert_a965dc39_u(t_30, t_31, t_32, t_34);
t_36 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kaaef3647();
t_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_16.f_1)) };
t_38 = k_std_map_insert_a965dc39_u(t_29, t_35, t_36, t_37);
t_39 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_ke4902b57();
t_40 = k_strata_kernel_editor_rules_shape_68a48684(t_16.f_2.clone());
t_41 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_40)) };
t_42 = k_std_map_insert_a965dc39_u(t_28, t_38, t_39, t_41);
t_43 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5843e9f7();
t_44 = k_strata_kernel_types_FieldType_name_f8696b0f(t_16.f_2);
t_45 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_44)) };
t_46 = k_std_map_insert_a965dc39_u(t_27, t_42, t_43, t_45);
t_47 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kf0451914();
t_48 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_16.f_3)) };
t_49 = k_std_map_insert_a965dc39_u(t_26, t_46, t_47, t_48);
t_50 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k6907b5b3();
t_51 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_16.f_4)) };
t_52 = k_std_map_insert_a965dc39_u(t_25, t_49, t_50, t_51);
t_53 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k7e747db4();
{ let __nm_s = t_16.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_58 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k01b8210c();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_54 = __f0.clone();
t_55 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_54.clone(), v_1.clone());
if (t_55) != 0 {
t_56 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_54);
r_57 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_56)) };
} else {
r_57 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k01b8210c();
}
r_58 = r_57;
}
_ => {
__nm_trap();
}
}
}
t_59 = k_std_map_insert_a965dc39_u(t_24, t_52, t_53, r_58);
t_60 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kdaabd95f();
{ let __nm_s = t_16.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_64 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k028a44c7();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_61 = __f0;
t_62 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_61, v_1.clone());
t_63 = ((t_62) ^ (1u8));
r_64 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_63)) };
}
_ => {
__nm_trap();
}
}
}
t_65 = k_std_map_insert_a965dc39_u(t_23, t_59, t_60, r_64);
t_66 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_ked187e53();
{ let __nm_s = t_16.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_256324a5::C0 => {
r_69 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k01b8210c();
}
__nm_Tstd_Option_256324a5::C1(__f0) => {
v_67 = __f0;
{ let __nm_s = v_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Normalisation::C0 => {
r_68 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5c479e49();
}
__nm_Tstrata_types_Normalisation::C1 => {
r_68 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k3f92a82d();
}
_ => {
__nm_trap();
}
}
}
r_69 = r_68;
}
_ => {
__nm_trap();
}
}
}
t_70 = k_std_map_insert_a965dc39_u(t_22, t_65, t_66, r_69);
t_71 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_70)) };
r_72 = { let mut __t = t_15; let __v = t_71; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
} else {
r_72 = t_15;
}
t_15 = r_72;
t_17 = (t_17).wrapping_add(1u64);
}
t_73 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_15)) };
t_74 = k_std_map_insert_a965dc39_u(t_5, t_11, t_12, t_73);
t_75 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10fe590a();
t_76 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_77 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_78 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_79 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_80 = k_std_map_empty_0cbb3f3c();
t_81 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kec38ce18();
t_82 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_83 = __nm_bdec(t_82);
t_84 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_83)) };
t_85 = k_std_map_insert_a965dc39_u(t_79, t_80, t_81, t_84);
t_86 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kc51165ff();
t_87 = k_strata_kernel_limits_MAX_LIST_LEN_6cffaf8e(0u8);
t_88 = __nm_bdec(t_87);
t_89 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_88)) };
t_90 = k_std_map_insert_a965dc39_u(t_78, t_85, t_86, t_89);
t_91 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_ka0106f0d();
t_92 = k_strata_kernel_limits_MAX_UNIQUE_BYTES_068b4933(0u8);
t_93 = __nm_bdec(t_92);
t_94 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_93)) };
t_95 = k_std_map_insert_a965dc39_u(t_77, t_90, t_91, t_94);
t_96 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k27e0607e();
t_97 = k_strata_kernel_limits_MAX_RECORD_BYTES_71423516(0u8);
t_98 = __nm_bdec(t_97);
t_99 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_98)) };
t_100 = k_std_map_insert_a965dc39_u(t_76, t_95, t_96, t_99);
t_101 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_100)) };
t_102 = k_std_map_insert_a965dc39_u(t_4, t_74, t_75, t_101);
t_103 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kc36059f1();
t_104 = k_std_map_values_8ee93d36(a3.f_3);
t_105 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10d6199e();
t_106 = t_105;
t_108 = 0u64;
t_109 = (t_104.len() as u64);
'l_L_110: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_108) >= (t_109)) as u8)) != 0 {
break 'l_L_110;
} else {
}
t_107 = t_104[__nm_ix(t_108)].clone();
t_111 = k_strata_kernel_editor_rules_sendable_de5bc143_u(t_107.f_1.clone(), v_1.clone());
if (t_111) != 0 {
t_112 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_113 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_114 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_115 = k_std_map_empty_0cbb3f3c();
t_116 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kaed6bef2();
t_117 = t_107.f_0.f_0;
t_118 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_117)) };
t_119 = k_std_map_insert_a965dc39_u(t_114, t_115, t_116, t_118);
t_120 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k2d7abc3f();
t_121 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_107.f_1);
t_122 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_121)) };
t_123 = k_std_map_insert_a965dc39_u(t_113, t_119, t_120, t_122);
t_124 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k7bcd01ff();
t_125 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_107.f_2)) };
t_126 = k_std_map_insert_a965dc39_u(t_112, t_123, t_124, t_125);
t_127 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_126)) };
r_128 = { let mut __t = t_106; let __v = t_127; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
} else {
r_128 = t_106;
}
t_106 = r_128;
t_108 = (t_108).wrapping_add(1u64);
}
t_129 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_106)) };
t_130 = k_std_map_insert_a965dc39_u(t_3, t_102, t_103, t_129);
t_131 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k48159170();
t_132 = a0.f_0.f_5;
t_133 = k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(t_132, a3.f_0);
t_134 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10d6199e();
t_135 = t_134;
t_137 = 0u64;
t_138 = (t_133.len() as u64);
'l_L_139: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_137) >= (t_138)) as u8)) != 0 {
break 'l_L_139;
} else {
}
t_136 = t_133[__nm_ix(t_137)].clone();
{ let __nm_s = a4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_142 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k40f651a7();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_140 = __f0.clone();
t_141 = k_strata_kernel_state_Record_get_4ef205d7_u(v_140, t_136.f_2.clone());
r_142 = k_strata_kernel_types_Value_as_str_0cf6370d(t_141);
}
_ => {
__nm_trap();
}
}
}
x_143 = r_142;
t_144 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_145 = k_std_set_has_f402d93c_u(t_144, v_1.clone(), t_136.f_2.clone());
if (t_145) != 0 {
t_146 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_147 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_148 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_149 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_150 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_151 = k_std_map_empty_0cbb3f3c();
t_152 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kaed6bef2();
t_153 = t_136.f_0.f_0;
t_154 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_153)) };
t_155 = k_std_map_insert_a965dc39_u(t_150, t_151, t_152, t_154);
t_156 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5cdc364d();
t_157 = t_136.f_2.f_0;
t_158 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_157)) };
t_159 = k_std_map_insert_a965dc39_u(t_149, t_155, t_156, t_158);
t_160 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kc9ea91f0();
t_161 = k_std_set_elements_d9bfcab4(t_136.f_3);
t_163 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_editor_rules_record_rules_3a8d1752_u_l_162(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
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
t_169 = k_std_map_insert_a965dc39_u(t_148, t_159, t_160, t_168);
t_170 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5ea19dd5();
{ let __nm_s = x_143.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_172 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k01b8210c();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_171 = __f0.clone();
r_172 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_171)) };
}
_ => {
__nm_trap();
}
}
}
t_173 = k_std_map_insert_a965dc39_u(t_147, t_169, t_170, r_172);
t_174 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k7c8741ad();
t_175 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10d6199e();
t_176 = t_175;
t_178 = 0u64;
t_179 = (t_136.f_4.len() as u64);
'l_L_180: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_178) >= (t_179)) as u8)) != 0 {
break 'l_L_180;
} else {
}
t_177 = t_136.f_4[__nm_ix(t_178)].clone();
{ let __nm_s = x_143.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_182 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_181 = __f0.clone();
r_182 = __nm_seq(&*{t_177.f_1.clone()}, &*{v_181});
}
_ => {
__nm_trap();
}
}
}
if (r_182) != 0 {
t_183 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_184 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_185 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_186 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_187 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_188 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_189 = k_std_map_empty_0cbb3f3c();
t_190 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k97503f13();
t_191 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_177.f_0)) };
t_192 = k_std_map_insert_a965dc39_u(t_188, t_189, t_190, t_191);
t_193 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kfc948df2();
t_194 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_177.f_1)) };
t_195 = k_std_map_insert_a965dc39_u(t_187, t_192, t_193, t_194);
t_196 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k09999d7e();
t_197 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_177.f_2)) };
t_198 = k_std_map_insert_a965dc39_u(t_186, t_195, t_196, t_197);
t_199 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kd478b55d();
{ let __nm_s = t_177.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_204 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k01b8210c();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_200 = __f0.clone();
t_201 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_200.clone(), v_1.clone());
if (t_201) != 0 {
t_202 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_200);
r_203 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_202)) };
} else {
r_203 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k01b8210c();
}
r_204 = r_203;
}
_ => {
__nm_trap();
}
}
}
t_205 = k_std_map_insert_a965dc39_u(t_185, t_198, t_199, r_204);
t_206 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k423c2af7();
{ let __nm_s = t_177.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_210 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k028a44c7();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_207 = __f0;
t_208 = k_strata_kernel_editor_rules_sendable_de5bc143_u(v_207, v_1.clone());
t_209 = ((t_208) ^ (1u8));
r_210 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_209)) };
}
_ => {
__nm_trap();
}
}
}
t_211 = k_std_map_insert_a965dc39_u(t_184, t_205, t_206, r_210);
t_212 = k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kda652000();
t_216 = { let __c0 = v_1.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_editor_rules_record_rules_3a8d1752_u_l_213(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_217 = k_std_map_keys_3954ef05(t_177.f_4);
t_218 = k_std_array_filter_39d6e810_u(t_216, t_217);
t_220 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_editor_rules_record_rules_3a8d1752_u_l_219(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_221 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_222 = 0u64;
t_223 = (t_218.len() as u64);
'l_L_224: loop {
__nm_tick("strata.kernel.editor_rules.record_rules");
if ((((t_222) >= (t_223)) as u8)) != 0 {
break 'l_L_224;
} else {
}
{ let __v = (&*(t_220.clone()))(t_218[__nm_ix(t_222)].clone()); __nm_push("strata.kernel.editor_rules.record_rules", &mut t_221, __v); }
t_222 = (t_222).wrapping_add(1u64);
}
t_225 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_221)) };
t_226 = k_std_map_insert_a965dc39_u(t_183, t_211, t_212, t_225);
t_227 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_226)) };
r_228 = { let mut __t = t_176; let __v = t_227; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
} else {
r_228 = t_176;
}
t_176 = r_228;
t_178 = (t_178).wrapping_add(1u64);
}
t_229 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_176)) };
t_230 = k_std_map_insert_a965dc39_u(t_146, t_173, t_174, t_229);
t_231 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_230)) };
r_232 = { let mut __t = t_135; let __v = t_231; __nm_push("strata.kernel.editor_rules.record_rules", &mut __t, __v); __t };
} else {
r_232 = t_135;
}
t_135 = r_232;
t_137 = (t_137).wrapping_add(1u64);
}
t_233 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_135)) };
t_234 = k_std_map_insert_a965dc39_u(t_2, t_130, t_131, t_233);
t_235 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_234)) };
r_236 = Tstd_Option_3ee93bd4 { v: Arc::new(__nm_Tstd_Option_3ee93bd4::C1(t_235)) };
}
_ => {
__nm_trap();
}
}
}
return r_236;
}

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k01b8210c__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k01b8210c() -> Tstrata_types_Json { __nm_konst(4951129998678778153u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k01b8210c", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k01b8210c__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k028a44c7__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(0u8)) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k028a44c7() -> Tstrata_types_Json { __nm_konst(3316004928016305515u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k028a44c7", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k028a44c7__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k09999d7e__nm_init() -> Arc<String> {
return Arc::new(String::from("to"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k09999d7e() -> Arc<String> { __nm_konst(10165295271400843841u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k09999d7e", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k09999d7e__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10d6199e__nm_init() -> Arc<Vec<Tstrata_types_Json>> {
return Arc::new(Vec::<Tstrata_types_Json>::new());
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10d6199e() -> Arc<Vec<Tstrata_types_Json>> { __nm_konst(15822467858927472656u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10d6199e", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10d6199e__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10fe590a__nm_init() -> Arc<String> {
return Arc::new(String::from("limits"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10fe590a() -> Arc<String> { __nm_konst(7134168800318524814u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10fe590a", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k10fe590a__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k27e0607e__nm_init() -> Arc<String> {
return Arc::new(String::from("record_bytes"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k27e0607e() -> Arc<String> { __nm_konst(5085521231044377350u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k27e0607e", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k27e0607e__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k2d7abc3f__nm_init() -> Arc<String> {
return Arc::new(String::from("rule"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k2d7abc3f() -> Arc<String> { __nm_konst(5814512521119300824u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k2d7abc3f", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k2d7abc3f__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k3f92a82d__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("emoji")))) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k3f92a82d() -> Tstrata_types_Json { __nm_konst(8214792914126207767u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k3f92a82d", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k3f92a82d__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k40f651a7__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k40f651a7() -> Tstd_Option_ac72a09a { __nm_konst(1898635543148142694u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k40f651a7", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k40f651a7__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k423c2af7__nm_init() -> Arc<String> {
return Arc::new(String::from("server_decides"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k423c2af7() -> Arc<String> { __nm_konst(7487584173568840385u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k423c2af7", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k423c2af7__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k48159170__nm_init() -> Arc<String> {
return Arc::new(String::from("workflows"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k48159170() -> Arc<String> { __nm_konst(6582929774866059428u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k48159170", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k48159170__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k4fab7341__nm_init() -> Tstd_Option_3ee93bd4 {
return Tstd_Option_3ee93bd4 { v: Arc::new(__nm_Tstd_Option_3ee93bd4::C0) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k4fab7341() -> Tstd_Option_3ee93bd4 { __nm_konst(11712870767219622264u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k4fab7341", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k4fab7341__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5843e9f7__nm_init() -> Arc<String> {
return Arc::new(String::from("type_name"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5843e9f7() -> Arc<String> { __nm_konst(8028101063967509841u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5843e9f7", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5843e9f7__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5c479e49__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("nfc")))) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5c479e49() -> Tstrata_types_Json { __nm_konst(14416566443059122453u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5c479e49", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5c479e49__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5cdc364d__nm_init() -> Arc<String> {
return Arc::new(String::from("field"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5cdc364d() -> Arc<String> { __nm_konst(15510291305243406567u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5cdc364d", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5cdc364d__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5ea19dd5__nm_init() -> Arc<String> {
return Arc::new(String::from("state"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5ea19dd5() -> Arc<String> { __nm_konst(9029236650801432403u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5ea19dd5", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k5ea19dd5__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k6907b5b3__nm_init() -> Arc<String> {
return Arc::new(String::from("unique"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k6907b5b3() -> Arc<String> { __nm_konst(4861208358965612987u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k6907b5b3", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k6907b5b3__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k7bcd01ff__nm_init() -> Arc<String> {
return Arc::new(String::from("message"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k7bcd01ff() -> Arc<String> { __nm_konst(13442311576427922620u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k7bcd01ff", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k7bcd01ff__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k7c8741ad__nm_init() -> Arc<String> {
return Arc::new(String::from("transitions"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k7c8741ad() -> Arc<String> { __nm_konst(8702187137567942413u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k7c8741ad", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k7c8741ad__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k7e747db4__nm_init() -> Arc<String> {
return Arc::new(String::from("default"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k7e747db4() -> Arc<String> { __nm_konst(10361653224790321733u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k7e747db4", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k7e747db4__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k97503f13__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k97503f13() -> Arc<String> { __nm_konst(7095551482869132480u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k97503f13", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_k97503f13__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_ka0106f0d__nm_init() -> Arc<String> {
return Arc::new(String::from("unique_bytes"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_ka0106f0d() -> Arc<String> { __nm_konst(776887444727923929u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_ka0106f0d", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_ka0106f0d__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kaaef3647__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kaaef3647() -> Arc<String> { __nm_konst(13509669096258586507u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kaaef3647", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kaaef3647__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kaed6bef2__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kaed6bef2() -> Arc<String> { __nm_konst(2479031744863058413u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kaed6bef2", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kaed6bef2__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kc36059f1__nm_init() -> Arc<String> {
return Arc::new(String::from("constraints"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kc36059f1() -> Arc<String> { __nm_konst(11339676060324074270u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kc36059f1", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kc36059f1__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kc51165ff__nm_init() -> Arc<String> {
return Arc::new(String::from("list_items"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kc51165ff() -> Arc<String> { __nm_konst(15181583443329609215u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kc51165ff", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kc51165ff__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kc9ea91f0__nm_init() -> Arc<String> {
return Arc::new(String::from("initial"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kc9ea91f0() -> Arc<String> { __nm_konst(984402880847494262u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kc9ea91f0", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kc9ea91f0__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kd478b55d__nm_init() -> Arc<String> {
return Arc::new(String::from("guard"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kd478b55d() -> Arc<String> { __nm_konst(2603644177583657970u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kd478b55d", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kd478b55d__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kd68e982e__nm_init() -> Arc<String> {
return Arc::new(String::from("fields"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kd68e982e() -> Arc<String> { __nm_konst(17663806411830162027u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kd68e982e", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kd68e982e__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kda652000__nm_init() -> Arc<String> {
return Arc::new(String::from("sets"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kda652000() -> Arc<String> { __nm_konst(12175955014752246443u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kda652000", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kda652000__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kdaabd95f__nm_init() -> Arc<String> {
return Arc::new(String::from("default_server_decides"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kdaabd95f() -> Arc<String> { __nm_konst(1315034507654691693u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kdaabd95f", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kdaabd95f__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kde42e58c__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kde42e58c() -> Arc<String> { __nm_konst(13956330351855402678u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kde42e58c", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kde42e58c__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_ke4902b57__nm_init() -> Arc<String> {
return Arc::new(String::from("type"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_ke4902b57() -> Arc<String> { __nm_konst(2326260079876166123u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_ke4902b57", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_ke4902b57__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kec38ce18__nm_init() -> Arc<String> {
return Arc::new(String::from("string_bytes"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kec38ce18() -> Arc<String> { __nm_konst(659973086997405394u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kec38ce18", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kec38ce18__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_ked187e53__nm_init() -> Arc<String> {
return Arc::new(String::from("normalise"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_ked187e53() -> Arc<String> { __nm_konst(14572570901550571784u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_ked187e53", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_ked187e53__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kf0451914__nm_init() -> Arc<String> {
return Arc::new(String::from("required"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kf0451914() -> Arc<String> { __nm_konst(386199925772249059u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kf0451914", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kf0451914__nm_init) }

fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kfc948df2__nm_init() -> Arc<String> {
return Arc::new(String::from("from"));
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kfc948df2() -> Arc<String> { __nm_konst(4321402188781105695u64, "k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kfc948df2", k_strata_kernel_editor_rules_record_rules_3a8d1752_u_kfc948df2__nm_init) }

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_l_162(mut a0: Arc<String>) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a0)) };
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_l_213(mut cp_215: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_214: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
t_214 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_214, cp_215, a0);
}

pub fn k_strata_kernel_editor_rules_record_rules_3a8d1752_u_l_219(mut a0: Tstrata_types_FieldId) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a0.f_0)) };
}

pub fn k_strata_kernel_editor_rules_sendable_de5bc143_u(mut a0: Tstrata_types_Expr, mut a1: Tstd_Set_9f8c6afd) -> u8 {
let mut t_0: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_1: Tstd_Tuple2_a8262514 = Tstd_Tuple2_a8262514::__nm_zero();
let mut t_30: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_32: u8 = 0u8;
t_0 = k_std_set_empty_f00da84b();
x_1 = k_strata_kernel_editor_rules_reads_bb6be6ee_u(a0, t_0);
t_30 = { let __c0 = a1; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_editor_rules_sendable_de5bc143_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_31 = k_std_set_elements_d9bfcab4(x_1.f_1);
t_32 = k_std_array_all_bb915751_u(t_30, t_31);
return ((x_1.f_0) & (t_32));
}

fn k_strata_kernel_editor_rules_sendable_de5bc143_u_k4926301a__nm_init() -> Arc<String> {
return Arc::new(String::from("$"));
}

pub fn k_strata_kernel_editor_rules_sendable_de5bc143_u_k4926301a() -> Arc<String> { __nm_konst(4619671926485521636u64, "k_strata_kernel_editor_rules_sendable_de5bc143_u_k4926301a", k_strata_kernel_editor_rules_sendable_de5bc143_u_k4926301a__nm_init) }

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

pub fn k_strata_kernel_editor_rules_sendable_de5bc143_u_l_2(mut cp_26: Tstd_Set_9f8c6afd, mut a0: Arc<String>) -> u8 {
let mut t_3: Arc<String> = Arc::new(String::new());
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
t_3 = k_strata_kernel_editor_rules_sendable_de5bc143_u_k4926301a();
t_4 = k_std_str_starts_with_27c40306_u(a0.clone(), t_3);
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

pub fn k_strata_kernel_editor_rules_shape_68a48684(mut a0: Tstrata_types_FieldType) -> Arc<String> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = k_strata_kernel_editor_rules_shape_68a48684_kab753a6a();
}
__nm_Tstrata_types_FieldType::C1 => {
r_6 = k_strata_kernel_editor_rules_shape_68a48684_k9f401c0d();
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = k_strata_kernel_editor_rules_shape_68a48684_k3c7652de();
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = k_strata_kernel_editor_rules_shape_68a48684_kafe6766b();
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_6 = k_strata_kernel_editor_rules_shape_68a48684_k6a8febe6();
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0;
r_6 = k_strata_kernel_editor_rules_shape_68a48684_kfbbab5c1();
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_6 = k_strata_kernel_editor_rules_shape_68a48684_kab753a6a();
}
__nm_Tstrata_types_FieldType::C7 => {
r_6 = k_strata_kernel_editor_rules_shape_68a48684_kab753a6a();
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

fn k_strata_kernel_editor_rules_shape_68a48684_k3c7652de__nm_init() -> Arc<String> {
return Arc::new(String::from("bool"));
}

pub fn k_strata_kernel_editor_rules_shape_68a48684_k3c7652de() -> Arc<String> { __nm_konst(6667773762776470369u64, "k_strata_kernel_editor_rules_shape_68a48684_k3c7652de", k_strata_kernel_editor_rules_shape_68a48684_k3c7652de__nm_init) }

fn k_strata_kernel_editor_rules_shape_68a48684_k6a8febe6__nm_init() -> Arc<String> {
return Arc::new(String::from("ref"));
}

pub fn k_strata_kernel_editor_rules_shape_68a48684_k6a8febe6() -> Arc<String> { __nm_konst(1197646720726045192u64, "k_strata_kernel_editor_rules_shape_68a48684_k6a8febe6", k_strata_kernel_editor_rules_shape_68a48684_k6a8febe6__nm_init) }

fn k_strata_kernel_editor_rules_shape_68a48684_k9f401c0d__nm_init() -> Arc<String> {
return Arc::new(String::from("int"));
}

pub fn k_strata_kernel_editor_rules_shape_68a48684_k9f401c0d() -> Arc<String> { __nm_konst(14522332814494860684u64, "k_strata_kernel_editor_rules_shape_68a48684_k9f401c0d", k_strata_kernel_editor_rules_shape_68a48684_k9f401c0d__nm_init) }

fn k_strata_kernel_editor_rules_shape_68a48684_kab753a6a__nm_init() -> Arc<String> {
return Arc::new(String::from("str"));
}

pub fn k_strata_kernel_editor_rules_shape_68a48684_kab753a6a() -> Arc<String> { __nm_konst(13038845696852710078u64, "k_strata_kernel_editor_rules_shape_68a48684_kab753a6a", k_strata_kernel_editor_rules_shape_68a48684_kab753a6a__nm_init) }

fn k_strata_kernel_editor_rules_shape_68a48684_kafe6766b__nm_init() -> Arc<String> {
return Arc::new(String::from("time"));
}

pub fn k_strata_kernel_editor_rules_shape_68a48684_kafe6766b() -> Arc<String> { __nm_konst(5369373129450478405u64, "k_strata_kernel_editor_rules_shape_68a48684_kafe6766b", k_strata_kernel_editor_rules_shape_68a48684_kafe6766b__nm_init) }

fn k_strata_kernel_editor_rules_shape_68a48684_kfbbab5c1__nm_init() -> Arc<String> {
return Arc::new(String::from("list"));
}

pub fn k_strata_kernel_editor_rules_shape_68a48684_kfbbab5c1() -> Arc<String> { __nm_konst(10936511687459521740u64, "k_strata_kernel_editor_rules_shape_68a48684_kfbbab5c1", k_strata_kernel_editor_rules_shape_68a48684_kfbbab5c1__nm_init) }

