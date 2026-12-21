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

pub fn k_strata_kernel_capabilities_apply_define_3e7651a4_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_CapabilityDef) -> Tstd_Tuple2_9bbf397c {
let mut r_1: Tstd_Map_d4f4b733;
let mut x_2: Tstd_Map_d4f4b733;
let mut t_3: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>;
let mut x_4: Tstd_Map_d4f4b733;
let mut x_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Tstd_Option_036c948e;
let mut t_8: Tstrata_types_TenantSchema;
{ let __nm_s = a0.f_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_036c948e::C0 => {
r_1 = k_std_map_empty_c595c352();
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
let mut v_0: Tstd_Map_d4f4b733;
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
t_6 = __nm_cat(__nm_t09428525ddf70619(), &*{x_5});
t_7 = Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C1(x_4)) };
t_8 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: t_7, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
return Tstd_Tuple2_9bbf397c { f_0: t_6, f_1: t_8 };
}

pub fn k_strata_kernel_capabilities_apply_remove_3d6bf36a_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_CapabilityName) -> Tstd_Tuple2_19b4253f {
let mut r_1: Tstd_Map_d4f4b733;
let mut x_2: Tstd_Map_d4f4b733;
let mut t_3: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>;
let mut x_4: u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>;
let mut x_6: Tstd_Map_d4f4b733;
let mut t_7: Big;
let mut t_8: Big;
let mut x_9: u8;
let mut t_10: u8;
let mut r_11: Tstd_Option_036c948e;
let mut x_12: Tstd_Option_036c948e;
let mut r_15: Tstrata_types_Result_bf59562b;
let mut x_16: Tstrata_types_Result_bf59562b;
let mut t_17: Tstrata_types_TenantSchema;
{ let __nm_s = a0.f_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_036c948e::C0 => {
r_1 = k_std_map_empty_c595c352();
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
let mut v_0: Tstd_Map_d4f4b733;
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
r_11 = __nm_cdc8155ce2fe36c78();
}
x_12 = r_11;
if (x_4) != 0 {
let mut t_13: Arc<String>;
t_13 = __nm_cat(__nm_tef37ed78f0917b33(), &*{a1.f_0});
r_15 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_13)) };
} else {
let mut t_14: Arc<String>;
t_14 = __nm_cat(__nm_t419f449add0eae9d(), &*{a1.f_0});
r_15 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_14)) };
}
x_16 = r_15;
t_17 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: x_12, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
return Tstd_Tuple2_19b4253f { f_0: x_16, f_1: t_17 };
}

pub fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_40: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0.f_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_036c948e::C0 => {
r_40 = a1;
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
let mut v_0: Tstd_Map_d4f4b733;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_10: Arc<Vec<Arc<String>>>;
let mut x_11: Arc<Vec<Arc<String>>>;
let mut t_12: Arc<Vec<Tstd_Tuple2_50e573b2>>;
let mut t_13: Arc<Vec<Arc<String>>>;
let mut t_15: u64;
let mut t_16: u64;
v_0 = __f0;
x_1 = k_std_map_size_130262b0(v_0.clone());
t_2 = k_strata_kernel_limits_MAX_CAPABILITIES_0b0ce2a3(0u8);
t_3 = __nm_blt(t_2, x_1.clone());
if (t_3) != 0 {
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Big;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
t_4 = __nm_bdec(x_1);
t_5 = __nm_cat(__nm_t59cd9d22f132bbb7(), &*{t_4});
t_6 = __nm_cat(t_5, &*{" capabilities is more than the maximum of "});
t_7 = k_strata_kernel_limits_MAX_CAPABILITIES_0b0ce2a3(0u8);
t_8 = __nm_bdec(t_7);
t_9 = __nm_cat(t_6, &*{t_8});
r_10 = { let mut __t = a1; let __v = t_9; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_10 = a1;
}
x_11 = r_10;
t_12 = k_std_map_entries_8f7f0b54(v_0);
t_13 = x_11;
t_15 = 0u64;
t_16 = (t_12.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.capabilities.declaration_problems");
let mut t_14: Tstd_Tuple2_50e573b2;
let mut x_18: Arc<String>;
let mut t_19: Tstrata_types_CapabilityName;
let mut x_20: Arc<String>;
let mut x_21: Arc<String>;
let mut t_22: Tstrata_types_CapabilityName;
let mut t_23: u8;
let mut t_24: u8;
let mut r_27: Arc<Vec<Arc<String>>>;
let mut x_28: Arc<Vec<Arc<String>>>;
let mut t_29: u8;
let mut t_30: u8;
let mut r_32: Arc<Vec<Arc<String>>>;
let mut x_33: Arc<Vec<Arc<String>>>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: u8;
let mut r_38: Arc<Vec<Arc<String>>>;
let mut x_39: Arc<Vec<Arc<String>>>;
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = t_12[__nm_ix(t_15)].clone();
x_18 = t_14.f_0.f_0.clone();
t_19 = t_14.f_1.f_0.clone();
x_20 = t_19.f_0;
x_21 = __nm_cat(__nm_t8a5ffd82d9816364(), &*{x_20.clone()});
t_22 = t_14.f_1.f_0.clone();
t_23 = k_strata_types_CapabilityName_eq_6c4686b9_u(t_14.f_0, t_22);
t_24 = ((t_23) ^ (1u8));
if (t_24) != 0 {
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
t_25 = __nm_cat(x_21.clone(), &*{": held under the key "});
t_26 = __nm_cat(t_25, &*{x_18});
r_27 = { let mut __t = t_13; let __v = t_26; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_27 = t_13;
}
x_28 = r_27;
t_29 = k_strata_kernel_capabilities_well_formed_6bff3368(x_20);
t_30 = ((t_29) ^ (1u8));
if (t_30) != 0 {
let mut t_31: Arc<String>;
t_31 = __nm_cat(x_21.clone(), &*{": an id is a namespace and a name of lower-case letters, digits and underscores, joined by two underscores"});
r_32 = { let mut __t = x_28; let __v = t_31; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_32 = x_28;
}
x_33 = r_32;
t_34 = t_14.f_1.f_1;
t_35 = k_std_str_trim_f3b21b62(t_34);
t_36 = __nm_seq(&*{t_35}, &*{""});
if (t_36) != 0 {
let mut t_37: Arc<String>;
t_37 = __nm_cat(x_21, &*{": a capability needs a name"});
r_38 = { let mut __t = x_33; let __v = t_37; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_38 = x_33;
}
x_39 = r_38;
t_13 = x_39;
t_15 = (t_15).wrapping_add(1u64);
}
r_40 = t_13;
}
_ => {
__nm_trap();
}
}
}
return r_40;
}

pub fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_RoleId, mut a2: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_0: u8;
let mut t_1: u8;
let mut r_23: Tstd_Option_ac72a09a;
t_0 = k_strata_kernel_capabilities_is_product_fo_509ee255(a2.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
r_23 = __nm_ce976b50b3a22bcf2();
} else {
let mut t_2: u8;
let mut t_3: u8;
let mut r_22: Tstd_Option_ac72a09a;
t_2 = k_strata_kernel_capabilities_is_declared_8719de03_u(a0, a2.clone());
t_3 = ((t_2) ^ (1u8));
if (t_3) != 0 {
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_4 = __nm_cat(__nm_t8a5ffd82d9816364(), &*{a2});
t_5 = __nm_cat(t_4, &*{" is neither a platform capability nor declared in the tenant"});
r_22 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_5)) };
} else {
let mut x_6: Tstd_Option_ac72a09a;
let mut x_7: Tstd_Option_ac72a09a;
let mut r_21: Tstd_Option_ac72a09a;
x_6 = k_strata_kernel_capabilities_namespace_of_7626dbd0(a1.f_0.clone());
x_7 = k_strata_kernel_capabilities_namespace_of_7626dbd0(a2.clone());
{ let __nm_s = x_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_21 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_8: Arc<String>;
let mut r_20: Tstd_Option_ac72a09a;
v_8 = __f0;
{ let __nm_s = x_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_20 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_9: Arc<String>;
let mut t_10: u8;
let mut t_11: u8;
let mut r_19: Tstd_Option_ac72a09a;
v_9 = __f0;
t_10 = __nm_seq(&*{v_8.clone()}, &*{v_9.clone()});
t_11 = ((t_10) ^ (1u8));
if (t_11) != 0 {
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
t_12 = __nm_cat(__nm_t8a5ffd82d9816364(), &*{a2});
t_13 = __nm_cat(t_12, &*{" belongs to product "});
t_14 = __nm_cat(t_13, &*{v_9});
t_15 = __nm_cat(t_14, &*{" and role "});
t_16 = __nm_cat(t_15, &*{a1.f_0});
t_17 = __nm_cat(t_16, &*{" to product "});
t_18 = __nm_cat(t_17, &*{v_8});
r_19 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_18)) };
} else {
r_19 = __nm_ce976b50b3a22bcf2();
}
r_20 = r_19;
}
_ => {
__nm_trap();
}
}
}
r_21 = r_20;
}
_ => {
__nm_trap();
}
}
}
r_22 = r_21;
}
r_23 = r_22;
}
return r_23;
}

pub fn k_strata_kernel_capabilities_is_declared_8719de03_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> u8 {
let mut r_3: u8;
{ let __nm_s = a0.f_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_036c948e::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
let mut v_0: Tstd_Map_d4f4b733;
let mut t_1: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>;
let mut t_2: Tstrata_types_CapabilityName;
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
return k_std_str_contains_d3ca5232_u(a0, __nm_t859caa69a48f2d75());
}

pub fn k_strata_kernel_capabilities_namespace_of_7626dbd0(mut a0: Arc<String>) -> Tstd_Option_ac72a09a {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_24: Tstd_Option_ac72a09a;
x_0 = k_std_str_find_f01bda8b_u(a0.clone(), __nm_t859caa69a48f2d75());
t_1 = Big::S(0i64);
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
r_24 = __nm_ce976b50b3a22bcf2();
} else {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u64;
let mut x_6: Arc<String>;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u64;
let mut x_15: Arc<String>;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: u8;
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: u8;
let mut t_22: u8;
let mut r_23: Tstd_Option_ac72a09a;
t_3 = Big::S(0i64);
t_4 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (((__nm_blt(x_0.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), t_3.clone())) | (__nm_blt(__nm_bsub(t_4.clone(), t_3.clone()), x_0.clone())))))))) != 0 {
__nm_fail("strata.kernel.capabilities.namespace_of", &*{"str.slice: range out of bounds"});
} else {
}
t_5 = (((__nm_btos(t_3.clone())) as u64)).wrapping_add(((__nm_btos(x_0.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_3.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_5)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.capabilities.namespace_of", &*{"str.slice: not on character boundaries"});
} else {
}
x_6 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_3)) as u64), ((__nm_btos(x_0.clone())) as u64));
t_7 = Big::S(2i64);
t_8 = __nm_badd(x_0.clone(), t_7);
t_9 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_10 = Big::S(2i64);
t_11 = __nm_badd(x_0, t_10);
t_12 = __nm_bsub(t_9, t_11);
t_13 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_12.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), t_8.clone())) | (__nm_blt(__nm_bsub(t_13.clone(), t_8.clone()), t_12.clone())))))))) != 0 {
__nm_fail("strata.kernel.capabilities.namespace_of", &*{"str.slice: range out of bounds"});
} else {
}
t_14 = (((__nm_btos(t_8.clone())) as u64)).wrapping_add(((__nm_btos(t_12.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_8.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_14)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.capabilities.namespace_of", &*{"str.slice: not on character boundaries"});
} else {
}
x_15 = __nm_sslice(&*{a0}, ((__nm_btos(t_8)) as u64), ((__nm_btos(t_12)) as u64));
t_16 = Big::S(0i64);
t_17 = __nm_bofu(((__nm_sblen(&*{x_6.clone()})) as u128));
t_18 = __nm_blt(t_16, t_17);
t_19 = Big::S(0i64);
t_20 = __nm_bofu(((__nm_sblen(&*{x_15})) as u128));
t_21 = __nm_blt(t_19, t_20);
t_22 = ((t_18) & (t_21));
if (t_22) != 0 {
r_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_6)) };
} else {
r_23 = __nm_ce976b50b3a22bcf2();
}
r_24 = r_23;
}
return r_24;
}

pub fn k_strata_kernel_capabilities_well_formed_6bff3368(mut a0: Arc<String>) -> u8 {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_55: u8;
x_0 = k_std_str_find_f01bda8b_u(a0.clone(), __nm_t859caa69a48f2d75());
t_1 = Big::S(0i64);
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
r_55 = 0u8;
} else {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u64;
let mut x_6: Arc<String>;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u64;
let mut x_15: Arc<String>;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: u8;
let mut r_31: u8;
let mut t_32: u8;
let mut t_33: u8;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: u8;
let mut r_49: u8;
let mut t_50: Big;
let mut t_51: Big;
let mut t_52: u8;
let mut t_53: u8;
let mut t_54: u8;
t_3 = Big::S(0i64);
t_4 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (((__nm_blt(x_0.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), t_3.clone())) | (__nm_blt(__nm_bsub(t_4.clone(), t_3.clone()), x_0.clone())))))))) != 0 {
__nm_fail("strata.kernel.capabilities.well_formed", &*{"str.slice: range out of bounds"});
} else {
}
t_5 = (((__nm_btos(t_3.clone())) as u64)).wrapping_add(((__nm_btos(x_0.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_3.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_5)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.capabilities.well_formed", &*{"str.slice: not on character boundaries"});
} else {
}
x_6 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_3)) as u64), ((__nm_btos(x_0.clone())) as u64));
t_7 = Big::S(2i64);
t_8 = __nm_badd(x_0.clone(), t_7);
t_9 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_10 = Big::S(2i64);
t_11 = __nm_badd(x_0, t_10);
t_12 = __nm_bsub(t_9, t_11);
t_13 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_12.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), t_8.clone())) | (__nm_blt(__nm_bsub(t_13.clone(), t_8.clone()), t_12.clone())))))))) != 0 {
__nm_fail("strata.kernel.capabilities.well_formed", &*{"str.slice: range out of bounds"});
} else {
}
t_14 = (((__nm_btos(t_8.clone())) as u64)).wrapping_add(((__nm_btos(t_12.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_8.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_14)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.capabilities.well_formed", &*{"str.slice: not on character boundaries"});
} else {
}
x_15 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_8)) as u64), ((__nm_btos(t_12)) as u64));
t_16 = Big::S(0i64);
t_17 = __nm_bofu(((__nm_sblen(&*{x_6.clone()})) as u128));
t_18 = __nm_blt(t_16, t_17);
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: u32;
let mut t_21: u8;
let mut r_30: u8;
t_19 = Big::S(0i64);
t_20 = k_std_str_char_at_1cb2f1fd_u(x_6.clone(), t_19);
t_21 = k_std_char_is_ascii_lower_bf9a6c9e(t_20);
if (t_21) != 0 {
let mut t_29: Arc<dyn Fn(u32) -> u8>;
t_29 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_capabilities_well_formed_6bff3368_l_22(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_30 = k_std_str_all_chars_2cab6ee1_u(x_6.clone(), t_29);
} else {
r_30 = 0u8;
}
r_31 = r_30;
} else {
r_31 = 0u8;
}
t_32 = k_std_str_ends_with_8b272ed6_u(x_6, __nm_td7c36502e97d5e8c());
t_33 = ((t_32) ^ (1u8));
t_34 = Big::S(0i64);
t_35 = __nm_bofu(((__nm_sblen(&*{x_15.clone()})) as u128));
t_36 = __nm_blt(t_34, t_35);
if (t_36) != 0 {
let mut t_37: Big;
let mut t_38: u32;
let mut t_39: u8;
let mut r_48: u8;
t_37 = Big::S(0i64);
t_38 = k_std_str_char_at_1cb2f1fd_u(x_15.clone(), t_37);
t_39 = k_std_char_is_ascii_lower_bf9a6c9e(t_38);
if (t_39) != 0 {
let mut t_47: Arc<dyn Fn(u32) -> u8>;
t_47 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_capabilities_well_formed_6bff3368_l_40(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_48 = k_std_str_all_chars_2cab6ee1_u(x_15, t_47);
} else {
r_48 = 0u8;
}
r_49 = r_48;
} else {
r_49 = 0u8;
}
t_50 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
t_51 = Big::S(128i64);
t_52 = __nm_ble(t_50, t_51);
t_53 = ((r_49) & (t_52));
t_54 = ((t_33) & (t_53));
r_55 = ((r_31) & (t_54));
}
return r_55;
}

pub fn k_strata_kernel_capabilities_well_formed_6bff3368_l_22(mut a0: u32) -> u8 {
let mut t_23: u8;
let mut r_28: u8;
t_23 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_23) != 0 {
r_28 = 1u8;
} else {
let mut t_24: u8;
let mut r_27: u8;
t_24 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_24) != 0 {
r_27 = 1u8;
} else {
let mut t_25: Big;
let mut t_26: Big;
t_25 = k_std_char_code_b1b749bb(a0);
t_26 = Big::S(95i64);
r_27 = __nm_beq(t_25, t_26);
}
r_28 = r_27;
}
return r_28;
}

pub fn k_strata_kernel_capabilities_well_formed_6bff3368_l_40(mut a0: u32) -> u8 {
let mut t_41: u8;
let mut r_46: u8;
t_41 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_41) != 0 {
r_46 = 1u8;
} else {
let mut t_42: u8;
let mut r_45: u8;
t_42 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_42) != 0 {
r_45 = 1u8;
} else {
let mut t_43: Big;
let mut t_44: Big;
t_43 = k_std_char_code_b1b749bb(a0);
t_44 = Big::S(95i64);
r_45 = __nm_beq(t_43, t_44);
}
r_46 = r_45;
}
return r_46;
}

struct __nm_Ks {
__nm_cdc8155ce2fe36c78: std::cell::RefCell<Option<Tstd_Option_036c948e>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_t09428525ddf70619: std::cell::RefCell<Option<Arc<String>>>,
__nm_t419f449add0eae9d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t59cd9d22f132bbb7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t859caa69a48f2d75: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8a5ffd82d9816364: std::cell::RefCell<Option<Arc<String>>>,
__nm_td7c36502e97d5e8c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tef37ed78f0917b33: std::cell::RefCell<Option<Arc<String>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_cdc8155ce2fe36c78: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_t09428525ddf70619: std::cell::RefCell::new(None), __nm_t419f449add0eae9d: std::cell::RefCell::new(None), __nm_t59cd9d22f132bbb7: std::cell::RefCell::new(None), __nm_t859caa69a48f2d75: std::cell::RefCell::new(None), __nm_t8a5ffd82d9816364: std::cell::RefCell::new(None), __nm_td7c36502e97d5e8c: std::cell::RefCell::new(None), __nm_tef37ed78f0917b33: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_cdc8155ce2fe36c78() -> Tstd_Option_036c948e { __NM_KS.with(|k| __nm_kget(&k.__nm_cdc8155ce2fe36c78, || Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_t09428525ddf70619() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t09428525ddf70619, || Arc::new(String::from("define capability ")))) }
#[inline]
fn __nm_t419f449add0eae9d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t419f449add0eae9d, || Arc::new(String::from("no capability ")))) }
#[inline]
fn __nm_t59cd9d22f132bbb7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t59cd9d22f132bbb7, || Arc::new(String::from("limit: ")))) }
#[inline]
fn __nm_t859caa69a48f2d75() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t859caa69a48f2d75, || Arc::new(String::from("__")))) }
#[inline]
fn __nm_t8a5ffd82d9816364() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8a5ffd82d9816364, || Arc::new(String::from("capability ")))) }
#[inline]
fn __nm_td7c36502e97d5e8c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td7c36502e97d5e8c, || Arc::new(String::from("_")))) }
#[inline]
fn __nm_tef37ed78f0917b33() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tef37ed78f0917b33, || Arc::new(String::from("remove capability ")))) }

