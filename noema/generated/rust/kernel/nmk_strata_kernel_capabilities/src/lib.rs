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
use nmk_strata_kernel_json_str::*;
use nmk_strata_kernel_json_types_1::*;
use nmk_strata_kernel_limits::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_capabilities_apply_define_3e7651a4_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_CapabilityDef) -> Tstd_Tuple2_9bbf397c {
let mut v_0: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut r_1: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut x_2: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>);
let mut x_4: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut x_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_9: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
{ let __nm_s = a0.f_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_036c948e::C0 => {
r_1 = k_std_map_empty_c595c352();
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
v_0 = __f0;
r_1 = v_0;
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { k_strata_types_CapabilityName_cmp_66e8d360(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>) };
x_4 = k_std_map_insert_5775c0c6_u(t_3, x_2, a1.f_0.clone(), a1.clone());
x_5 = a1.f_0.f_0;
t_6 = k_strata_kernel_capabilities_apply_define_3e7651a4_u_k8fd082cb();
t_7 = __nm_cat(t_6, &*{x_5});
t_8 = Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C1(x_4)) };
t_9 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: t_8, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
return Tstd_Tuple2_9bbf397c { f_0: t_7, f_1: t_9 };
}

fn k_strata_kernel_capabilities_apply_define_3e7651a4_u_k8fd082cb__nm_init() -> Arc<String> {
return Arc::new(String::from("define capability "));
}

pub fn k_strata_kernel_capabilities_apply_define_3e7651a4_u_k8fd082cb() -> Arc<String> { __nm_konst(14797161256126388896u64, "k_strata_kernel_capabilities_apply_define_3e7651a4_u_k8fd082cb", k_strata_kernel_capabilities_apply_define_3e7651a4_u_k8fd082cb__nm_init) }

pub fn k_strata_kernel_capabilities_apply_remove_3d6bf36a_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_CapabilityName) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut r_1: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut x_2: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>);
let mut x_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>);
let mut x_6: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut x_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut r_11: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut x_12: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut r_17: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut x_18: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_19: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
{ let __nm_s = a0.f_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_036c948e::C0 => {
r_1 = k_std_map_empty_c595c352();
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
v_0 = __f0;
r_1 = v_0;
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { k_strata_types_CapabilityName_cmp_66e8d360(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>) };
x_4 = k_std_map_has_0c120a9d_u(t_3, x_2.clone(), a1.clone());
t_5 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { k_strata_types_CapabilityName_cmp_66e8d360(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>) };
x_6 = k_std_map_remove_a066a0de_u(t_5, x_2, a1.clone());
t_7 = k_std_map_size_130262b0(x_6.clone());
t_8 = Big::S(0i64);
x_9 = __nm_beq(t_7, t_8);
t_10 = ((x_9) ^ (1u8));
if (t_10) != 0 {
r_11 = Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C1(x_6)) };
} else {
r_11 = k_strata_kernel_capabilities_apply_remove_3d6bf36a_u_k9949e517();
}
x_12 = r_11;
if (x_4) != 0 {
t_13 = k_strata_kernel_capabilities_apply_remove_3d6bf36a_u_k63940735();
t_14 = __nm_cat(t_13, &*{a1.f_0});
r_17 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_14)) };
} else {
t_15 = k_strata_kernel_capabilities_apply_remove_3d6bf36a_u_k48fb958a();
t_16 = __nm_cat(t_15, &*{a1.f_0});
r_17 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_16)) };
}
x_18 = r_17;
t_19 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: x_12, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
return Tstd_Tuple2_19b4253f { f_0: x_18, f_1: t_19 };
}

fn k_strata_kernel_capabilities_apply_remove_3d6bf36a_u_k48fb958a__nm_init() -> Arc<String> {
return Arc::new(String::from("no capability "));
}

pub fn k_strata_kernel_capabilities_apply_remove_3d6bf36a_u_k48fb958a() -> Arc<String> { __nm_konst(12880843153760615112u64, "k_strata_kernel_capabilities_apply_remove_3d6bf36a_u_k48fb958a", k_strata_kernel_capabilities_apply_remove_3d6bf36a_u_k48fb958a__nm_init) }

fn k_strata_kernel_capabilities_apply_remove_3d6bf36a_u_k63940735__nm_init() -> Arc<String> {
return Arc::new(String::from("remove capability "));
}

pub fn k_strata_kernel_capabilities_apply_remove_3d6bf36a_u_k63940735() -> Arc<String> { __nm_konst(7223628982699824227u64, "k_strata_kernel_capabilities_apply_remove_3d6bf36a_u_k63940735", k_strata_kernel_capabilities_apply_remove_3d6bf36a_u_k63940735__nm_init) }

fn k_strata_kernel_capabilities_apply_remove_3d6bf36a_u_k9949e517__nm_init() -> Tstd_Option_036c948e {
return Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) };
}

pub fn k_strata_kernel_capabilities_apply_remove_3d6bf36a_u_k9949e517() -> Tstd_Option_036c948e { __nm_konst(14860014992815127597u64, "k_strata_kernel_capabilities_apply_remove_3d6bf36a_u_k9949e517", k_strata_kernel_capabilities_apply_remove_3d6bf36a_u_k9949e517__nm_init) }

pub fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Big = Big::default();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_16: Tstd_Tuple2_50e573b2 = Tstd_Tuple2_50e573b2::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut x_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut x_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut x_24: Arc<String> = Arc::new(String::new());
let mut t_25: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut r_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_32: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut r_37: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_38: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: u8 = 0u8;
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut r_45: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_46: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_47: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_036c948e::C0 => {
r_47 = a1;
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
v_0 = __f0;
x_1 = k_std_map_size_130262b0(v_0.clone());
t_2 = k_strata_kernel_limits_MAX_CAPABILITIES_0b0ce2a3(0u8);
t_3 = __nm_blt(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8589106a();
t_5 = __nm_bdec(x_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_capabilities_declaration_p_9ea03c70_u_kf76968a9();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_limits_MAX_CAPABILITIES_0b0ce2a3(0u8);
t_10 = __nm_bdec(t_9);
t_11 = __nm_cat(t_8, &*{t_10});
r_12 = { let mut __t = a1; let __v = t_11; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_12 = a1;
}
x_13 = r_12;
t_14 = k_std_map_entries_8f7f0b54(v_0);
t_15 = x_13;
t_17 = 0u64;
t_18 = (t_14.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.capabilities.declaration_problems");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_14[__nm_ix(t_17)].clone();
x_20 = t_16.f_0.f_0.clone();
t_21 = t_16.f_1.f_0.clone();
x_22 = t_21.f_0;
t_23 = k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k416c757b();
x_24 = __nm_cat(t_23, &*{x_22.clone()});
t_25 = t_16.f_1.f_0.clone();
t_26 = k_strata_types_CapabilityName_eq_6c4686b9_u(t_16.f_0, t_25);
t_27 = ((t_26) ^ (1u8));
if (t_27) != 0 {
t_28 = k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8bc09555();
t_29 = __nm_cat(x_24.clone(), &*{t_28});
t_30 = __nm_cat(t_29, &*{x_20});
r_31 = { let mut __t = t_15; let __v = t_30; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_31 = t_15;
}
x_32 = r_31;
t_33 = k_strata_kernel_capabilities_well_formed_6bff3368(x_22);
t_34 = ((t_33) ^ (1u8));
if (t_34) != 0 {
t_35 = k_strata_kernel_capabilities_declaration_p_9ea03c70_u_ka4780f61();
t_36 = __nm_cat(x_24.clone(), &*{t_35});
r_37 = { let mut __t = x_32; let __v = t_36; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_37 = x_32;
}
x_38 = r_37;
t_39 = t_16.f_1.f_1;
t_40 = k_std_str_trim_f3b21b62(t_39);
t_41 = k_strata_kernel_capabilities_declaration_p_9ea03c70_u_keabdc78e();
t_42 = __nm_seq(&*{t_40}, &*{t_41});
if (t_42) != 0 {
t_43 = k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k9c32a01b();
t_44 = __nm_cat(x_24, &*{t_43});
r_45 = { let mut __t = x_38; let __v = t_44; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_45 = x_38;
}
x_46 = r_45;
t_15 = x_46;
t_17 = (t_17).wrapping_add(1u64);
}
r_47 = t_15;
}
_ => {
__nm_trap();
}
}
}
return r_47;
}

fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k416c757b__nm_init() -> Arc<String> {
return Arc::new(String::from("capability "));
}

pub fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k416c757b() -> Arc<String> { __nm_konst(4979484514796660781u64, "k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k416c757b", k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k416c757b__nm_init) }

fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8589106a__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8589106a() -> Arc<String> { __nm_konst(9899667372288173298u64, "k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8589106a", k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8589106a__nm_init) }

fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8bc09555__nm_init() -> Arc<String> {
return Arc::new(String::from(": held under the key "));
}

pub fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8bc09555() -> Arc<String> { __nm_konst(16529882550899265835u64, "k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8bc09555", k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k8bc09555__nm_init) }

fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k9c32a01b__nm_init() -> Arc<String> {
return Arc::new(String::from(": a capability needs a name"));
}

pub fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k9c32a01b() -> Arc<String> { __nm_konst(4777307737223490411u64, "k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k9c32a01b", k_strata_kernel_capabilities_declaration_p_9ea03c70_u_k9c32a01b__nm_init) }

fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_ka4780f61__nm_init() -> Arc<String> {
return Arc::new(String::from(": an id is a namespace and a name of lower-case letters, digits and underscores, joined by two underscores"));
}

pub fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_ka4780f61() -> Arc<String> { __nm_konst(2742636756598627773u64, "k_strata_kernel_capabilities_declaration_p_9ea03c70_u_ka4780f61", k_strata_kernel_capabilities_declaration_p_9ea03c70_u_ka4780f61__nm_init) }

fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_keabdc78e__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_keabdc78e() -> Arc<String> { __nm_konst(11437217479390722715u64, "k_strata_kernel_capabilities_declaration_p_9ea03c70_u_keabdc78e", k_strata_kernel_capabilities_declaration_p_9ea03c70_u_keabdc78e__nm_init) }

fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_kf76968a9__nm_init() -> Arc<String> {
return Arc::new(String::from(" capabilities is more than the maximum of "));
}

pub fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u_kf76968a9() -> Arc<String> { __nm_konst(5342161356853191067u64, "k_strata_kernel_capabilities_declaration_p_9ea03c70_u_kf76968a9", k_strata_kernel_capabilities_declaration_p_9ea03c70_u_kf76968a9__nm_init) }

pub fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_RoleId, mut a2: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut x_8: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut v_11: Arc<String> = Arc::new(String::new());
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut r_25: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_26: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_27: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_28: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_29: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_strata_kernel_capabilities_is_product_fo_509ee255(a2.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
r_29 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k3472f645();
} else {
t_2 = k_strata_kernel_capabilities_is_declared_8719de03_u(a0, a2.clone());
t_3 = ((t_2) ^ (1u8));
if (t_3) != 0 {
t_4 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_kfb547343();
t_5 = __nm_cat(t_4, &*{a2});
t_6 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k1db1289b();
t_7 = __nm_cat(t_5, &*{t_6});
r_28 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_7)) };
} else {
x_8 = k_strata_kernel_capabilities_namespace_of_7626dbd0(a1.f_0.clone());
x_9 = k_strata_kernel_capabilities_namespace_of_7626dbd0(a2.clone());
{ let __nm_s = x_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_27 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k3472f645();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_10 = __f0;
{ let __nm_s = x_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_26 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k3472f645();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_11 = __f0;
t_12 = __nm_seq(&*{v_10.clone()}, &*{v_11.clone()});
t_13 = ((t_12) ^ (1u8));
if (t_13) != 0 {
t_14 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_kfb547343();
t_15 = __nm_cat(t_14, &*{a2});
t_16 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k03cb2acf();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = __nm_cat(t_17, &*{v_11});
t_19 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_ke25691c1();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = __nm_cat(t_20, &*{a1.f_0});
t_22 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k7d828201();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = __nm_cat(t_23, &*{v_10});
r_25 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_24)) };
} else {
r_25 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k3472f645();
}
r_26 = r_25;
}
_ => {
__nm_trap();
}
}
}
r_27 = r_26;
}
_ => {
__nm_trap();
}
}
}
r_28 = r_27;
}
r_29 = r_28;
}
return r_29;
}

fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k03cb2acf__nm_init() -> Arc<String> {
return Arc::new(String::from(" belongs to product "));
}

pub fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k03cb2acf() -> Arc<String> { __nm_konst(14920940306351789917u64, "k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k03cb2acf", k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k03cb2acf__nm_init) }

fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k1db1289b__nm_init() -> Arc<String> {
return Arc::new(String::from(" is neither a platform capability nor declared in the tenant"));
}

pub fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k1db1289b() -> Arc<String> { __nm_konst(9720877247265777127u64, "k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k1db1289b", k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k1db1289b__nm_init) }

fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k3472f645__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k3472f645() -> Tstd_Option_ac72a09a { __nm_konst(6550575955255232297u64, "k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k3472f645", k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k3472f645__nm_init) }

fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k7d828201__nm_init() -> Arc<String> {
return Arc::new(String::from(" to product "));
}

pub fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k7d828201() -> Arc<String> { __nm_konst(1125098315011612605u64, "k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k7d828201", k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k7d828201__nm_init) }

fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_ke25691c1__nm_init() -> Arc<String> {
return Arc::new(String::from(" and role "));
}

pub fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_ke25691c1() -> Arc<String> { __nm_konst(15581076725699498787u64, "k_strata_kernel_capabilities_grant_problem_33cb81c1_u_ke25691c1", k_strata_kernel_capabilities_grant_problem_33cb81c1_u_ke25691c1__nm_init) }

fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_kfb547343__nm_init() -> Arc<String> {
return Arc::new(String::from("capability "));
}

pub fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_kfb547343() -> Arc<String> { __nm_konst(8544895243106084342u64, "k_strata_kernel_capabilities_grant_problem_33cb81c1_u_kfb547343", k_strata_kernel_capabilities_grant_problem_33cb81c1_u_kfb547343__nm_init) }

pub fn k_strata_kernel_capabilities_is_declared_8719de03_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> u8 {
let mut v_0: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut r_3: u8 = 0u8;
{ let __nm_s = a0.f_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_036c948e::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { k_strata_types_CapabilityName_cmp_66e8d360(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>) };
t_2 = Tstrata_types_CapabilityName { f_0: a1 };
r_3 = k_std_map_has_0c120a9d_u(t_1, v_0, t_2);
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_capabilities_is_product_fo_509ee255(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_capabilities_is_product_fo_509ee255_k4ac0d28d();
return k_std_str_contains_d3ca5232_u(a0, t_0);
}

fn k_strata_kernel_capabilities_is_product_fo_509ee255_k4ac0d28d__nm_init() -> Arc<String> {
return Arc::new(String::from("__"));
}

pub fn k_strata_kernel_capabilities_is_product_fo_509ee255_k4ac0d28d() -> Arc<String> { __nm_konst(14026105181513956659u64, "k_strata_kernel_capabilities_is_product_fo_509ee255_k4ac0d28d", k_strata_kernel_capabilities_is_product_fo_509ee255_k4ac0d28d__nm_init) }

pub fn k_strata_kernel_capabilities_namespace_of_7626dbd0(mut a0: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut x_7: Arc<String> = Arc::new(String::new());
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u64 = 0u64;
let mut x_16: Arc<String> = Arc::new(String::new());
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut r_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_25: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_strata_kernel_capabilities_namespace_of_7626dbd0_k5b07434d();
x_1 = k_std_str_find_f01bda8b_u(a0.clone(), t_0);
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_1.clone(), t_2);
if (t_3) != 0 {
r_25 = k_strata_kernel_capabilities_namespace_of_7626dbd0_ka9c69ab6();
} else {
t_4 = Big::S(0i64);
t_5 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(x_1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_5.clone(), t_4.clone()), x_1.clone())))))))) != 0 {
__nm_fail("strata.kernel.capabilities.namespace_of", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_6 = (((__nm_btos(t_4.clone())) as u64)).wrapping_add(((__nm_btos(x_1.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_4.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_6)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.capabilities.namespace_of", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_7 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_4)) as u64), ((__nm_btos(x_1.clone())) as u64));
t_8 = Big::S(2i64);
t_9 = __nm_badd(x_1.clone(), t_8);
t_10 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_11 = Big::S(2i64);
t_12 = __nm_badd(x_1, t_11);
t_13 = __nm_bsub(t_10, t_12);
t_14 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), t_9.clone())) | (__nm_blt(__nm_bsub(t_14.clone(), t_9.clone()), t_13.clone())))))))) != 0 {
__nm_fail("strata.kernel.capabilities.namespace_of", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_15 = (((__nm_btos(t_9.clone())) as u64)).wrapping_add(((__nm_btos(t_13.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_9.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_15)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.capabilities.namespace_of", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_16 = __nm_sslice(&*{a0}, ((__nm_btos(t_9)) as u64), ((__nm_btos(t_13)) as u64));
t_17 = Big::S(0i64);
t_18 = __nm_bofu(((__nm_sblen(&*{x_7.clone()})) as u128));
t_19 = __nm_blt(t_17, t_18);
t_20 = Big::S(0i64);
t_21 = __nm_bofu(((__nm_sblen(&*{x_16})) as u128));
t_22 = __nm_blt(t_20, t_21);
t_23 = ((t_19) & (t_22));
if (t_23) != 0 {
r_24 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7)) };
} else {
r_24 = k_strata_kernel_capabilities_namespace_of_7626dbd0_ka9c69ab6();
}
r_25 = r_24;
}
return r_25;
}

fn k_strata_kernel_capabilities_namespace_of_7626dbd0_k5b07434d__nm_init() -> Arc<String> {
return Arc::new(String::from("__"));
}

pub fn k_strata_kernel_capabilities_namespace_of_7626dbd0_k5b07434d() -> Arc<String> { __nm_konst(2327139420877089369u64, "k_strata_kernel_capabilities_namespace_of_7626dbd0_k5b07434d", k_strata_kernel_capabilities_namespace_of_7626dbd0_k5b07434d__nm_init) }

fn k_strata_kernel_capabilities_namespace_of_7626dbd0_ka9c69ab6__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_capabilities_namespace_of_7626dbd0_ka9c69ab6() -> Tstd_Option_ac72a09a { __nm_konst(18413359660912904196u64, "k_strata_kernel_capabilities_namespace_of_7626dbd0_ka9c69ab6", k_strata_kernel_capabilities_namespace_of_7626dbd0_ka9c69ab6__nm_init) }

pub fn k_strata_kernel_capabilities_well_formed_6bff3368(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut x_7: Arc<String> = Arc::new(String::new());
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u64 = 0u64;
let mut x_16: Arc<String> = Arc::new(String::new());
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: u32 = 0u32;
let mut t_22: u8 = 0u8;
let mut t_30: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_31: u8 = 0u8;
let mut r_32: u8 = 0u8;
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: Big = Big::default();
let mut t_40: u32 = 0u32;
let mut t_41: u8 = 0u8;
let mut t_49: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_50: u8 = 0u8;
let mut r_51: u8 = 0u8;
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: u8 = 0u8;
let mut t_55: u8 = 0u8;
let mut t_56: u8 = 0u8;
let mut r_57: u8 = 0u8;
t_0 = k_strata_kernel_capabilities_well_formed_6bff3368_k598ff371();
x_1 = k_std_str_find_f01bda8b_u(a0.clone(), t_0);
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_1.clone(), t_2);
if (t_3) != 0 {
r_57 = 0u8;
} else {
t_4 = Big::S(0i64);
t_5 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(x_1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_5.clone(), t_4.clone()), x_1.clone())))))))) != 0 {
__nm_fail("strata.kernel.capabilities.well_formed", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_6 = (((__nm_btos(t_4.clone())) as u64)).wrapping_add(((__nm_btos(x_1.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_4.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_6)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.capabilities.well_formed", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_7 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_4)) as u64), ((__nm_btos(x_1.clone())) as u64));
t_8 = Big::S(2i64);
t_9 = __nm_badd(x_1.clone(), t_8);
t_10 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_11 = Big::S(2i64);
t_12 = __nm_badd(x_1, t_11);
t_13 = __nm_bsub(t_10, t_12);
t_14 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), t_9.clone())) | (__nm_blt(__nm_bsub(t_14.clone(), t_9.clone()), t_13.clone())))))))) != 0 {
__nm_fail("strata.kernel.capabilities.well_formed", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_15 = (((__nm_btos(t_9.clone())) as u64)).wrapping_add(((__nm_btos(t_13.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_9.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_15)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.capabilities.well_formed", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_16 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_9)) as u64), ((__nm_btos(t_13)) as u64));
t_17 = Big::S(0i64);
t_18 = __nm_bofu(((__nm_sblen(&*{x_7.clone()})) as u128));
t_19 = __nm_blt(t_17, t_18);
if (t_19) != 0 {
t_20 = Big::S(0i64);
t_21 = k_std_str_char_at_1cb2f1fd_u(x_7.clone(), t_20);
t_22 = k_std_char_is_ascii_lower_bf9a6c9e(t_21);
if (t_22) != 0 {
t_30 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_capabilities_well_formed_6bff3368_l_23(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_31 = k_std_str_all_chars_2cab6ee1_u(x_7.clone(), t_30);
} else {
r_31 = 0u8;
}
r_32 = r_31;
} else {
r_32 = 0u8;
}
t_33 = k_strata_kernel_capabilities_well_formed_6bff3368_k98a8275f();
t_34 = k_std_str_ends_with_8b272ed6_u(x_7, t_33);
t_35 = ((t_34) ^ (1u8));
t_36 = Big::S(0i64);
t_37 = __nm_bofu(((__nm_sblen(&*{x_16.clone()})) as u128));
t_38 = __nm_blt(t_36, t_37);
if (t_38) != 0 {
t_39 = Big::S(0i64);
t_40 = k_std_str_char_at_1cb2f1fd_u(x_16.clone(), t_39);
t_41 = k_std_char_is_ascii_lower_bf9a6c9e(t_40);
if (t_41) != 0 {
t_49 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_capabilities_well_formed_6bff3368_l_42(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_50 = k_std_str_all_chars_2cab6ee1_u(x_16, t_49);
} else {
r_50 = 0u8;
}
r_51 = r_50;
} else {
r_51 = 0u8;
}
t_52 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
t_53 = Big::S(128i64);
t_54 = __nm_ble(t_52, t_53);
t_55 = ((r_51) & (t_54));
t_56 = ((t_35) & (t_55));
r_57 = ((r_32) & (t_56));
}
return r_57;
}

fn k_strata_kernel_capabilities_well_formed_6bff3368_k598ff371__nm_init() -> Arc<String> {
return Arc::new(String::from("__"));
}

pub fn k_strata_kernel_capabilities_well_formed_6bff3368_k598ff371() -> Arc<String> { __nm_konst(3623061721661760311u64, "k_strata_kernel_capabilities_well_formed_6bff3368_k598ff371", k_strata_kernel_capabilities_well_formed_6bff3368_k598ff371__nm_init) }

fn k_strata_kernel_capabilities_well_formed_6bff3368_k98a8275f__nm_init() -> Arc<String> {
return Arc::new(String::from("_"));
}

pub fn k_strata_kernel_capabilities_well_formed_6bff3368_k98a8275f() -> Arc<String> { __nm_konst(13644147948163728810u64, "k_strata_kernel_capabilities_well_formed_6bff3368_k98a8275f", k_strata_kernel_capabilities_well_formed_6bff3368_k98a8275f__nm_init) }

pub fn k_strata_kernel_capabilities_well_formed_6bff3368_l_23(mut a0: u32) -> u8 {
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut r_28: u8 = 0u8;
let mut r_29: u8 = 0u8;
t_24 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_24) != 0 {
r_29 = 1u8;
} else {
t_25 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_25) != 0 {
r_28 = 1u8;
} else {
t_26 = k_std_char_code_b1b749bb(a0);
t_27 = Big::S(95i64);
r_28 = __nm_beq(t_26, t_27);
}
r_29 = r_28;
}
return r_29;
}

pub fn k_strata_kernel_capabilities_well_formed_6bff3368_l_42(mut a0: u32) -> u8 {
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut r_47: u8 = 0u8;
let mut r_48: u8 = 0u8;
t_43 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_43) != 0 {
r_48 = 1u8;
} else {
t_44 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_44) != 0 {
r_47 = 1u8;
} else {
t_45 = k_std_char_code_b1b749bb(a0);
t_46 = Big::S(95i64);
r_47 = __nm_beq(t_45, t_46);
}
r_48 = r_47;
}
return r_48;
}

