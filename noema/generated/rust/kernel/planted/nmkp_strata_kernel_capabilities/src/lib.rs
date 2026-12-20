#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc_1::*;
use nmkp_std_char_cyc_3::*;
use nmkp_std_char_cyc_4::*;
use nmkp_std_char_cyc_5::*;
use nmkp_std_char_cyc_6::*;
use nmkp_std_char_cyc_7::*;
use nmkp_std_char_cyc_8::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_f64::*;
use nmkp_std_int::*;
use nmkp_std_json::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_json::*;
use nmkp_strata_kernel_limits::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;
use nmkp_strata_types_3::*;

pub fn k_strata_kernel_capabilities_apply_define_3e7651a4_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_CapabilityDef) -> Tstd_Tuple2_9bbf397c {
let mut t_0: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut v_1: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut r_2: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut x_3: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut x_6: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut t_7: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut x_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_11: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_12: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_13: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_14: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_15: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_16: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_17: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_18: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_19: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_20: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_21: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_22: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_23: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_24: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_25: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_26: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_27: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_28: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_29: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_30: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_31: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_32: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_33: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_34: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_35: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
t_0 = a0.f_14.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_036c948e::C0 => {
r_2 = k_std_map_empty_c595c352();
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { k_strata_types_CapabilityName_cmp_66e8d360(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>) };
t_5 = a1.f_0.clone();
x_6 = k_std_map_insert_5775c0c6_u(t_4, x_3, t_5, a1.clone());
t_7 = a1.f_0.clone();
x_8 = t_7.f_0.clone();
t_9 = __nm_cat(&*(Arc::<str>::from("define capability ")), &*(x_8));
t_10 = a0.f_0.clone();
t_11 = a0.f_1.clone();
t_12 = a0.f_2.clone();
t_13 = a0.f_3.clone();
t_14 = a0.f_4.clone();
t_15 = a0.f_5.clone();
t_16 = a0.f_6.clone();
t_17 = a0.f_7.clone();
t_18 = a0.f_8.clone();
t_19 = a0.f_9.clone();
t_20 = a0.f_10.clone();
t_21 = a0.f_11.clone();
t_22 = a0.f_12.clone();
t_23 = a0.f_13.clone();
t_24 = Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C1(x_6)) };
t_25 = a0.f_15.clone();
t_26 = a0.f_16.clone();
t_27 = a0.f_17.clone();
t_28 = a0.f_18.clone();
t_29 = a0.f_19.clone();
t_30 = a0.f_20.clone();
t_31 = a0.f_21.clone();
t_32 = a0.f_22.clone();
t_33 = a0.f_23.clone();
t_34 = a0.f_24.clone();
t_35 = Tstrata_types_TenantSchema { f_0: t_10, f_1: t_11, f_2: t_12, f_3: t_13, f_4: t_14, f_5: t_15, f_6: t_16, f_7: t_17, f_8: t_18, f_9: t_19, f_10: t_20, f_11: t_21, f_12: t_22, f_13: t_23, f_14: t_24, f_15: t_25, f_16: t_26, f_17: t_27, f_18: t_28, f_19: t_29, f_20: t_30, f_21: t_31, f_22: t_32, f_23: t_33, f_24: t_34 };
return Tstd_Tuple2_9bbf397c { f_0: t_9, f_1: t_35 };
}

pub fn k_strata_kernel_capabilities_apply_remove_3d6bf36a_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_CapabilityName) -> Tstd_Tuple2_19b4253f {
let mut t_0: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut v_1: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut r_2: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut x_3: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>);
let mut x_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>);
let mut x_7: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut x_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut r_12: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut x_13: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut x_19: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_20: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_21: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_22: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_23: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_24: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_25: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_26: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_27: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_28: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_29: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_30: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_31: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_32: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_33: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_34: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_35: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_36: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_37: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_38: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_39: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_40: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_41: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_42: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_43: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_44: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
t_0 = a0.f_14.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_036c948e::C0 => {
r_2 = k_std_map_empty_c595c352();
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { k_strata_types_CapabilityName_cmp_66e8d360(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>) };
x_5 = k_std_map_has_0c120a9d_u(t_4, x_3.clone(), a1.clone());
t_6 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { k_strata_types_CapabilityName_cmp_66e8d360(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_a066a0de_u(t_6, x_3, a1.clone());
t_8 = k_std_map_size_130262b0(x_7.clone());
t_9 = Big::S(0i64);
x_10 = __nm_beq(t_8, t_9);
t_11 = ((x_10) ^ (1u8));
if (t_11) != 0 {
r_12 = Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C1(x_7)) };
} else {
r_12 = Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) };
}
x_13 = r_12;
if (x_5) != 0 {
t_14 = a1.f_0.clone();
t_15 = __nm_cat(&*(Arc::<str>::from("remove capability ")), &*(t_14));
r_18 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_15)) };
} else {
t_16 = a1.f_0.clone();
t_17 = __nm_cat(&*(Arc::<str>::from("no capability ")), &*(t_16));
r_18 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_17)) };
}
x_19 = r_18;
t_20 = a0.f_0.clone();
t_21 = a0.f_1.clone();
t_22 = a0.f_2.clone();
t_23 = a0.f_3.clone();
t_24 = a0.f_4.clone();
t_25 = a0.f_5.clone();
t_26 = a0.f_6.clone();
t_27 = a0.f_7.clone();
t_28 = a0.f_8.clone();
t_29 = a0.f_9.clone();
t_30 = a0.f_10.clone();
t_31 = a0.f_11.clone();
t_32 = a0.f_12.clone();
t_33 = a0.f_13.clone();
t_34 = a0.f_15.clone();
t_35 = a0.f_16.clone();
t_36 = a0.f_17.clone();
t_37 = a0.f_18.clone();
t_38 = a0.f_19.clone();
t_39 = a0.f_20.clone();
t_40 = a0.f_21.clone();
t_41 = a0.f_22.clone();
t_42 = a0.f_23.clone();
t_43 = a0.f_24.clone();
t_44 = Tstrata_types_TenantSchema { f_0: t_20, f_1: t_21, f_2: t_22, f_3: t_23, f_4: t_24, f_5: t_25, f_6: t_26, f_7: t_27, f_8: t_28, f_9: t_29, f_10: t_30, f_11: t_31, f_12: t_32, f_13: t_33, f_14: x_13, f_15: t_34, f_16: t_35, f_17: t_36, f_18: t_37, f_19: t_38, f_20: t_39, f_21: t_40, f_22: t_41, f_23: t_42, f_24: t_43 };
return Tstd_Tuple2_19b4253f { f_0: x_19, f_1: t_44 };
}

pub fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut v_1: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut x_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Big = Big::default();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut r_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_15: Tstd_Tuple2_50e573b2 = Tstd_Tuple2_50e573b2::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_19: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_20: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut x_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut x_23: Arc<str> = Arc::<str>::from("");
let mut x_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_26: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut r_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut r_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_37: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: u8 = 0u8;
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut r_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_14.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_036c948e::C0 => {
r_44 = a1;
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
v_1 = __f0.clone();
x_2 = k_std_map_size_130262b0(v_1.clone());
t_3 = k_strata_kernel_limits_MAX_CAPABILITIES_0b0ce2a3(0u8);
t_4 = __nm_blt(t_3, x_2.clone());
if (t_4) != 0 {
t_5 = __nm_bdec(x_2);
t_6 = __nm_cat(&*(Arc::<str>::from("limit: ")), &*(t_5));
t_7 = __nm_cat(&*(t_6), &*(Arc::<str>::from(" capabilities is more than the maximum of ")));
t_8 = k_strata_kernel_limits_MAX_CAPABILITIES_0b0ce2a3(0u8);
t_9 = __nm_bdec(t_8);
t_10 = __nm_cat(&*(t_7), &*(t_9));
r_11 = { let mut __t = a1; let __v = t_10; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_11 = a1;
}
x_12 = r_11;
t_13 = k_std_map_entries_8f7f0b54(v_1);
t_14 = x_12;
t_16 = 0u64;
t_17 = (t_13.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.capabilities.declaration_problems");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_13[__nm_ix(t_16)].clone();
t_19 = t_15.f_1.clone();
t_20 = t_15.f_0.clone();
x_21 = t_20.f_0.clone();
t_22 = t_19.f_0.clone();
x_23 = t_22.f_0.clone();
x_24 = __nm_cat(&*(Arc::<str>::from("capability ")), &*(x_23.clone()));
t_25 = t_15.f_0.clone();
t_26 = t_19.f_0.clone();
t_27 = k_strata_types_CapabilityName_eq_6c4686b9_u(t_25, t_26);
t_28 = ((t_27) ^ (1u8));
if (t_28) != 0 {
t_29 = __nm_cat(&*(x_24.clone()), &*(Arc::<str>::from(": held under the key ")));
t_30 = __nm_cat(&*(t_29), &*(x_21));
r_31 = { let mut __t = t_14; let __v = t_30; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_31 = t_14;
}
x_32 = r_31;
t_33 = k_strata_kernel_capabilities_well_formed_6bff3368(x_23);
t_34 = ((t_33) ^ (1u8));
if (t_34) != 0 {
t_35 = __nm_cat(&*(x_24.clone()), &*(Arc::<str>::from(": an id is a namespace and a name of lower-case letters, digits and underscores, joined by two underscores")));
r_36 = { let mut __t = x_32; let __v = t_35; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_36 = x_32;
}
x_37 = r_36;
t_38 = t_19.f_1.clone();
t_39 = k_std_str_trim_f3b21b62(t_38);
t_40 = __nm_seq(&*(t_39), &*(Arc::<str>::from("")));
if (t_40) != 0 {
t_41 = __nm_cat(&*(x_24), &*(Arc::<str>::from(": a capability needs a name")));
r_42 = { let mut __t = x_37; let __v = t_41; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_42 = x_37;
}
x_43 = r_42;
t_14 = x_43;
t_16 = (t_16).wrapping_add(1u64);
}
r_44 = t_14;
}
_ => {
__nm_trap();
}
}
}
return r_44;
}

pub fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_RoleId, mut a2: Arc<str>) -> Tstd_Option_ac72a09a {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut x_7: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_8: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut r_21: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_22: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_25: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_strata_kernel_capabilities_is_product_fo_509ee255(a2.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
r_25 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
} else {
t_2 = k_strata_kernel_capabilities_is_declared_8719de03_u(a0, a2.clone());
t_3 = ((t_2) ^ (1u8));
if (t_3) != 0 {
t_4 = __nm_cat(&*(Arc::<str>::from("capability ")), &*(a2));
t_5 = __nm_cat(&*(t_4), &*(Arc::<str>::from(" is neither a platform capability nor declared in the tenant")));
r_24 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_5)) };
} else {
t_6 = a1.f_0.clone();
x_7 = k_strata_kernel_capabilities_namespace_of_7626dbd0(t_6);
x_8 = k_strata_kernel_capabilities_namespace_of_7626dbd0(a2.clone());
{ let __nm_s = x_7;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_9 = __f0.clone();
{ let __nm_s = x_8;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_22 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_10 = __f0.clone();
t_11 = __nm_seq(&*(v_9.clone()), &*(v_10.clone()));
t_12 = ((t_11) ^ (1u8));
if (t_12) != 0 {
t_13 = __nm_cat(&*(Arc::<str>::from("capability ")), &*(a2));
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(" belongs to product ")));
t_15 = __nm_cat(&*(t_14), &*(v_10));
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(" and role ")));
t_17 = a1.f_0.clone();
t_18 = __nm_cat(&*(t_16), &*(t_17));
t_19 = __nm_cat(&*(t_18), &*(Arc::<str>::from(" to product ")));
t_20 = __nm_cat(&*(t_19), &*(v_9));
r_21 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_20)) };
} else {
r_21 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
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
r_24 = r_23;
}
r_25 = r_24;
}
return r_25;
}

pub fn k_strata_kernel_capabilities_is_declared_8719de03_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>) -> u8 {
let mut t_0: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut v_1: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>);
let mut t_3: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut r_4: u8 = 0u8;
t_0 = a0.f_14.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_036c948e::C0 => {
r_4 = 0u8;
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { k_strata_types_CapabilityName_cmp_66e8d360(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>) };
t_3 = Tstrata_types_CapabilityName { f_0: a1 };
r_4 = k_std_map_has_0c120a9d_u(t_2, v_1, t_3);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_capabilities_is_product_fo_509ee255(mut a0: Arc<str>) -> u8 {
return k_std_str_contains_d3ca5232_u(a0, Arc::<str>::from("__"));
}

pub fn k_strata_kernel_capabilities_namespace_of_7626dbd0(mut a0: Arc<str>) -> Tstd_Option_ac72a09a {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u64 = 0u64;
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u64 = 0u64;
let mut x_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut r_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
x_0 = k_std_str_find_f01bda8b_u(a0.clone(), Arc::<str>::from("__"));
t_1 = Big::S(0i64);
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
r_24 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
} else {
t_3 = Big::S(0i64);
t_4 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (((__nm_blt(x_0.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), t_3.clone())) | (__nm_blt(__nm_bsub(t_4.clone(), t_3.clone()), x_0.clone())))))))) != 0 {
__nm_fail("strata.kernel.capabilities.namespace_of", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_5 = (((__nm_btos(t_3.clone())) as u64)).wrapping_add(((__nm_btos(x_0.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_3.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_5)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.capabilities.namespace_of", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_6 = __nm_sslice(&*(a0.clone()), ((__nm_btos(t_3)) as u64), ((__nm_btos(x_0.clone())) as u64));
t_7 = Big::S(2i64);
t_8 = __nm_badd(x_0.clone(), t_7);
t_9 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_10 = Big::S(2i64);
t_11 = __nm_badd(x_0, t_10);
t_12 = __nm_bsub(t_9, t_11);
t_13 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_12.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), t_8.clone())) | (__nm_blt(__nm_bsub(t_13.clone(), t_8.clone()), t_12.clone())))))))) != 0 {
__nm_fail("strata.kernel.capabilities.namespace_of", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_14 = (((__nm_btos(t_8.clone())) as u64)).wrapping_add(((__nm_btos(t_12.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_8.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_14)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.capabilities.namespace_of", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_15 = __nm_sslice(&*(a0), ((__nm_btos(t_8)) as u64), ((__nm_btos(t_12)) as u64));
t_16 = Big::S(0i64);
t_17 = __nm_bofu(((__nm_sblen(&*(x_6.clone()))) as u128));
t_18 = __nm_blt(t_16, t_17);
t_19 = Big::S(0i64);
t_20 = __nm_bofu(((__nm_sblen(&*(x_15))) as u128));
t_21 = __nm_blt(t_19, t_20);
t_22 = ((t_18) & (t_21));
if (t_22) != 0 {
r_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_6)) };
} else {
r_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_24 = r_23;
}
return r_24;
}

pub fn k_strata_kernel_capabilities_well_formed_6bff3368(mut a0: Arc<str>) -> u8 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u64 = 0u64;
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u64 = 0u64;
let mut x_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: u32 = 0u32;
let mut t_21: u8 = 0u8;
let mut t_29: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_30: u8 = 0u8;
let mut r_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: Big = Big::default();
let mut t_38: u32 = 0u32;
let mut t_39: u8 = 0u8;
let mut t_47: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_48: u8 = 0u8;
let mut r_49: u8 = 0u8;
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut r_55: u8 = 0u8;
x_0 = k_std_str_find_f01bda8b_u(a0.clone(), Arc::<str>::from("__"));
t_1 = Big::S(0i64);
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
r_55 = 0u8;
} else {
t_3 = Big::S(0i64);
t_4 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (((__nm_blt(x_0.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), t_3.clone())) | (__nm_blt(__nm_bsub(t_4.clone(), t_3.clone()), x_0.clone())))))))) != 0 {
__nm_fail("strata.kernel.capabilities.well_formed", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_5 = (((__nm_btos(t_3.clone())) as u64)).wrapping_add(((__nm_btos(x_0.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_3.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_5)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.capabilities.well_formed", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_6 = __nm_sslice(&*(a0.clone()), ((__nm_btos(t_3)) as u64), ((__nm_btos(x_0.clone())) as u64));
t_7 = Big::S(2i64);
t_8 = __nm_badd(x_0.clone(), t_7);
t_9 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_10 = Big::S(2i64);
t_11 = __nm_badd(x_0, t_10);
t_12 = __nm_bsub(t_9, t_11);
t_13 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_12.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), t_8.clone())) | (__nm_blt(__nm_bsub(t_13.clone(), t_8.clone()), t_12.clone())))))))) != 0 {
__nm_fail("strata.kernel.capabilities.well_formed", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_14 = (((__nm_btos(t_8.clone())) as u64)).wrapping_add(((__nm_btos(t_12.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_8.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_14)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.capabilities.well_formed", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_15 = __nm_sslice(&*(a0.clone()), ((__nm_btos(t_8)) as u64), ((__nm_btos(t_12)) as u64));
t_16 = Big::S(0i64);
t_17 = __nm_bofu(((__nm_sblen(&*(x_6.clone()))) as u128));
t_18 = __nm_blt(t_16, t_17);
if (t_18) != 0 {
t_19 = Big::S(0i64);
t_20 = k_std_str_char_at_1cb2f1fd_u(x_6.clone(), t_19);
t_21 = k_std_char_is_ascii_lower_bf9a6c9e(t_20);
if (t_21) != 0 {
t_29 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_capabilities_well_formed_6bff3368_l_22(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_30 = k_std_str_all_chars_2cab6ee1_u(x_6.clone(), t_29);
} else {
r_30 = 0u8;
}
r_31 = r_30;
} else {
r_31 = 0u8;
}
t_32 = k_std_str_ends_with_8b272ed6_u(x_6, Arc::<str>::from("_"));
t_33 = ((t_32) ^ (1u8));
t_34 = Big::S(0i64);
t_35 = __nm_bofu(((__nm_sblen(&*(x_15.clone()))) as u128));
t_36 = __nm_blt(t_34, t_35);
if (t_36) != 0 {
t_37 = Big::S(0i64);
t_38 = k_std_str_char_at_1cb2f1fd_u(x_15.clone(), t_37);
t_39 = k_std_char_is_ascii_lower_bf9a6c9e(t_38);
if (t_39) != 0 {
t_47 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_capabilities_well_formed_6bff3368_l_40(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_48 = k_std_str_all_chars_2cab6ee1_u(x_15, t_47);
} else {
r_48 = 0u8;
}
r_49 = r_48;
} else {
r_49 = 0u8;
}
t_50 = __nm_bofu(((__nm_sblen(&*(a0))) as u128));
t_51 = Big::S(128i64);
t_52 = __nm_ble(t_50, t_51);
t_53 = ((r_49) & (t_52));
t_54 = ((t_33) & (t_53));
r_55 = ((r_31) & (t_54));
}
return r_55;
}

pub fn k_strata_kernel_capabilities_well_formed_6bff3368_l_22(mut a0: u32) -> u8 {
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut r_27: u8 = 0u8;
let mut r_28: u8 = 0u8;
t_23 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_23) != 0 {
r_28 = 1u8;
} else {
t_24 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_24) != 0 {
r_27 = 1u8;
} else {
t_25 = k_std_char_code_b1b749bb(a0);
t_26 = Big::S(95i64);
r_27 = __nm_beq(t_25, t_26);
}
r_28 = r_27;
}
return r_28;
}

pub fn k_strata_kernel_capabilities_well_formed_6bff3368_l_40(mut a0: u32) -> u8 {
let mut t_41: u8 = 0u8;
let mut t_42: u8 = 0u8;
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut r_45: u8 = 0u8;
let mut r_46: u8 = 0u8;
t_41 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_41) != 0 {
r_46 = 1u8;
} else {
t_42 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_42) != 0 {
r_45 = 1u8;
} else {
t_43 = k_std_char_code_b1b749bb(a0);
t_44 = Big::S(95i64);
r_45 = __nm_beq(t_43, t_44);
}
r_46 = r_45;
}
return r_46;
}

