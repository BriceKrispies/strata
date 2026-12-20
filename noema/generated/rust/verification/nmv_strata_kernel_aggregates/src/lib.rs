#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc::*;
use nmv_std_cmp::*;
use nmv_std_eq::*;
use nmv_std_f64::*;
use nmv_std_int::*;
use nmv_std_json::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_kernel_debug_cyc_1::*;
use nmv_strata_kernel_intent::*;
use nmv_strata_kernel_json::*;
use nmv_strata_kernel_limits::*;
use nmv_strata_kernel_model::*;
use nmv_strata_kernel_types::*;
use nmv_strata_types_1::*;

pub fn k_strata_kernel_aggregates_aggregates_of_f9b6f456(mut a0: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_types_AggregateDef>> {
let mut v_0: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut r_1: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7a94a80::C0 => {
r_1 = k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970();
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_0 = __f0;
r_1 = v_0;
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970__nm_init() -> Arc<Vec<Tstrata_types_AggregateDef>> {
return Arc::new(Vec::<Tstrata_types_AggregateDef>::new());
}

pub fn k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970() -> Arc<Vec<Tstrata_types_AggregateDef>> { __nm_konst(3571828615319584405u64, "k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970", k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970__nm_init) }

pub fn k_strata_kernel_aggregates_declared_of_bb9a615b(mut a0: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_types_FieldId>> {
let mut v_0: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_1: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_1 = k_strata_kernel_aggregates_declared_of_bb9a615b_k81d7ab1a();
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_0 = __f0;
r_1 = v_0;
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_aggregates_declared_of_bb9a615b_k81d7ab1a__nm_init() -> Arc<Vec<Tstrata_types_FieldId>> {
return Arc::new(Vec::<Tstrata_types_FieldId>::new());
}

pub fn k_strata_kernel_aggregates_declared_of_bb9a615b_k81d7ab1a() -> Arc<Vec<Tstrata_types_FieldId>> { __nm_konst(7868281291419740302u64, "k_strata_kernel_aggregates_declared_of_bb9a615b_k81d7ab1a", k_strata_kernel_aggregates_declared_of_bb9a615b_k81d7ab1a__nm_init) }

pub fn k_strata_kernel_aggregates_groupable_a46a7dc0(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0;
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_6 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_aggregates_named_field_bc1da15c_u(mut a0: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a2: Arc<Vec<Tstrata_types_FieldId>>, mut a3: Tstrata_types_ObjectTypeDef, mut a4: Arc<String>, mut a5: Tstrata_types_FieldId, mut a6: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut x_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut r_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_11: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_13: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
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
let mut t_25: Arc<String> = Arc::new(String::new());
let mut v_26: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut r_41: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_42: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_strata_types_FieldId_eq_929a38f5(a5.clone());
x_1 = k_std_array_any_5fb98682_u(t_0, a2);
if (x_1) != 0 {
r_10 = a0;
} else {
t_2 = k_strata_kernel_aggregates_named_field_bc1da15c_u_k20d10ae1();
t_3 = __nm_cat(a1.clone(), &*{t_2});
t_4 = __nm_cat(t_3, &*{a4.clone()});
t_5 = k_strata_kernel_aggregates_named_field_bc1da15c_u_kd63702e2();
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = __nm_cat(t_6, &*{a5.f_0.clone()});
t_8 = k_strata_kernel_aggregates_named_field_bc1da15c_u_kc0706152();
t_9 = __nm_cat(t_7, &*{t_8});
r_10 = { let mut __t = a0; let __v = t_9; __nm_push("strata.kernel.aggregates.named_field", &mut __t, __v); __t };
}
x_11 = r_10;
t_12 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_13 = k_std_map_get_57f6cd71_u(t_12, a3.f_2, a5.clone());
{ let __nm_s = x_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_14 = k_strata_kernel_aggregates_named_field_bc1da15c_u_k20d10ae1();
t_15 = __nm_cat(a1, &*{t_14});
t_16 = __nm_cat(t_15, &*{a4});
t_17 = k_strata_kernel_aggregates_named_field_bc1da15c_u_kd63702e2();
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = __nm_cat(t_18, &*{a5.f_0});
t_20 = k_strata_kernel_aggregates_named_field_bc1da15c_u_kcbb10b64();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = a3.f_0.f_0;
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_aggregates_named_field_bc1da15c_u_k2caad677();
t_25 = __nm_cat(t_23, &*{t_24});
r_42 = { let mut __t = x_11; let __v = t_25; __nm_push("strata.kernel.aggregates.named_field", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_26 = __f0;
t_27 = (&*(a6))(v_26.f_2.clone());
t_28 = ((t_27) ^ (1u8));
if (t_28) != 0 {
t_29 = k_strata_kernel_aggregates_named_field_bc1da15c_u_k20d10ae1();
t_30 = __nm_cat(a1, &*{t_29});
t_31 = __nm_cat(t_30, &*{a4});
t_32 = k_strata_kernel_aggregates_named_field_bc1da15c_u_kd63702e2();
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = __nm_cat(t_33, &*{a5.f_0});
t_35 = k_strata_kernel_aggregates_named_field_bc1da15c_u_kb840a58e();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = k_strata_kernel_types_FieldType_name_f8696b0f(v_26.f_2);
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = k_strata_kernel_aggregates_named_field_bc1da15c_u_k2ce5b401();
t_40 = __nm_cat(t_38, &*{t_39});
r_41 = { let mut __t = x_11; let __v = t_40; __nm_push("strata.kernel.aggregates.named_field", &mut __t, __v); __t };
} else {
r_41 = x_11;
}
r_42 = r_41;
}
_ => {
__nm_trap();
}
}
}
return r_42;
}

fn k_strata_kernel_aggregates_named_field_bc1da15c_u_k20d10ae1__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_aggregates_named_field_bc1da15c_u_k20d10ae1() -> Arc<String> { __nm_konst(9670319121722057948u64, "k_strata_kernel_aggregates_named_field_bc1da15c_u_k20d10ae1", k_strata_kernel_aggregates_named_field_bc1da15c_u_k20d10ae1__nm_init) }

fn k_strata_kernel_aggregates_named_field_bc1da15c_u_k2caad677__nm_init() -> Arc<String> {
return Arc::new(String::from(" lacks"));
}

pub fn k_strata_kernel_aggregates_named_field_bc1da15c_u_k2caad677() -> Arc<String> { __nm_konst(10079498580846779739u64, "k_strata_kernel_aggregates_named_field_bc1da15c_u_k2caad677", k_strata_kernel_aggregates_named_field_bc1da15c_u_k2caad677__nm_init) }

fn k_strata_kernel_aggregates_named_field_bc1da15c_u_k2ce5b401__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not one this aggregate admits"));
}

pub fn k_strata_kernel_aggregates_named_field_bc1da15c_u_k2ce5b401() -> Arc<String> { __nm_konst(4172450349263560584u64, "k_strata_kernel_aggregates_named_field_bc1da15c_u_k2ce5b401", k_strata_kernel_aggregates_named_field_bc1da15c_u_k2ce5b401__nm_init) }

fn k_strata_kernel_aggregates_named_field_bc1da15c_u_kb840a58e__nm_init() -> Arc<String> {
return Arc::new(String::from(" of type "));
}

pub fn k_strata_kernel_aggregates_named_field_bc1da15c_u_kb840a58e() -> Arc<String> { __nm_konst(6049600468713752842u64, "k_strata_kernel_aggregates_named_field_bc1da15c_u_kb840a58e", k_strata_kernel_aggregates_named_field_bc1da15c_u_kb840a58e__nm_init) }

fn k_strata_kernel_aggregates_named_field_bc1da15c_u_kc0706152__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a declared field"));
}

pub fn k_strata_kernel_aggregates_named_field_bc1da15c_u_kc0706152() -> Arc<String> { __nm_konst(5464284303571181396u64, "k_strata_kernel_aggregates_named_field_bc1da15c_u_kc0706152", k_strata_kernel_aggregates_named_field_bc1da15c_u_kc0706152__nm_init) }

fn k_strata_kernel_aggregates_named_field_bc1da15c_u_kcbb10b64__nm_init() -> Arc<String> {
return Arc::new(String::from(", which "));
}

pub fn k_strata_kernel_aggregates_named_field_bc1da15c_u_kcbb10b64() -> Arc<String> { __nm_konst(14203586121797087249u64, "k_strata_kernel_aggregates_named_field_bc1da15c_u_kcbb10b64", k_strata_kernel_aggregates_named_field_bc1da15c_u_kcbb10b64__nm_init) }

fn k_strata_kernel_aggregates_named_field_bc1da15c_u_kd63702e2__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_aggregates_named_field_bc1da15c_u_kd63702e2() -> Arc<String> { __nm_konst(774447259904823515u64, "k_strata_kernel_aggregates_named_field_bc1da15c_u_kd63702e2", k_strata_kernel_aggregates_named_field_bc1da15c_u_kd63702e2__nm_init) }

pub fn k_strata_kernel_aggregates_orderable_bbc8a36a(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0;
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstrata_types_QueryDef>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut x_7: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_16: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_17: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut x_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_22: Tstd_Tuple2_6ad711f0 = Tstd_Tuple2_6ad711f0::__nm_zero();
let mut t_23: Tstd_Tuple2_6ad711f0 = Tstd_Tuple2_6ad711f0::__nm_zero();
let mut t_24: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_28: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_29: u8 = 0u8;
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut r_39: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_40: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_41: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_42: u8 = 0u8;
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut r_48: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_50: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_51: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut x_52: Tstd_Tuple2_6ad711f0 = Tstd_Tuple2_6ad711f0::__nm_zero();
let mut x_53: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: u8 = 0u8;
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Big = Big::default();
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Big = Big::default();
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut r_69: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_70: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_71: Tstd_Set_5459b631 = Tstd_Set_5459b631::__nm_zero();
let mut t_72: Tstd_Tuple2_ed404424 = Tstd_Tuple2_ed404424::__nm_zero();
let mut t_73: Tstd_Tuple2_ed404424 = Tstd_Tuple2_ed404424::__nm_zero();
let mut t_74: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut x_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>>);
let mut x_83: u8 = 0u8;
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut r_86: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_87: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_88: Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>>);
let mut x_89: Tstd_Set_5459b631 = Tstd_Set_5459b631::__nm_zero();
let mut t_90: u8 = 0u8;
let mut t_91: u32 = 0u32;
let mut t_92: u8 = 0u8;
let mut t_93: u8 = 0u8;
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Big = Big::default();
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: u32 = 0u32;
let mut t_104: Big = Big::default();
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut r_107: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_108: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_109: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut r_113: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut v_116: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_127: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut v_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_141: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut v_144: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_147: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut v_150: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_153: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut v_156: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_159: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_160: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_161: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_162: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut r_165: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_166: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_167: Arc<String> = Arc::new(String::new());
let mut t_168: u8 = 0u8;
let mut v_180: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut r_181: u8 = 0u8;
let mut r_190: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_191: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_192: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_193: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_194: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut r_195: u8 = 0u8;
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Arc<String> = Arc::new(String::new());
let mut r_198: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_199: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_200: Big = Big::default();
let mut t_201: Big = Big::default();
let mut t_202: u8 = 0u8;
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Arc<String> = Arc::new(String::new());
let mut r_205: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_206: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_207: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_208: u32 = 0u32;
let mut t_209: u8 = 0u8;
let mut t_210: u32 = 0u32;
let mut t_211: u8 = 0u8;
let mut t_212: u8 = 0u8;
let mut t_213: Arc<String> = Arc::new(String::new());
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: Arc<String> = Arc::new(String::new());
let mut t_216: Arc<String> = Arc::new(String::new());
let mut t_217: Big = Big::default();
let mut t_218: Arc<String> = Arc::new(String::new());
let mut t_219: Arc<String> = Arc::new(String::new());
let mut t_220: Arc<String> = Arc::new(String::new());
let mut t_221: Arc<String> = Arc::new(String::new());
let mut t_222: u32 = 0u32;
let mut t_223: Big = Big::default();
let mut t_224: Arc<String> = Arc::new(String::new());
let mut t_225: Arc<String> = Arc::new(String::new());
let mut v_226: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_227: u8 = 0u8;
let mut t_228: Arc<String> = Arc::new(String::new());
let mut t_229: Arc<String> = Arc::new(String::new());
let mut r_230: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_231: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_232: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_233: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_234: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_235: u8 = 0u8;
let mut v_236: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut r_237: u8 = 0u8;
let mut t_238: u8 = 0u8;
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Arc<String> = Arc::new(String::new());
let mut r_241: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_242: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_243: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_244: Arc<String> = Arc::new(String::new());
let mut t_245: Arc<String> = Arc::new(String::new());
let mut v_246: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_247: u8 = 0u8;
let mut t_248: Arc<String> = Arc::new(String::new());
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Arc<String> = Arc::new(String::new());
let mut r_251: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_252: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_253: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_254: Arc<String> = Arc::new(String::new());
let mut t_255: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_256: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_257: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_258: u32 = 0u32;
let mut t_259: Arc<String> = Arc::new(String::new());
let mut t_260: Arc<String> = Arc::new(String::new());
let mut t_261: Big = Big::default();
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Arc<String> = Arc::new(String::new());
let mut r_264: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_265: u32 = 0u32;
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Big = Big::default();
let mut t_269: Arc<String> = Arc::new(String::new());
let mut t_270: Arc<String> = Arc::new(String::new());
let mut r_271: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_272: u32 = 0u32;
let mut t_273: Arc<String> = Arc::new(String::new());
let mut t_274: Arc<String> = Arc::new(String::new());
let mut t_275: Big = Big::default();
let mut t_276: Arc<String> = Arc::new(String::new());
let mut t_277: Arc<String> = Arc::new(String::new());
let mut r_278: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_279: u32 = 0u32;
let mut t_280: Arc<String> = Arc::new(String::new());
let mut t_281: Arc<String> = Arc::new(String::new());
let mut t_282: Big = Big::default();
let mut t_283: Arc<String> = Arc::new(String::new());
let mut t_284: Arc<String> = Arc::new(String::new());
let mut r_285: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_286: u32 = 0u32;
let mut t_287: Arc<String> = Arc::new(String::new());
let mut t_288: Arc<String> = Arc::new(String::new());
let mut t_289: Big = Big::default();
let mut t_290: Arc<String> = Arc::new(String::new());
let mut t_291: Arc<String> = Arc::new(String::new());
let mut r_292: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_293: Arc<String> = Arc::new(String::new());
let mut t_294: Arc<String> = Arc::new(String::new());
let mut t_295: u32 = 0u32;
let mut t_296: Big = Big::default();
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Arc<String> = Arc::new(String::new());
let mut t_299: Arc<String> = Arc::new(String::new());
let mut t_300: Arc<String> = Arc::new(String::new());
let mut t_301: Arc<dyn Fn(u32) -> Arc<String>> = (Arc::new(|_p0: u32| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(u32) -> Arc<String>>);
let mut t_302: Arc<String> = Arc::new(String::new());
let mut t_303: Arc<String> = Arc::new(String::new());
let mut v_304: u32 = 0u32;
let mut t_305: u8 = 0u8;
let mut t_306: u32 = 0u32;
let mut t_307: u8 = 0u8;
let mut t_308: u8 = 0u8;
let mut t_309: Arc<String> = Arc::new(String::new());
let mut t_310: Arc<String> = Arc::new(String::new());
let mut t_311: u32 = 0u32;
let mut t_312: Big = Big::default();
let mut t_313: Arc<String> = Arc::new(String::new());
let mut t_314: Arc<String> = Arc::new(String::new());
let mut t_315: Arc<String> = Arc::new(String::new());
let mut t_316: Arc<String> = Arc::new(String::new());
let mut t_317: Arc<dyn Fn(u32) -> Arc<String>> = (Arc::new(|_p0: u32| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(u32) -> Arc<String>>);
let mut t_318: Arc<String> = Arc::new(String::new());
let mut t_319: Arc<String> = Arc::new(String::new());
let mut r_320: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_321: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_322: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_323: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_324: Tstd_Tuple2_ed404424 = Tstd_Tuple2_ed404424::__nm_zero();
let mut r_325: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_326: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_327: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_328: Arc<Vec<Tstrata_types_ViewDef>> = Arc::new(Vec::new());
let mut t_329: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_330: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_331: u64 = 0u64;
let mut t_332: u64 = 0u64;
let mut t_334: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_335: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_336: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_337: u64 = 0u64;
let mut t_338: u64 = 0u64;
let mut t_340: Tstd_Option_b8b0810d = Tstd_Option_b8b0810d::__nm_zero();
let mut v_341: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_342: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_343: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_344: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_345: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_348: Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8> = (Arc::new(|_p0: Tstrata_types_AggregateDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>);
let mut t_349: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_350: u8 = 0u8;
let mut t_351: Arc<String> = Arc::new(String::new());
let mut t_352: Arc<String> = Arc::new(String::new());
let mut t_353: Arc<String> = Arc::new(String::new());
let mut t_354: Arc<String> = Arc::new(String::new());
let mut t_355: Arc<String> = Arc::new(String::new());
let mut t_356: Arc<String> = Arc::new(String::new());
let mut t_357: Arc<String> = Arc::new(String::new());
let mut t_358: Arc<String> = Arc::new(String::new());
let mut t_359: Arc<String> = Arc::new(String::new());
let mut t_360: Arc<String> = Arc::new(String::new());
let mut t_361: Arc<String> = Arc::new(String::new());
let mut t_362: Arc<String> = Arc::new(String::new());
let mut t_363: Arc<String> = Arc::new(String::new());
let mut r_364: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_365: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_366: Big = Big::default();
let mut t_367: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_368: Big = Big::default();
let mut t_369: u8 = 0u8;
let mut t_370: Big = Big::default();
let mut t_371: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_372: Big = Big::default();
let mut t_373: u8 = 0u8;
let mut t_374: u8 = 0u8;
let mut t_375: u8 = 0u8;
let mut t_376: u8 = 0u8;
let mut t_377: Arc<String> = Arc::new(String::new());
let mut t_378: Arc<String> = Arc::new(String::new());
let mut t_379: Arc<String> = Arc::new(String::new());
let mut t_380: Arc<String> = Arc::new(String::new());
let mut t_381: Arc<String> = Arc::new(String::new());
let mut t_382: Arc<String> = Arc::new(String::new());
let mut t_383: Arc<String> = Arc::new(String::new());
let mut t_384: Arc<String> = Arc::new(String::new());
let mut r_385: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_386: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_387: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_388: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_389: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_std_map_values_2725ca6a(a0.f_8.clone());
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.aggregates.problems");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
x_6 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(t_2.clone());
x_7 = k_strata_kernel_aggregates_declared_of_bb9a615b(t_2.clone());
t_8 = __nm_bofu((((x_6.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_beq(t_8, t_9);
t_11 = __nm_bofu((((x_7.len() as u64)) as u128));
t_12 = Big::S(0i64);
t_13 = __nm_beq(t_11, t_12);
t_14 = ((t_10) & (t_13));
if (t_14) != 0 {
r_326 = t_1;
} else {
t_15 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_16 = k_std_map_get_72d7be2b_u(t_15, a0.f_1.clone(), t_2.f_1);
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_325 = t_1;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_17 = __f0;
t_18 = k_strata_kernel_aggregates_problems_17b05020_u_k24c379cb();
t_19 = t_2.f_0.f_0;
x_20 = __nm_cat(t_18, &*{t_19});
t_21 = k_std_set_empty_2e508217();
t_22 = Tstd_Tuple2_6ad711f0 { f_0: t_1, f_1: t_21 };
t_23 = t_22;
t_25 = 0u64;
t_26 = (x_7.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.aggregates.problems");
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = x_7[__nm_ix(t_25)].clone();
t_28 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_29 = k_std_map_has_e02d1ba1_u(t_28, v_17.f_2.clone(), t_24.clone());
if (t_29) != 0 {
r_39 = t_23.f_0;
} else {
t_30 = k_strata_kernel_aggregates_problems_17b05020_u_k1b1a4166();
t_31 = __nm_cat(x_20.clone(), &*{t_30});
t_32 = __nm_cat(t_31, &*{t_24.f_0.clone()});
t_33 = k_strata_kernel_aggregates_problems_17b05020_u_kf642f233();
t_34 = __nm_cat(t_32, &*{t_33});
t_35 = v_17.f_0.f_0.clone();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = k_strata_kernel_aggregates_problems_17b05020_u_k91b8dceb();
t_38 = __nm_cat(t_36, &*{t_37});
r_39 = { let mut __t = t_23.f_0; let __v = t_38; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
x_40 = r_39;
t_41 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_42 = k_std_set_has_f402d93c_u(t_41, t_23.f_1.clone(), t_24.clone());
if (t_42) != 0 {
t_43 = k_strata_kernel_aggregates_problems_17b05020_u_k1b1a4166();
t_44 = __nm_cat(x_20.clone(), &*{t_43});
t_45 = __nm_cat(t_44, &*{t_24.f_0.clone()});
t_46 = k_strata_kernel_aggregates_problems_17b05020_u_k15afe4ea();
t_47 = __nm_cat(t_45, &*{t_46});
r_48 = { let mut __t = x_40; let __v = t_47; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_48 = x_40;
}
x_49 = r_48;
t_50 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_51 = k_std_set_insert_7629e770_u(t_50, t_23.f_1, t_24);
t_23 = Tstd_Tuple2_6ad711f0 { f_0: x_49, f_1: t_51 };
t_25 = (t_25).wrapping_add(1u64);
}
x_52 = t_23;
x_53 = x_52.f_0;
t_54 = k_strata_kernel_limits_MAX_AGGREGATES_PER__65799278(0u8);
t_55 = __nm_bofu((((x_6.len() as u64)) as u128));
t_56 = __nm_blt(t_54, t_55);
if (t_56) != 0 {
t_57 = k_strata_kernel_aggregates_problems_17b05020_u_kb7ffb8d2();
t_58 = __nm_cat(t_57, &*{x_20.clone()});
t_59 = k_strata_kernel_aggregates_problems_17b05020_u_k30f30443();
t_60 = __nm_cat(t_58, &*{t_59});
t_61 = __nm_bofu((((x_6.len() as u64)) as u128));
t_62 = __nm_bdec(t_61);
t_63 = __nm_cat(t_60, &*{t_62});
t_64 = k_strata_kernel_aggregates_problems_17b05020_u_k176f0f65();
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = k_strata_kernel_limits_MAX_AGGREGATES_PER__65799278(0u8);
t_67 = __nm_bdec(t_66);
t_68 = __nm_cat(t_65, &*{t_67});
r_69 = { let mut __t = x_53; let __v = t_68; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_69 = x_53;
}
x_70 = r_69;
t_71 = k_std_set_empty_2988aa5d();
t_72 = Tstd_Tuple2_ed404424 { f_0: t_71, f_1: x_70 };
t_73 = t_72;
t_75 = 0u64;
t_76 = (x_6.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.aggregates.problems");
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = x_6[__nm_ix(t_75)].clone();
t_78 = k_strata_kernel_aggregates_problems_17b05020_u_kc97be453();
t_79 = __nm_cat(x_20.clone(), &*{t_78});
t_80 = t_74.f_0.f_0.clone();
x_81 = __nm_cat(t_79, &*{t_80});
t_82 = { (Arc::new(move |_a0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering> { k_strata_types_AggregateId_cmp_639224e4(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>>) };
x_83 = k_std_set_has_1d897544_u(t_82, t_73.f_0.clone(), t_74.f_0.clone());
if (x_83) != 0 {
t_84 = k_strata_kernel_aggregates_problems_17b05020_u_k6fa9fcc2();
t_85 = __nm_cat(x_81.clone(), &*{t_84});
r_86 = { let mut __t = t_73.f_1; let __v = t_85; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_86 = t_73.f_1;
}
x_87 = r_86;
t_88 = { (Arc::new(move |_a0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering> { k_strata_types_AggregateId_cmp_639224e4(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>>) };
x_89 = k_std_set_insert_5be38d10_u(t_88, t_73.f_0, t_74.f_0.clone());
t_90 = (((t_74.f_7.clone()) == (0u32)) as u8);
t_91 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_92 = (((t_91) < (t_74.f_7.clone())) as u8);
t_93 = ((t_90) | (t_92));
if (t_93) != 0 {
t_94 = k_strata_kernel_aggregates_problems_17b05020_u_kb7ffb8d2();
t_95 = __nm_cat(t_94, &*{x_81.clone()});
t_96 = k_strata_kernel_aggregates_problems_17b05020_u_k637b075b();
t_97 = __nm_cat(t_95, &*{t_96});
t_98 = __nm_bofu(((t_74.f_7.clone()) as u128));
t_99 = __nm_bdec(t_98);
t_100 = __nm_cat(t_97, &*{t_99});
t_101 = k_strata_kernel_aggregates_problems_17b05020_u_kcd7d19f2();
t_102 = __nm_cat(t_100, &*{t_101});
t_103 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_104 = __nm_bofu(((t_103) as u128));
t_105 = __nm_bdec(t_104);
t_106 = __nm_cat(t_102, &*{t_105});
r_107 = { let mut __t = x_87; let __v = t_106; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_107 = x_87;
}
x_108 = r_107;
{ let __nm_s = t_74.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
{ let __nm_s = t_74.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_113 = x_108;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_109 = __f0.clone();
t_110 = k_strata_kernel_aggregates_problems_17b05020_u_k912ed77f();
t_111 = __nm_cat(x_81.clone(), &*{t_110});
t_112 = __nm_cat(t_111, &*{v_109.f_0});
r_113 = { let mut __t = x_108; let __v = t_112; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_160 = r_113;
}
__nm_Tstrata_types_AggregateKind::C1 => {
{ let __nm_s = t_74.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_114 = k_strata_kernel_aggregates_problems_17b05020_u_k7f6e39bf();
t_115 = __nm_cat(x_81.clone(), &*{t_114});
r_127 = { let mut __t = x_108; let __v = t_115; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_116 = __f0.clone();
t_117 = k_strata_kernel_aggregates_problems_17b05020_u_k9877b1cc();
t_126 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_118(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_127 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_108, x_81.clone(), x_7.clone(), v_17.clone(), t_117, v_116, t_126);
}
_ => {
__nm_trap();
}
}
}
r_160 = r_127;
}
__nm_Tstrata_types_AggregateKind::C2 => {
{ let __nm_s = t_74.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_128 = k_strata_kernel_aggregates_problems_17b05020_u_k5d327ef4();
t_129 = __nm_cat(x_81.clone(), &*{t_128});
r_141 = { let mut __t = x_108; let __v = t_129; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_130 = __f0.clone();
t_131 = k_strata_kernel_aggregates_problems_17b05020_u_k9877b1cc();
t_140 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_132(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_141 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_108, x_81.clone(), x_7.clone(), v_17.clone(), t_131, v_130, t_140);
}
_ => {
__nm_trap();
}
}
}
r_160 = r_141;
}
__nm_Tstrata_types_AggregateKind::C3 => {
{ let __nm_s = t_74.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_142 = k_strata_kernel_aggregates_problems_17b05020_u_kcbdf9924();
t_143 = __nm_cat(x_81.clone(), &*{t_142});
r_147 = { let mut __t = x_108; let __v = t_143; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_144 = __f0.clone();
t_145 = k_strata_kernel_aggregates_problems_17b05020_u_k9b62127a();
t_146 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_orderable_bbc8a36a(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_147 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_108, x_81.clone(), x_7.clone(), v_17.clone(), t_145, v_144, t_146);
}
_ => {
__nm_trap();
}
}
}
r_160 = r_147;
}
__nm_Tstrata_types_AggregateKind::C4 => {
{ let __nm_s = t_74.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_148 = k_strata_kernel_aggregates_problems_17b05020_u_kb66a776a();
t_149 = __nm_cat(x_81.clone(), &*{t_148});
r_153 = { let mut __t = x_108; let __v = t_149; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_150 = __f0.clone();
t_151 = k_strata_kernel_aggregates_problems_17b05020_u_k9b62127a();
t_152 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_orderable_bbc8a36a(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_153 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_108, x_81.clone(), x_7.clone(), v_17.clone(), t_151, v_150, t_152);
}
_ => {
__nm_trap();
}
}
}
r_160 = r_153;
}
__nm_Tstrata_types_AggregateKind::C5 => {
{ let __nm_s = t_74.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_154 = k_strata_kernel_aggregates_problems_17b05020_u_ke2b91856();
t_155 = __nm_cat(x_81.clone(), &*{t_154});
r_159 = { let mut __t = x_108; let __v = t_155; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_156 = __f0.clone();
t_157 = k_strata_kernel_aggregates_problems_17b05020_u_k9b62127a();
t_158 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_orderable_bbc8a36a(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_159 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_108, x_81.clone(), x_7.clone(), v_17.clone(), t_157, v_156, t_158);
}
_ => {
__nm_trap();
}
}
}
r_160 = r_159;
}
_ => {
__nm_trap();
}
}
}
x_161 = r_160;
{ let __nm_s = t_74.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
{ let __nm_s = t_74.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
r_165 = x_161;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_162 = __f0.clone();
t_163 = k_strata_kernel_aggregates_problems_17b05020_u_kbd19b62f();
t_164 = __nm_cat(x_81.clone(), &*{t_163});
r_165 = { let mut __t = x_161; let __v = t_164; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_192 = r_165;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_166 = __f0.clone();
t_167 = k_strata_kernel_aggregates_problems_17b05020_u_k2d447452();
t_168 = k_strata_kernel_aggregates_roll_up_02d74ad1(t_74.clone());
if (t_168) != 0 {
r_191 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_169(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
} else {
{ let __nm_s = t_74.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
r_181 = 0u8;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_180 = __f0.clone();
r_181 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_181) != 0 {
r_190 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_182(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
} else {
r_190 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_groupable_a46a7dc0(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
}
r_191 = r_190;
}
r_192 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_161, x_81.clone(), x_7.clone(), v_17.clone(), t_167, v_166, r_191);
}
_ => {
__nm_trap();
}
}
}
x_193 = r_192;
{ let __nm_s = t_74.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2ff8609c::C0 => {
r_233 = x_193;
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_194 = __f0.clone();
{ let __nm_s = t_74.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
r_195 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C1 => {
r_195 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C2 => {
r_195 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C3 => {
r_195 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C4 => {
r_195 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C5 => {
r_195 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_195) != 0 {
t_196 = k_strata_kernel_aggregates_problems_17b05020_u_k36d5b1cc();
t_197 = __nm_cat(x_81.clone(), &*{t_196});
r_198 = { let mut __t = x_193; let __v = t_197; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_198 = x_193;
}
x_199 = r_198;
t_200 = k_std_set_size_906a4d9b(v_194.f_0);
t_201 = Big::S(0i64);
t_202 = __nm_beq(t_200, t_201);
if (t_202) != 0 {
t_203 = k_strata_kernel_aggregates_problems_17b05020_u_ka2947b2d();
t_204 = __nm_cat(x_81.clone(), &*{t_203});
r_205 = { let mut __t = x_199; let __v = t_204; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_205 = x_199;
}
x_206 = r_205;
x_207 = x_206;
{ let __nm_s = v_194.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_232 = x_207;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_208 = __f0;
t_209 = (((v_208) == (0u32)) as u8);
t_210 = k_strata_kernel_limits_MAX_SUMMARY_FAN_OUT_392c7181(0u8);
t_211 = (((t_210) < (v_208)) as u8);
t_212 = ((t_209) | (t_211));
if (t_212) != 0 {
t_213 = k_strata_kernel_aggregates_problems_17b05020_u_kb7ffb8d2();
t_214 = __nm_cat(t_213, &*{x_81.clone()});
t_215 = k_strata_kernel_aggregates_problems_17b05020_u_k16349ea9();
t_216 = __nm_cat(t_214, &*{t_215});
t_217 = __nm_bofu(((v_208) as u128));
t_218 = __nm_bdec(t_217);
t_219 = __nm_cat(t_216, &*{t_218});
t_220 = k_strata_kernel_aggregates_problems_17b05020_u_kcd7d19f2();
t_221 = __nm_cat(t_219, &*{t_220});
t_222 = k_strata_kernel_limits_MAX_SUMMARY_FAN_OUT_392c7181(0u8);
t_223 = __nm_bofu(((t_222) as u128));
t_224 = __nm_bdec(t_223);
t_225 = __nm_cat(t_221, &*{t_224});
r_231 = { let mut __t = x_207; let __v = t_225; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
{ let __nm_s = t_74.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_227 = 0u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_226 = __f0.clone();
r_227 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_227) != 0 {
t_228 = k_strata_kernel_aggregates_problems_17b05020_u_ka50b2709();
t_229 = __nm_cat(x_81.clone(), &*{t_228});
r_230 = { let mut __t = x_207; let __v = t_229; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_230 = x_207;
}
r_231 = r_230;
}
r_232 = r_231;
}
_ => {
__nm_trap();
}
}
}
r_233 = r_232;
}
_ => {
__nm_trap();
}
}
}
x_234 = r_233;
t_235 = k_strata_kernel_aggregates_roll_up_02d74ad1(t_74.clone());
{ let __nm_s = t_74.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d2b846bf::C0 => {
r_237 = 0u8;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_236 = __f0;
r_237 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_238 = ((t_235) & (r_237));
if (t_238) != 0 {
t_239 = k_strata_kernel_aggregates_problems_17b05020_u_k6b710474();
t_240 = __nm_cat(x_81.clone(), &*{t_239});
r_241 = { let mut __t = x_234; let __v = t_240; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_241 = x_234;
}
x_242 = r_241;
{ let __nm_s = t_74.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_256 = x_242;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_243 = __f0;
{ let __nm_s = t_74.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
t_244 = k_strata_kernel_aggregates_problems_17b05020_u_k82cd4b61();
t_245 = __nm_cat(x_81.clone(), &*{t_244});
r_252 = { let mut __t = x_242; let __v = t_245; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_246 = __f0;
t_247 = k_strata_types_FieldId_eq_929a38f5_u(v_246, v_243.clone());
if (t_247) != 0 {
t_248 = k_strata_kernel_aggregates_problems_17b05020_u_k15a85861();
t_249 = __nm_cat(x_81.clone(), &*{t_248});
t_250 = __nm_cat(t_249, &*{v_243.f_0.clone()});
r_251 = { let mut __t = x_242; let __v = t_250; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_251 = x_242;
}
r_252 = r_251;
}
_ => {
__nm_trap();
}
}
}
x_253 = r_252;
t_254 = k_strata_kernel_aggregates_problems_17b05020_u_k2d447452();
t_255 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_groupable_a46a7dc0(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_256 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_253, x_81.clone(), x_7.clone(), v_17.clone(), t_254, v_243, t_255);
}
_ => {
__nm_trap();
}
}
}
x_257 = r_256;
{ let __nm_s = t_74.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AggregateKind::C0 => {
{ let __nm_s = t_74.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_264 = x_257;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_258 = __f0;
t_259 = k_strata_kernel_aggregates_problems_17b05020_u_kd97b283c();
t_260 = __nm_cat(x_81, &*{t_259});
t_261 = __nm_bofu(((v_258) as u128));
t_262 = __nm_bdec(t_261);
t_263 = __nm_cat(t_260, &*{t_262});
r_264 = { let mut __t = x_257; let __v = t_263; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_322 = r_264;
}
__nm_Tstrata_types_AggregateKind::C1 => {
{ let __nm_s = t_74.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_271 = x_257;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_265 = __f0;
t_266 = k_strata_kernel_aggregates_problems_17b05020_u_kd97b283c();
t_267 = __nm_cat(x_81, &*{t_266});
t_268 = __nm_bofu(((v_265) as u128));
t_269 = __nm_bdec(t_268);
t_270 = __nm_cat(t_267, &*{t_269});
r_271 = { let mut __t = x_257; let __v = t_270; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_322 = r_271;
}
__nm_Tstrata_types_AggregateKind::C2 => {
{ let __nm_s = t_74.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_278 = x_257;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_272 = __f0;
t_273 = k_strata_kernel_aggregates_problems_17b05020_u_kd97b283c();
t_274 = __nm_cat(x_81, &*{t_273});
t_275 = __nm_bofu(((v_272) as u128));
t_276 = __nm_bdec(t_275);
t_277 = __nm_cat(t_274, &*{t_276});
r_278 = { let mut __t = x_257; let __v = t_277; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_322 = r_278;
}
__nm_Tstrata_types_AggregateKind::C3 => {
{ let __nm_s = t_74.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_285 = x_257;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_279 = __f0;
t_280 = k_strata_kernel_aggregates_problems_17b05020_u_kd97b283c();
t_281 = __nm_cat(x_81, &*{t_280});
t_282 = __nm_bofu(((v_279) as u128));
t_283 = __nm_bdec(t_282);
t_284 = __nm_cat(t_281, &*{t_283});
r_285 = { let mut __t = x_257; let __v = t_284; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_322 = r_285;
}
__nm_Tstrata_types_AggregateKind::C4 => {
{ let __nm_s = t_74.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_292 = x_257;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_286 = __f0;
t_287 = k_strata_kernel_aggregates_problems_17b05020_u_kd97b283c();
t_288 = __nm_cat(x_81, &*{t_287});
t_289 = __nm_bofu(((v_286) as u128));
t_290 = __nm_bdec(t_289);
t_291 = __nm_cat(t_288, &*{t_290});
r_292 = { let mut __t = x_257; let __v = t_291; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_322 = r_292;
}
__nm_Tstrata_types_AggregateKind::C5 => {
{ let __nm_s = t_74.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
t_293 = k_strata_kernel_aggregates_problems_17b05020_u_k7bea2ce3();
t_294 = __nm_cat(x_81, &*{t_293});
t_295 = k_strata_kernel_limits_MAX_TOP_LEN_70abd6e7(0u8);
t_296 = __nm_bofu(((t_295) as u128));
t_297 = __nm_bdec(t_296);
t_298 = __nm_cat(t_294, &*{t_297});
t_299 = k_strata_kernel_aggregates_problems_17b05020_u_kca29ee7c();
t_300 = __nm_cat(t_298, &*{t_299});
t_301 = { (Arc::new(move |_a0: u32| -> Arc<String> { k_strata_kernel_debug_u32_b59a57a5(_a0) }) as Arc<dyn Fn(u32) -> Arc<String>>) };
t_302 = k_strata_kernel_debug_option_20a64c27_u(t_301, t_74.f_5);
t_303 = __nm_cat(t_300, &*{t_302});
r_321 = { let mut __t = x_257; let __v = t_303; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_304 = __f0.clone();
t_305 = (((1u32) <= (v_304)) as u8);
t_306 = k_strata_kernel_limits_MAX_TOP_LEN_70abd6e7(0u8);
t_307 = (((v_304) <= (t_306)) as u8);
t_308 = ((t_305) & (t_307));
if (t_308) != 0 {
r_320 = x_257;
} else {
t_309 = k_strata_kernel_aggregates_problems_17b05020_u_k7bea2ce3();
t_310 = __nm_cat(x_81, &*{t_309});
t_311 = k_strata_kernel_limits_MAX_TOP_LEN_70abd6e7(0u8);
t_312 = __nm_bofu(((t_311) as u128));
t_313 = __nm_bdec(t_312);
t_314 = __nm_cat(t_310, &*{t_313});
t_315 = k_strata_kernel_aggregates_problems_17b05020_u_kca29ee7c();
t_316 = __nm_cat(t_314, &*{t_315});
t_317 = { (Arc::new(move |_a0: u32| -> Arc<String> { k_strata_kernel_debug_u32_b59a57a5(_a0) }) as Arc<dyn Fn(u32) -> Arc<String>>) };
t_318 = k_strata_kernel_debug_option_20a64c27_u(t_317, t_74.f_5);
t_319 = __nm_cat(t_316, &*{t_318});
r_320 = { let mut __t = x_257; let __v = t_319; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
r_321 = r_320;
}
_ => {
__nm_trap();
}
}
}
r_322 = r_321;
}
_ => {
__nm_trap();
}
}
}
x_323 = r_322;
t_73 = Tstd_Tuple2_ed404424 { f_0: x_89, f_1: x_323 };
t_75 = (t_75).wrapping_add(1u64);
}
x_324 = t_73;
r_325 = x_324.f_1;
}
_ => {
__nm_trap();
}
}
}
r_326 = r_325;
}
t_1 = r_326;
t_3 = (t_3).wrapping_add(1u64);
}
x_327 = t_1;
t_328 = k_std_map_values_24f5f66b(a0.f_9);
t_329 = x_327;
t_331 = 0u64;
t_332 = (t_328.len() as u64);
'l_L_333: loop {
__nm_tick("strata.kernel.aggregates.problems");
if ((((t_331) >= (t_332)) as u8)) != 0 {
break 'l_L_333;
} else {
}
t_330 = t_328[__nm_ix(t_331)].clone();
t_334 = k_std_map_entries_c42aab45(t_330.f_3);
t_335 = t_329;
t_337 = 0u64;
t_338 = (t_334.len() as u64);
'l_L_339: loop {
__nm_tick("strata.kernel.aggregates.problems");
if ((((t_337) >= (t_338)) as u8)) != 0 {
break 'l_L_339;
} else {
}
t_336 = t_334[__nm_ix(t_337)].clone();
t_340 = t_336.f_1.f_5.clone();
{ let __nm_s = t_340;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b8b0810d::C0 => {
r_388 = t_335;
}
__nm_Tstd_Option_b8b0810d::C1(__f0) => {
v_341 = __f0;
t_342 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_343 = t_336.f_1.f_0.clone();
t_344 = k_std_map_get_44a7418e_u(t_342, a0.f_8.clone(), t_343);
{ let __nm_s = t_344;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_386 = t_335;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_345 = __f0;
t_348 = { let __c0 = v_341.clone(); (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_346(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>) };
t_349 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_345.clone());
t_350 = k_std_array_any_bec6bf04_u(t_348, t_349);
if (t_350) != 0 {
r_364 = t_335;
} else {
t_351 = k_strata_kernel_aggregates_problems_17b05020_u_kf6fb361b();
t_352 = t_330.f_0.f_0.clone();
t_353 = __nm_cat(t_351, &*{t_352});
t_354 = k_strata_kernel_aggregates_problems_17b05020_u_kc97be453();
t_355 = __nm_cat(t_353, &*{t_354});
t_356 = __nm_cat(t_355, &*{t_336.f_0.clone()});
t_357 = k_strata_kernel_aggregates_problems_17b05020_u_ka7ed490a();
t_358 = __nm_cat(t_356, &*{t_357});
t_359 = v_345.f_0.f_0;
t_360 = __nm_cat(t_358, &*{t_359});
t_361 = k_strata_kernel_aggregates_problems_17b05020_u_kf6832a35();
t_362 = __nm_cat(t_360, &*{t_361});
t_363 = __nm_cat(t_362, &*{v_341.f_0});
r_364 = { let mut __t = t_335; let __v = t_363; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
x_365 = r_364;
t_366 = Big::S(0i64);
t_367 = t_336.f_1.f_2.clone();
t_368 = __nm_bofu(((({t_367}.len() as u64)) as u128));
t_369 = __nm_blt(t_366, t_368);
t_370 = Big::S(0i64);
t_371 = t_336.f_1.f_3.clone();
t_372 = __nm_bofu(((({t_371}.len() as u64)) as u128));
t_373 = __nm_blt(t_370, t_372);
t_374 = t_336.f_1.f_4;
t_375 = ((t_373) | (t_374));
t_376 = ((t_369) | (t_375));
if (t_376) != 0 {
t_377 = k_strata_kernel_aggregates_problems_17b05020_u_kf6fb361b();
t_378 = t_330.f_0.f_0.clone();
t_379 = __nm_cat(t_377, &*{t_378});
t_380 = k_strata_kernel_aggregates_problems_17b05020_u_kc97be453();
t_381 = __nm_cat(t_379, &*{t_380});
t_382 = __nm_cat(t_381, &*{t_336.f_0});
t_383 = k_strata_kernel_aggregates_problems_17b05020_u_k3b16c512();
t_384 = __nm_cat(t_382, &*{t_383});
r_385 = { let mut __t = x_365; let __v = t_384; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_385 = x_365;
}
r_386 = r_385;
}
_ => {
__nm_trap();
}
}
}
x_387 = r_386;
r_388 = x_387;
}
_ => {
__nm_trap();
}
}
}
t_335 = r_388;
t_337 = (t_337).wrapping_add(1u64);
}
t_329 = t_335;
t_331 = (t_331).wrapping_add(1u64);
}
x_389 = t_329;
return x_389;
}

fn k_strata_kernel_aggregates_problems_17b05020_u_k15a85861__nm_init() -> Arc<String> {
return Arc::new(String::from(": the group fields are both "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k15a85861() -> Arc<String> { __nm_konst(3868817104903661463u64, "k_strata_kernel_aggregates_problems_17b05020_u_k15a85861", k_strata_kernel_aggregates_problems_17b05020_u_k15a85861__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k15afe4ea__nm_init() -> Arc<String> {
return Arc::new(String::from(" twice"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k15afe4ea() -> Arc<String> { __nm_konst(9058460262065644664u64, "k_strata_kernel_aggregates_problems_17b05020_u_k15afe4ea", k_strata_kernel_aggregates_problems_17b05020_u_k15afe4ea__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k16349ea9__nm_init() -> Arc<String> {
return Arc::new(String::from(": a fan-out cap of "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k16349ea9() -> Arc<String> { __nm_konst(15326951701814590154u64, "k_strata_kernel_aggregates_problems_17b05020_u_k16349ea9", k_strata_kernel_aggregates_problems_17b05020_u_k16349ea9__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k176f0f65__nm_init() -> Arc<String> {
return Arc::new(String::from(" aggregates, more than the maximum of "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k176f0f65() -> Arc<String> { __nm_konst(17908886493382831597u64, "k_strata_kernel_aggregates_problems_17b05020_u_k176f0f65", k_strata_kernel_aggregates_problems_17b05020_u_k176f0f65__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k1b1a4166__nm_init() -> Arc<String> {
return Arc::new(String::from(": declares "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k1b1a4166() -> Arc<String> { __nm_konst(13496493709423592705u64, "k_strata_kernel_aggregates_problems_17b05020_u_k1b1a4166", k_strata_kernel_aggregates_problems_17b05020_u_k1b1a4166__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k24c379cb__nm_init() -> Arc<String> {
return Arc::new(String::from("query "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k24c379cb() -> Arc<String> { __nm_konst(17311481058800457375u64, "k_strata_kernel_aggregates_problems_17b05020_u_k24c379cb", k_strata_kernel_aggregates_problems_17b05020_u_k24c379cb__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k2d447452__nm_init() -> Arc<String> {
return Arc::new(String::from("group field"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k2d447452() -> Arc<String> { __nm_konst(16505957982458526599u64, "k_strata_kernel_aggregates_problems_17b05020_u_k2d447452", k_strata_kernel_aggregates_problems_17b05020_u_k2d447452__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k30f30443__nm_init() -> Arc<String> {
return Arc::new(String::from(" declares "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k30f30443() -> Arc<String> { __nm_konst(5758021197738331766u64, "k_strata_kernel_aggregates_problems_17b05020_u_k30f30443", k_strata_kernel_aggregates_problems_17b05020_u_k30f30443__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k36d5b1cc__nm_init() -> Arc<String> {
return Arc::new(String::from(": a top list is not maintained"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k36d5b1cc() -> Arc<String> { __nm_konst(14851507121660689914u64, "k_strata_kernel_aggregates_problems_17b05020_u_k36d5b1cc", k_strata_kernel_aggregates_problems_17b05020_u_k36d5b1cc__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k3b16c512__nm_init() -> Arc<String> {
return Arc::new(String::from(": a section that names an aggregate delivers no rows, so it includes and renders no field and is not single"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k3b16c512() -> Arc<String> { __nm_konst(10094024004112770932u64, "k_strata_kernel_aggregates_problems_17b05020_u_k3b16c512", k_strata_kernel_aggregates_problems_17b05020_u_k3b16c512__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k5d327ef4__nm_init() -> Arc<String> {
return Arc::new(String::from(": a average names a field"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k5d327ef4() -> Arc<String> { __nm_konst(14647653195540183625u64, "k_strata_kernel_aggregates_problems_17b05020_u_k5d327ef4", k_strata_kernel_aggregates_problems_17b05020_u_k5d327ef4__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k637b075b__nm_init() -> Arc<String> {
return Arc::new(String::from(": a scan bound of "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k637b075b() -> Arc<String> { __nm_konst(17630085454368518438u64, "k_strata_kernel_aggregates_problems_17b05020_u_k637b075b", k_strata_kernel_aggregates_problems_17b05020_u_k637b075b__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k6b710474__nm_init() -> Arc<String> {
return Arc::new(String::from(": a roll-up has no time bucket"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k6b710474() -> Arc<String> { __nm_konst(5995205284956801886u64, "k_strata_kernel_aggregates_problems_17b05020_u_k6b710474", k_strata_kernel_aggregates_problems_17b05020_u_k6b710474__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k6fa9fcc2__nm_init() -> Arc<String> {
return Arc::new(String::from(": aggregate declared twice"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k6fa9fcc2() -> Arc<String> { __nm_konst(6521711826641918606u64, "k_strata_kernel_aggregates_problems_17b05020_u_k6fa9fcc2", k_strata_kernel_aggregates_problems_17b05020_u_k6fa9fcc2__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k7bea2ce3__nm_init() -> Arc<String> {
return Arc::new(String::from(": a top list is of 1 to "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k7bea2ce3() -> Arc<String> { __nm_konst(5122889245477296614u64, "k_strata_kernel_aggregates_problems_17b05020_u_k7bea2ce3", k_strata_kernel_aggregates_problems_17b05020_u_k7bea2ce3__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k7f6e39bf__nm_init() -> Arc<String> {
return Arc::new(String::from(": a sum names a field"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k7f6e39bf() -> Arc<String> { __nm_konst(7351518059714058248u64, "k_strata_kernel_aggregates_problems_17b05020_u_k7f6e39bf", k_strata_kernel_aggregates_problems_17b05020_u_k7f6e39bf__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k82cd4b61__nm_init() -> Arc<String> {
return Arc::new(String::from(": a second group field needs a first one"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k82cd4b61() -> Arc<String> { __nm_konst(1863341759287133412u64, "k_strata_kernel_aggregates_problems_17b05020_u_k82cd4b61", k_strata_kernel_aggregates_problems_17b05020_u_k82cd4b61__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k912ed77f__nm_init() -> Arc<String> {
return Arc::new(String::from(": a count names no field, not "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k912ed77f() -> Arc<String> { __nm_konst(13709764936276913096u64, "k_strata_kernel_aggregates_problems_17b05020_u_k912ed77f", k_strata_kernel_aggregates_problems_17b05020_u_k912ed77f__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k91b8dceb__nm_init() -> Arc<String> {
return Arc::new(String::from(" lacks"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k91b8dceb() -> Arc<String> { __nm_konst(4942973854857014114u64, "k_strata_kernel_aggregates_problems_17b05020_u_k91b8dceb", k_strata_kernel_aggregates_problems_17b05020_u_k91b8dceb__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k9877b1cc__nm_init() -> Arc<String> {
return Arc::new(String::from("sum field"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k9877b1cc() -> Arc<String> { __nm_konst(3912415926944357340u64, "k_strata_kernel_aggregates_problems_17b05020_u_k9877b1cc", k_strata_kernel_aggregates_problems_17b05020_u_k9877b1cc__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k9b62127a__nm_init() -> Arc<String> {
return Arc::new(String::from("field"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k9b62127a() -> Arc<String> { __nm_konst(16842168387102236652u64, "k_strata_kernel_aggregates_problems_17b05020_u_k9b62127a", k_strata_kernel_aggregates_problems_17b05020_u_k9b62127a__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_ka2947b2d__nm_init() -> Arc<String> {
return Arc::new(String::from(": a maintained summary names its audience"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_ka2947b2d() -> Arc<String> { __nm_konst(16178873119013809770u64, "k_strata_kernel_aggregates_problems_17b05020_u_ka2947b2d", k_strata_kernel_aggregates_problems_17b05020_u_ka2947b2d__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_ka50b2709__nm_init() -> Arc<String> {
return Arc::new(String::from(": a roll-up groups by its list of references alone"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_ka50b2709() -> Arc<String> { __nm_konst(14172201580014514632u64, "k_strata_kernel_aggregates_problems_17b05020_u_ka50b2709", k_strata_kernel_aggregates_problems_17b05020_u_ka50b2709__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_ka7ed490a__nm_init() -> Arc<String> {
return Arc::new(String::from(": query "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_ka7ed490a() -> Arc<String> { __nm_konst(2041249859000723788u64, "k_strata_kernel_aggregates_problems_17b05020_u_ka7ed490a", k_strata_kernel_aggregates_problems_17b05020_u_ka7ed490a__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kb66a776a__nm_init() -> Arc<String> {
return Arc::new(String::from(": a maximum names a field"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kb66a776a() -> Arc<String> { __nm_konst(3994497513048285635u64, "k_strata_kernel_aggregates_problems_17b05020_u_kb66a776a", k_strata_kernel_aggregates_problems_17b05020_u_kb66a776a__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kb7ffb8d2__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kb7ffb8d2() -> Arc<String> { __nm_konst(9555958094522724282u64, "k_strata_kernel_aggregates_problems_17b05020_u_kb7ffb8d2", k_strata_kernel_aggregates_problems_17b05020_u_kb7ffb8d2__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kbd19b62f__nm_init() -> Arc<String> {
return Arc::new(String::from(": a time bucket needs a group field"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kbd19b62f() -> Arc<String> { __nm_konst(6229685386129238843u64, "k_strata_kernel_aggregates_problems_17b05020_u_kbd19b62f", k_strata_kernel_aggregates_problems_17b05020_u_kbd19b62f__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kc97be453__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kc97be453() -> Arc<String> { __nm_konst(12826403364407905470u64, "k_strata_kernel_aggregates_problems_17b05020_u_kc97be453", k_strata_kernel_aggregates_problems_17b05020_u_kc97be453__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kca29ee7c__nm_init() -> Arc<String> {
return Arc::new(String::from(" records, not "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kca29ee7c() -> Arc<String> { __nm_konst(402941331069684995u64, "k_strata_kernel_aggregates_problems_17b05020_u_kca29ee7c", k_strata_kernel_aggregates_problems_17b05020_u_kca29ee7c__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kcbdf9924__nm_init() -> Arc<String> {
return Arc::new(String::from(": a minimum names a field"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kcbdf9924() -> Arc<String> { __nm_konst(5118850075819968002u64, "k_strata_kernel_aggregates_problems_17b05020_u_kcbdf9924", k_strata_kernel_aggregates_problems_17b05020_u_kcbdf9924__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kcd7d19f2__nm_init() -> Arc<String> {
return Arc::new(String::from(" is outside 1 to "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kcd7d19f2() -> Arc<String> { __nm_konst(6268972323013525304u64, "k_strata_kernel_aggregates_problems_17b05020_u_kcd7d19f2", k_strata_kernel_aggregates_problems_17b05020_u_kcd7d19f2__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kd97b283c__nm_init() -> Arc<String> {
return Arc::new(String::from(": only a top list states a length, not "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kd97b283c() -> Arc<String> { __nm_konst(10460203063352356650u64, "k_strata_kernel_aggregates_problems_17b05020_u_kd97b283c", k_strata_kernel_aggregates_problems_17b05020_u_kd97b283c__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_ke2b91856__nm_init() -> Arc<String> {
return Arc::new(String::from(": a top names a field"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_ke2b91856() -> Arc<String> { __nm_konst(15776843800905784570u64, "k_strata_kernel_aggregates_problems_17b05020_u_ke2b91856", k_strata_kernel_aggregates_problems_17b05020_u_ke2b91856__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kf642f233__nm_init() -> Arc<String> {
return Arc::new(String::from(", which "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kf642f233() -> Arc<String> { __nm_konst(17104216264261815922u64, "k_strata_kernel_aggregates_problems_17b05020_u_kf642f233", k_strata_kernel_aggregates_problems_17b05020_u_kf642f233__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kf6832a35__nm_init() -> Arc<String> {
return Arc::new(String::from(" declares no aggregate "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kf6832a35() -> Arc<String> { __nm_konst(5528947804950000782u64, "k_strata_kernel_aggregates_problems_17b05020_u_kf6832a35", k_strata_kernel_aggregates_problems_17b05020_u_kf6832a35__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kf6fb361b__nm_init() -> Arc<String> {
return Arc::new(String::from("view "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kf6fb361b() -> Arc<String> { __nm_konst(18349015474907169676u64, "k_strata_kernel_aggregates_problems_17b05020_u_kf6fb361b", k_strata_kernel_aggregates_problems_17b05020_u_kf6fb361b__nm_init) }

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_118(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_119: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_120: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_121: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_122: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_123: u64 = 0u64;
let mut v_124: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_125: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_125 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_125 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_125 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_125 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_119 = __f0;
v_120 = __f1;
r_125 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_121 = __f0;
r_125 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_122 = __f0;
v_123 = __f1;
v_124 = __f2;
r_125 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_125 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_125;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_132(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_133: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_134: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_135: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_136: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_137: u64 = 0u64;
let mut v_138: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_139: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_139 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_133 = __f0;
v_134 = __f1;
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_135 = __f0;
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_136 = __f0;
v_137 = __f1;
v_138 = __f2;
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_139 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_139;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_169(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_170: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_171: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_172: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_173: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_174: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut r_175: u8 = 0u8;
let mut v_176: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_177: u64 = 0u64;
let mut v_178: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_179: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_179 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_179 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_179 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_179 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_170 = __f0;
v_171 = __f1;
r_179 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_172 = __f0;
t_173 = k_strata_kernel_types_FieldType_ref_target_01044950(v_172);
{ let __nm_s = t_173;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_175 = 0u8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_174 = __f0;
r_175 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_179 = r_175;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_176 = __f0;
v_177 = __f1;
v_178 = __f2;
r_179 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_179 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_179;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_182(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_183: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_184: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_185: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_186: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_187: u64 = 0u64;
let mut v_188: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_189: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_189 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_189 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_189 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_189 = 1u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_183 = __f0;
v_184 = __f1;
r_189 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_185 = __f0;
r_189 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_186 = __f0;
v_187 = __f1;
v_188 = __f2;
r_189 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_189 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_189;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_346(mut cp_347: Tstrata_types_AggregateId, mut a0: Tstrata_types_AggregateDef) -> u8 {
return k_strata_types_AggregateId_eq_ff20ac64_u(a0.f_0, cp_347);
}

pub fn k_strata_kernel_aggregates_refusal_864b78ef_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<String>, mut a2: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u(a0, a2.clone());
t_1 = k_strata_kernel_aggregates_refusal_864b78ef_u_k8e10d99c();
t_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(a1, a2);
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.aggregates.refusal", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_0, t_3);
}

fn k_strata_kernel_aggregates_refusal_864b78ef_u_k8e10d99c__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_aggregates_refusal_864b78ef_u_k8e10d99c() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(8900860106754487344u64, "k_strata_kernel_aggregates_refusal_864b78ef_u_k8e10d99c", k_strata_kernel_aggregates_refusal_864b78ef_u_k8e10d99c__nm_init) }

pub fn k_strata_kernel_aggregates_roll_up_02d74ad1(mut a0: Tstrata_types_AggregateDef) -> u8 {
let mut v_0: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut v_1: u32 = 0u32;
let mut r_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ff8609c::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_0 = __f0;
{ let __nm_s = v_0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_2 = 0u8;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_1 = __f0;
r_2 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_3 = r_2;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstd_Tuple4_4e479f68, mut a4: u8, mut a5: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut x_1: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_9: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_11: u8 = 0u8;
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut r_21: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_22: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_23: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut r_24: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut x_25: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_27: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_32: u8 = 0u8;
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut r_40: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_41: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_42: u8 = 0u8;
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut r_48: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_50: Arc<String> = Arc::new(String::new());
let mut v_51: Arc<String> = Arc::new(String::new());
let mut v_52: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_53: Arc<String> = Arc::new(String::new());
let mut v_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut v_60: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_61: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_62: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_64: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_65: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_66: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_67: u64 = 0u64;
let mut t_68: u64 = 0u64;
let mut t_70: u8 = 0u8;
let mut r_71: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_72: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_73: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut x_74: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut v_83: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut v_84: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_85: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_86: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_87: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_88: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_89: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_90: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_91: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_92: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut r_93: u8 = 0u8;
let mut r_94: u8 = 0u8;
let mut r_95: u8 = 0u8;
let mut r_96: u8 = 0u8;
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut r_104: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_105: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_106: u8 = 0u8;
let mut t_107: u8 = 0u8;
let mut v_108: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_109: u8 = 0u8;
let mut t_110: u8 = 0u8;
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut r_113: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_114: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_115: u8 = 0u8;
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut r_118: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_119: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_120: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_121: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_122: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_44a7418e_u(t_0, a0.f_8, a3.f_0.clone());
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
t_2 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kbd9f74e9();
t_3 = __nm_cat(t_2, &*{a1});
t_4 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k09e45374();
t_5 = __nm_cat(t_3, &*{t_4});
t_6 = a3.f_0.f_0;
t_7 = __nm_cat(t_5, &*{t_6});
r_122 = { let mut __t = a5; let __v = t_7; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_8 = __f0;
x_9 = v_8.f_3.clone();
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_set_has_d3ea80de_u(t_10, x_9.clone(), a3.f_2.clone());
if (t_11) != 0 {
r_21 = a5;
} else {
t_12 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6e434e84();
t_13 = __nm_cat(a1.clone(), &*{t_12});
t_14 = a3.f_0.f_0.clone();
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke14bc2a7();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = __nm_cat(t_17, &*{a3.f_2.clone()});
t_19 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb1a905d8();
t_20 = __nm_cat(t_18, &*{t_19});
r_21 = { let mut __t = a5; let __v = t_20; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
x_22 = r_21;
{ let __nm_s = a3.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4754939d::C0 => {
r_24 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k9367a3ff();
}
__nm_Tstd_Option_4754939d::C1(__f0) => {
v_23 = __f0;
r_24 = k_std_map_entries_1d1ceaac(v_23);
}
_ => {
__nm_trap();
}
}
}
x_25 = r_24;
t_26 = x_22;
t_28 = 0u64;
t_29 = (x_25.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.aggregates.row_lookup_problems");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = x_25[__nm_ix(t_28)].clone();
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = k_std_set_has_d3ea80de_u(t_31, x_9.clone(), t_27.f_0.clone());
if (t_32) != 0 {
r_40 = t_26;
} else {
t_33 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6e434e84();
t_34 = __nm_cat(a1.clone(), &*{t_33});
t_35 = a3.f_0.f_0.clone();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k30016ee7();
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = __nm_cat(t_38, &*{t_27.f_0.clone()});
r_40 = { let mut __t = t_26; let __v = t_39; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
x_41 = r_40;
t_42 = __nm_seq(&*{t_27.f_0.clone()}, &*{a3.f_2.clone()});
if (t_42) != 0 {
t_43 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f76d1bc();
t_44 = __nm_cat(a1.clone(), &*{t_43});
t_45 = __nm_cat(t_44, &*{a3.f_2.clone()});
t_46 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k87ee89f9();
t_47 = __nm_cat(t_45, &*{t_46});
r_48 = { let mut __t = x_41; let __v = t_47; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
} else {
r_48 = x_41;
}
x_49 = r_48;
{ let __nm_s = t_27.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_50 = __f0;
r_61 = x_49;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_51 = __f0;
r_61 = x_49;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_52 = __f0;
r_61 = x_49;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_53 = __f0;
v_54 = __f1;
t_55 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f76d1bc();
t_56 = __nm_cat(a1.clone(), &*{t_55});
t_57 = __nm_cat(t_56, &*{t_27.f_0});
t_58 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f6fa6be();
t_59 = __nm_cat(t_57, &*{t_58});
r_61 = { let mut __t = x_49; let __v = t_59; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_60 = __f0;
r_61 = x_49;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_61 = x_49;
}
_ => {
__nm_trap();
}
}
}
t_26 = r_61;
t_28 = (t_28).wrapping_add(1u64);
}
x_62 = t_26;
t_63 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_8.clone());
t_64 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kc7712498();
t_65 = t_64;
t_67 = 0u64;
t_68 = (t_63.len() as u64);
'l_L_69: loop {
__nm_tick("strata.kernel.aggregates.row_lookup_problems");
if ((((t_67) >= (t_68)) as u8)) != 0 {
break 'l_L_69;
} else {
}
t_66 = t_63[__nm_ix(t_67)].clone();
{ let __nm_s = t_65.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_70 = k_strata_types_AggregateId_eq_ff20ac64_u(t_66.f_0.clone(), a3.f_1.clone());
if (t_70) != 0 {
r_71 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_66)) };
} else {
r_71 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kc7712498();
}
r_73 = r_71;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_72 = __f0.clone();
r_73 = t_65;
}
_ => {
__nm_trap();
}
}
}
t_65 = r_73;
t_67 = (t_67).wrapping_add(1u64);
}
x_74 = t_65;
{ let __nm_s = x_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_414b82b7::C0 => {
t_75 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6e434e84();
t_76 = __nm_cat(a1, &*{t_75});
t_77 = a3.f_0.f_0;
t_78 = __nm_cat(t_76, &*{t_77});
t_79 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kdd810812();
t_80 = __nm_cat(t_78, &*{t_79});
t_81 = a3.f_1.f_0;
t_82 = __nm_cat(t_80, &*{t_81});
r_121 = { let mut __t = x_62; let __v = t_82; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_83 = __f0;
{ let __nm_s = v_83.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_96 = 0u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_84 = __f0;
t_85 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_86 = k_std_map_get_72d7be2b_u(t_85, a0.f_1, v_8.f_1);
{ let __nm_s = t_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_95 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_87 = __f0;
t_88 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_89 = k_std_map_get_57f6cd71_u(t_88, v_87.f_2, v_84);
{ let __nm_s = t_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_94 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_90 = __f0;
t_91 = k_strata_kernel_types_FieldType_ref_target_01044950(v_90.f_2);
{ let __nm_s = t_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_93 = 0u8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_92 = __f0;
r_93 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_92.f_0, a2.clone());
}
_ => {
__nm_trap();
}
}
}
r_94 = r_93;
}
_ => {
__nm_trap();
}
}
}
r_95 = r_94;
}
_ => {
__nm_trap();
}
}
}
r_96 = r_95;
}
_ => {
__nm_trap();
}
}
}
if (r_96) != 0 {
r_104 = x_62;
} else {
t_97 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k89a17c0c();
t_98 = __nm_cat(a1.clone(), &*{t_97});
t_99 = a3.f_1.f_0;
t_100 = __nm_cat(t_98, &*{t_99});
t_101 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k5181eaa6();
t_102 = __nm_cat(t_100, &*{t_101});
t_103 = __nm_cat(t_102, &*{a2.f_0});
r_104 = { let mut __t = x_62; let __v = t_103; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
x_105 = r_104;
if (a4) != 0 {
{ let __nm_s = v_83.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AggregateKind::C0 => {
r_106 = 1u8;
}
__nm_Tstrata_types_AggregateKind::C1 => {
r_106 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C2 => {
r_106 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C3 => {
r_106 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C4 => {
r_106 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C5 => {
r_106 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_107 = ((r_106) ^ (1u8));
{ let __nm_s = v_83.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_109 = 0u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_108 = __f0;
r_109 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_110 = ((t_107) | (r_109));
if (t_110) != 0 {
t_111 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb86ae906();
t_112 = __nm_cat(a1, &*{t_111});
r_113 = { let mut __t = x_105; let __v = t_112; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
} else {
r_113 = x_105;
}
r_119 = r_113;
} else {
{ let __nm_s = v_83.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_115 = 1u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_114 = __f0;
r_115 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_115) != 0 {
t_116 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke3073e9c();
t_117 = __nm_cat(a1, &*{t_116});
r_118 = { let mut __t = x_105; let __v = t_117; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
} else {
r_118 = x_105;
}
r_119 = r_118;
}
x_120 = r_119;
r_121 = x_120;
}
_ => {
__nm_trap();
}
}
}
r_122 = r_121;
}
_ => {
__nm_trap();
}
}
}
return r_122;
}

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k09e45374__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown query "));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k09e45374() -> Arc<String> { __nm_konst(12379166213421158559u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k09e45374", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k09e45374__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k30016ee7__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no parameter "));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k30016ee7() -> Arc<String> { __nm_konst(16378044061370502836u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k30016ee7", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k30016ee7__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k5181eaa6__nm_init() -> Arc<String> {
return Arc::new(String::from(" must group by a reference field to "));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k5181eaa6() -> Arc<String> { __nm_konst(3606452055015245377u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k5181eaa6", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k5181eaa6__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6e434e84__nm_init() -> Arc<String> {
return Arc::new(String::from(": query "));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6e434e84() -> Arc<String> { __nm_konst(3081292390466024954u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6e434e84", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6e434e84__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f6fa6be__nm_init() -> Arc<String> {
return Arc::new(String::from(" reads a section, which a row lookup does not"));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f6fa6be() -> Arc<String> { __nm_konst(9569220841005006946u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f6fa6be", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f6fa6be__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f76d1bc__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f76d1bc() -> Arc<String> { __nm_konst(3256353508771175873u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f76d1bc", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f76d1bc__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k87ee89f9__nm_init() -> Arc<String> {
return Arc::new(String::from(" is given the rows, not an argument"));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k87ee89f9() -> Arc<String> { __nm_konst(14525191425999992139u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k87ee89f9", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k87ee89f9__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k89a17c0c__nm_init() -> Arc<String> {
return Arc::new(String::from(": aggregate "));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k89a17c0c() -> Arc<String> { __nm_konst(6467798858365296143u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k89a17c0c", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k89a17c0c__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k9367a3ff__nm_init() -> Arc<Vec<Tstd_Tuple2_ee79482c>> {
return Arc::new(Vec::<Tstd_Tuple2_ee79482c>::new());
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k9367a3ff() -> Arc<Vec<Tstd_Tuple2_ee79482c>> { __nm_konst(10404845661680939708u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k9367a3ff", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k9367a3ff__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb1a905d8__nm_init() -> Arc<String> {
return Arc::new(String::from(" for the rows"));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb1a905d8() -> Arc<String> { __nm_konst(3612695542389967436u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb1a905d8", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb1a905d8__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb86ae906__nm_init() -> Arc<String> {
return Arc::new(String::from(": a mark is a count grouped by the row reference alone"));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb86ae906() -> Arc<String> { __nm_konst(8123489510410218630u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb86ae906", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb86ae906__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kbd9f74e9__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kbd9f74e9() -> Arc<String> { __nm_konst(1822543380217598481u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kbd9f74e9", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kbd9f74e9__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kc7712498__nm_init() -> Tstd_Option_414b82b7 {
return Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kc7712498() -> Tstd_Option_414b82b7 { __nm_konst(7360753068431802457u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kc7712498", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kc7712498__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kdd810812__nm_init() -> Arc<String> {
return Arc::new(String::from(" declares no aggregate "));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kdd810812() -> Arc<String> { __nm_konst(603658479657721128u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kdd810812", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kdd810812__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke14bc2a7__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no list parameter "));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke14bc2a7() -> Arc<String> { __nm_konst(8649818912150895310u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke14bc2a7", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke14bc2a7__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke3073e9c__nm_init() -> Arc<String> {
return Arc::new(String::from(": a join groups by the row reference and a second field"));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke3073e9c() -> Arc<String> { __nm_konst(10093977007571270676u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke3073e9c", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke3073e9c__nm_init) }

