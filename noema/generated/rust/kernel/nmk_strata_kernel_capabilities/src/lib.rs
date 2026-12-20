#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_strata_types_1::*;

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

