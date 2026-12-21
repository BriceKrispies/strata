#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc_1::*;
use nmv_std_char_cyc_2::*;
use nmv_std_char_cyc_3::*;
use nmv_std_cmp::*;
use nmv_std_eq::*;
use nmv_std_f64::*;
use nmv_std_int::*;
use nmv_std_json::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_kernel_debug_cyc::*;
use nmv_strata_kernel_intent::*;
use nmv_strata_kernel_json::*;
use nmv_strata_kernel_limits::*;
use nmv_strata_kernel_model::*;
use nmv_strata_kernel_types::*;
use nmv_strata_types_1::*;
use nmv_strata_types_2::*;

pub fn k_strata_kernel_aggregates_aggregates_of_f9b6f456(mut a0: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_types_AggregateDef>> {
let mut r_1: Arc<Vec<Tstrata_types_AggregateDef>>;
{ let __nm_s = a0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7a94a80::C0 => {
r_1 = k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970();
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
let mut v_0: Arc<Vec<Tstrata_types_AggregateDef>>;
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

pub fn k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970() -> Arc<Vec<Tstrata_types_AggregateDef>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970, k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970__nm_init)) }

pub fn k_strata_kernel_aggregates_declared_of_bb9a615b(mut a0: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_types_FieldId>> {
let mut r_1: Arc<Vec<Tstrata_types_FieldId>>;
{ let __nm_s = a0.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_1 = k_strata_kernel_aggregates_declared_of_bb9a615b_k81d7ab1a();
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
let mut v_0: Arc<Vec<Tstrata_types_FieldId>>;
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

pub fn k_strata_kernel_aggregates_declared_of_bb9a615b_k81d7ab1a() -> Arc<Vec<Tstrata_types_FieldId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_aggregates_declared_of_bb9a615b_k81d7ab1a, k_strata_kernel_aggregates_declared_of_bb9a615b_k81d7ab1a__nm_init)) }

pub fn k_strata_kernel_aggregates_groupable_a46a7dc0(mut a0: Tstrata_types_FieldType) -> u8 {
let mut r_6: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C5(__f0) => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
r_6 = 0u8;
}
_ => {
r_6 = 1u8;
}
}
}
return r_6;
}

pub fn k_strata_kernel_aggregates_named_field_bc1da15c_u(mut a0: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a2: Arc<Vec<Tstrata_types_FieldId>>, mut a3: Tstrata_types_ObjectTypeDef, mut a4: Arc<String>, mut a5: Tstrata_types_FieldId, mut a6: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>;
let mut x_1: u8;
let mut r_7: Arc<Vec<Arc<String>>>;
let mut x_8: Arc<Vec<Arc<String>>>;
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut x_10: Tstd_Option_0e9265c3;
let mut r_31: Arc<Vec<Arc<String>>>;
t_0 = k_strata_types_FieldId_eq_929a38f5(a5.clone());
x_1 = k_std_array_any_5fb98682_u(t_0, a2);
if (x_1) != 0 {
r_7 = a0;
} else {
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
t_2 = __nm_cat(a1.clone(), &*{": "});
t_3 = __nm_cat(t_2, &*{a4.clone()});
t_4 = __nm_cat(t_3, &*{" "});
t_5 = __nm_cat(t_4, &*{a5.f_0.clone()});
t_6 = __nm_cat(t_5, &*{" is not a declared field"});
r_7 = { let mut __t = a0; let __v = t_6; __nm_push("strata.kernel.aggregates.named_field", &mut __t, __v); __t };
}
x_8 = r_7;
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_10 = k_std_map_get_57f6cd71_u(t_9, a3.f_2, a5.clone());
{ let __nm_s = x_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
t_11 = __nm_cat(a1, &*{": "});
t_12 = __nm_cat(t_11, &*{a4});
t_13 = __nm_cat(t_12, &*{" "});
t_14 = __nm_cat(t_13, &*{a5.f_0});
t_15 = __nm_cat(t_14, &*{", which "});
t_16 = a3.f_0.f_0;
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = __nm_cat(t_17, &*{" lacks"});
r_31 = { let mut __t = x_8; let __v = t_18; __nm_push("strata.kernel.aggregates.named_field", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_19: Tstrata_types_FieldDef;
let mut t_20: u8;
let mut t_21: u8;
let mut r_30: Arc<Vec<Arc<String>>>;
v_19 = __f0;
t_20 = (&*(a6))(v_19.f_2.clone());
t_21 = ((t_20) ^ (1u8));
if (t_21) != 0 {
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
t_22 = __nm_cat(a1, &*{": "});
t_23 = __nm_cat(t_22, &*{a4});
t_24 = __nm_cat(t_23, &*{" "});
t_25 = __nm_cat(t_24, &*{a5.f_0});
t_26 = __nm_cat(t_25, &*{" of type "});
t_27 = k_strata_kernel_types_FieldType_name_f8696b0f(v_19.f_2);
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = __nm_cat(t_28, &*{" is not one this aggregate admits"});
r_30 = { let mut __t = x_8; let __v = t_29; __nm_push("strata.kernel.aggregates.named_field", &mut __t, __v); __t };
} else {
r_30 = x_8;
}
r_31 = r_30;
}
_ => {
__nm_trap();
}
}
}
return r_31;
}

pub fn k_strata_kernel_aggregates_orderable_bbc8a36a(mut a0: Tstrata_types_FieldType) -> u8 {
let mut r_6: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = 1u8;
}
_ => {
r_6 = 0u8;
}
}
}
return r_6;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstrata_types_QueryDef>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_3: u64;
let mut t_4: u64;
let mut x_281: Arc<Vec<Arc<String>>>;
let mut t_282: Arc<Vec<Tstrata_types_ViewDef>>;
let mut t_283: Arc<Vec<Arc<String>>>;
let mut t_285: u64;
let mut t_286: u64;
let mut x_336: Arc<Vec<Arc<String>>>;
t_0 = k_std_map_values_2725ca6a(a0.f_8.clone());
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.aggregates.problems");
let mut t_2: Tstrata_types_QueryDef;
let mut x_6: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut x_7: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: u8;
let mut t_14: u8;
let mut r_280: Arc<Vec<Arc<String>>>;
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
r_280 = t_1;
} else {
r_280 = k_strata_kernel_aggregates_problems_17b05020_u_o0(a0.clone(), t_2, t_1, x_7, x_6);
}
t_1 = r_280;
t_3 = (t_3).wrapping_add(1u64);
}
x_281 = t_1;
t_282 = k_std_map_values_24f5f66b(a0.f_9.clone());
t_283 = x_281;
t_285 = 0u64;
t_286 = (t_282.len() as u64);
'l_L_287: loop {
__nm_tick("strata.kernel.aggregates.problems");
let mut t_284: Tstrata_types_ViewDef;
let mut t_288: Arc<Vec<Tstd_Tuple2_12d38a66>>;
let mut t_289: Arc<Vec<Arc<String>>>;
let mut t_291: u64;
let mut t_292: u64;
if ((((t_285) >= (t_286)) as u8)) != 0 {
break 'l_L_287;
} else {
}
t_284 = t_282[__nm_ix(t_285)].clone();
t_288 = k_std_map_entries_c42aab45(t_284.f_3.clone());
t_289 = t_283;
t_291 = 0u64;
t_292 = (t_288.len() as u64);
'l_L_293: loop {
__nm_tick("strata.kernel.aggregates.problems");
let mut t_290: Tstd_Tuple2_12d38a66;
let mut t_294: Tstd_Option_b8b0810d;
let mut r_335: Arc<Vec<Arc<String>>>;
if ((((t_291) >= (t_292)) as u8)) != 0 {
break 'l_L_293;
} else {
}
t_290 = t_288[__nm_ix(t_291)].clone();
t_294 = t_290.f_1.f_5.clone();
{ let __nm_s = t_294;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b8b0810d::C0 => {
r_335 = t_289;
}
__nm_Tstd_Option_b8b0810d::C1(__f0) => {
let mut v_295: Tstrata_types_AggregateId;
v_295 = __f0;
r_335 = k_strata_kernel_aggregates_problems_17b05020_u_o18(t_290, a0.clone(), t_289, v_295, t_284.clone());
}
_ => {
__nm_trap();
}
}
}
t_289 = r_335;
t_291 = (t_291).wrapping_add(1u64);
}
t_283 = t_289;
t_285 = (t_285).wrapping_add(1u64);
}
x_336 = t_283;
return x_336;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_101(mut a0: Tstrata_types_FieldType) -> u8 {
let mut r_108: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
r_108 = 1u8;
}
_ => {
r_108 = 0u8;
}
}
}
return r_108;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_113(mut a0: Tstrata_types_FieldType) -> u8 {
let mut r_120: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
r_120 = 1u8;
}
_ => {
r_120 = 0u8;
}
}
}
return r_120;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_142(mut a0: Tstrata_types_FieldType) -> u8 {
let mut r_152: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_145: Tstrata_types_FieldType;
let mut t_146: Tstd_Option_7c596d00;
let mut r_148: u8;
v_145 = __f0;
t_146 = k_strata_kernel_types_FieldType_ref_target_01044950(v_145);
{ let __nm_s = t_146;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_148 = 0u8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
r_148 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_152 = r_148;
}
_ => {
r_152 = 0u8;
}
}
}
return r_152;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_155(mut a0: Tstrata_types_FieldType) -> u8 {
let mut r_162: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C3 => {
r_162 = 1u8;
}
_ => {
r_162 = 0u8;
}
}
}
return r_162;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_300(mut cp_301: Tstrata_types_AggregateId, mut a0: Tstrata_types_AggregateDef) -> u8 {
return k_strata_types_AggregateId_eq_ff20ac64_u(a0.f_0, cp_301);
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o0(mut a0: Tstrata_types_TenantSchema, mut t_2: Tstrata_types_QueryDef, mut t_1: Arc<Vec<Arc<String>>>, mut x_7: Arc<Vec<Tstrata_types_FieldId>>, mut x_6: Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<Vec<Arc<String>>> {
let mut t_15: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_16: Tstd_Option_c840c1c2;
let mut r_279: Arc<Vec<Arc<String>>>;
let mut r_280: Arc<Vec<Arc<String>>>;
t_15 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_16 = k_std_map_get_72d7be2b_u(t_15, a0.f_1, t_2.f_1.clone());
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_279 = t_1;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_17: Tstrata_types_ObjectTypeDef;
v_17 = __f0;
r_279 = k_strata_kernel_aggregates_problems_17b05020_u_o1(t_2, t_1, x_7, v_17, x_6);
}
_ => {
__nm_trap();
}
}
}
r_280 = r_279;
return r_280;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o1(mut t_2: Tstrata_types_QueryDef, mut t_1: Arc<Vec<Arc<String>>>, mut x_7: Arc<Vec<Tstrata_types_FieldId>>, mut v_17: Tstrata_types_ObjectTypeDef, mut x_6: Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<Vec<Arc<String>>> {
let mut t_18: Arc<String>;
let mut x_19: Arc<String>;
let mut t_20: Tstd_Set_9f8c6afd;
let mut t_21: Tstd_Tuple2_6ad711f0;
let mut t_22: Tstd_Tuple2_6ad711f0;
let mut t_24: u64;
let mut t_25: u64;
let mut x_46: Tstd_Tuple2_6ad711f0;
let mut x_47: Arc<Vec<Arc<String>>>;
let mut t_48: Big;
let mut t_49: Big;
let mut t_50: u8;
let mut r_60: Arc<Vec<Arc<String>>>;
let mut x_61: Arc<Vec<Arc<String>>>;
let mut t_62: Tstd_Set_5459b631;
let mut t_63: Tstd_Tuple2_ed404424;
let mut t_64: Tstd_Tuple2_ed404424;
let mut t_66: u64;
let mut t_67: u64;
let mut x_278: Tstd_Tuple2_ed404424;
let mut r_279: Arc<Vec<Arc<String>>>;
t_18 = t_2.f_0.f_0;
x_19 = __nm_cat(__nm_t1a8ecd217493c0a3(), &*{t_18});
t_20 = k_std_set_empty_2e508217();
t_21 = Tstd_Tuple2_6ad711f0 { f_0: t_1, f_1: t_20 };
t_22 = t_21;
t_24 = 0u64;
t_25 = (x_7.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.aggregates.problems");
let mut t_23: Tstrata_types_FieldId;
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_28: u8;
let mut r_35: Arc<Vec<Arc<String>>>;
let mut x_36: Arc<Vec<Arc<String>>>;
let mut t_37: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_38: u8;
let mut r_42: Arc<Vec<Arc<String>>>;
let mut x_43: Arc<Vec<Arc<String>>>;
let mut t_44: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_45: Tstd_Set_9f8c6afd;
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = x_7[__nm_ix(t_24)].clone();
t_27 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_28 = k_std_map_has_e02d1ba1_u(t_27, v_17.f_2.clone(), t_23.clone());
if (t_28) != 0 {
r_35 = t_22.f_0;
} else {
r_35 = k_strata_kernel_aggregates_problems_17b05020_u_o6(x_19.clone(), t_23.clone(), v_17.clone(), t_22.clone());
}
x_36 = r_35;
t_37 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_38 = k_std_set_has_f402d93c_u(t_37, t_22.f_1.clone(), t_23.clone());
if (t_38) != 0 {
r_42 = k_strata_kernel_aggregates_problems_17b05020_u_o7(x_19.clone(), t_23.clone(), x_36);
} else {
r_42 = x_36;
}
x_43 = r_42;
t_44 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_45 = k_std_set_insert_7629e770_u(t_44, t_22.f_1, t_23);
t_22 = Tstd_Tuple2_6ad711f0 { f_0: x_43, f_1: t_45 };
t_24 = (t_24).wrapping_add(1u64);
}
x_46 = t_22;
x_47 = x_46.f_0;
t_48 = k_strata_kernel_limits_MAX_AGGREGATES_PER__65799278(0u8);
t_49 = __nm_bofu((((x_6.len() as u64)) as u128));
t_50 = __nm_blt(t_48, t_49);
if (t_50) != 0 {
r_60 = k_strata_kernel_aggregates_problems_17b05020_u_o8(x_19.clone(), x_6.clone(), x_47);
} else {
r_60 = x_47;
}
x_61 = r_60;
t_62 = k_std_set_empty_2988aa5d();
t_63 = Tstd_Tuple2_ed404424 { f_0: t_62, f_1: x_61 };
t_64 = t_63;
t_66 = 0u64;
t_67 = (x_6.len() as u64);
'l_L_68: loop {
__nm_tick("strata.kernel.aggregates.problems");
let mut t_65: Tstrata_types_AggregateDef;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut x_71: Arc<String>;
let mut t_72: Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>>;
let mut x_73: u8;
let mut r_75: Arc<Vec<Arc<String>>>;
let mut x_76: Arc<Vec<Arc<String>>>;
let mut t_77: Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>>;
let mut x_78: Tstd_Set_5459b631;
let mut t_79: u8;
let mut t_80: u32;
let mut t_81: u8;
let mut t_82: u8;
let mut r_93: Arc<Vec<Arc<String>>>;
let mut x_94: Arc<Vec<Arc<String>>>;
let mut r_135: Arc<Vec<Arc<String>>>;
let mut x_136: Arc<Vec<Arc<String>>>;
let mut r_165: Arc<Vec<Arc<String>>>;
let mut x_166: Arc<Vec<Arc<String>>>;
let mut r_200: Arc<Vec<Arc<String>>>;
let mut x_201: Arc<Vec<Arc<String>>>;
let mut t_202: u8;
let mut r_204: u8;
let mut t_205: u8;
let mut r_207: Arc<Vec<Arc<String>>>;
let mut x_208: Arc<Vec<Arc<String>>>;
let mut r_219: Arc<Vec<Arc<String>>>;
let mut x_220: Arc<Vec<Arc<String>>>;
let mut r_276: Arc<Vec<Arc<String>>>;
let mut x_277: Arc<Vec<Arc<String>>>;
if ((((t_66) >= (t_67)) as u8)) != 0 {
break 'l_L_68;
} else {
}
t_65 = x_6[__nm_ix(t_66)].clone();
t_69 = __nm_cat(x_19.clone(), &*{"."});
t_70 = t_65.f_0.f_0.clone();
x_71 = __nm_cat(t_69, &*{t_70});
t_72 = { (Arc::new(move |_a0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering> { k_strata_types_AggregateId_cmp_639224e4(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>>) };
x_73 = k_std_set_has_1d897544_u(t_72, t_64.f_0.clone(), t_65.f_0.clone());
if (x_73) != 0 {
let mut t_74: Arc<String>;
t_74 = __nm_cat(x_71.clone(), &*{": aggregate declared twice"});
r_75 = { let mut __t = t_64.f_1; let __v = t_74; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_75 = t_64.f_1;
}
x_76 = r_75;
t_77 = { (Arc::new(move |_a0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering> { k_strata_types_AggregateId_cmp_639224e4(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>>) };
x_78 = k_std_set_insert_5be38d10_u(t_77, t_64.f_0, t_65.f_0.clone());
t_79 = (((t_65.f_7.clone()) == (0u32)) as u8);
t_80 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_81 = (((t_80) < (t_65.f_7.clone())) as u8);
t_82 = ((t_79) | (t_81));
if (t_82) != 0 {
r_93 = k_strata_kernel_aggregates_problems_17b05020_u_o9(x_71.clone(), t_65.clone(), x_76);
} else {
r_93 = x_76;
}
x_94 = r_93;
{ let __nm_s = t_65.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
r_135 = k_strata_kernel_aggregates_problems_17b05020_u_o10(t_65.clone(), x_94, x_71.clone());
}
__nm_Tstrata_types_AggregateKind::C1 => {
r_135 = k_strata_kernel_aggregates_problems_17b05020_u_o11(t_65.clone(), x_71.clone(), x_94, x_7.clone(), v_17.clone());
}
__nm_Tstrata_types_AggregateKind::C2 => {
r_135 = k_strata_kernel_aggregates_problems_17b05020_u_o12(t_65.clone(), x_71.clone(), x_94, x_7.clone(), v_17.clone());
}
__nm_Tstrata_types_AggregateKind::C3 => {
r_135 = k_strata_kernel_aggregates_problems_17b05020_u_o13(t_65.clone(), x_71.clone(), x_94, x_7.clone(), v_17.clone());
}
__nm_Tstrata_types_AggregateKind::C4 => {
r_135 = k_strata_kernel_aggregates_problems_17b05020_u_o14(t_65.clone(), x_71.clone(), x_94, x_7.clone(), v_17.clone());
}
__nm_Tstrata_types_AggregateKind::C5 => {
r_135 = k_strata_kernel_aggregates_problems_17b05020_u_o15(t_65.clone(), x_71.clone(), x_94, x_7.clone(), v_17.clone());
}
_ => {
__nm_trap();
}
}
}
x_136 = r_135;
{ let __nm_s = t_65.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_165 = k_strata_kernel_aggregates_problems_17b05020_u_o16(t_65.clone(), x_136, x_71.clone());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_140: Tstrata_types_FieldId;
v_140 = __f0.clone();
r_165 = k_strata_kernel_aggregates_problems_17b05020_u_o2(t_65.clone(), x_136, x_71.clone(), x_7.clone(), v_17.clone(), v_140);
}
_ => {
__nm_trap();
}
}
}
x_166 = r_165;
{ let __nm_s = t_65.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2ff8609c::C0 => {
r_200 = x_166;
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
let mut v_167: Tstrata_types_SummaryDecl;
v_167 = __f0.clone();
r_200 = k_strata_kernel_aggregates_problems_17b05020_u_o3(t_65.clone(), x_71.clone(), x_166, v_167);
}
_ => {
__nm_trap();
}
}
}
x_201 = r_200;
t_202 = k_strata_kernel_aggregates_roll_up_02d74ad1(t_65.clone());
{ let __nm_s = t_65.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
r_204 = 0u8;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
r_204 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_205 = ((t_202) & (r_204));
if (t_205) != 0 {
let mut t_206: Arc<String>;
t_206 = __nm_cat(x_71.clone(), &*{": a roll-up has no time bucket"});
r_207 = { let mut __t = x_201; let __v = t_206; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_207 = x_201;
}
x_208 = r_207;
{ let __nm_s = t_65.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_219 = x_208;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_209: Tstrata_types_FieldId;
v_209 = __f0.clone();
r_219 = k_strata_kernel_aggregates_problems_17b05020_u_o4(t_65.clone(), x_71.clone(), x_208, v_209, x_7.clone(), v_17.clone());
}
_ => {
__nm_trap();
}
}
}
x_220 = r_219;
{ let __nm_s = t_65.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C5 => {
r_276 = k_strata_kernel_aggregates_problems_17b05020_u_o5(t_65, x_71, x_220);
}
_ => {
r_276 = k_strata_kernel_aggregates_problems_17b05020_u_o17(t_65, x_220, x_71);
}
}
}
x_277 = r_276;
t_64 = Tstd_Tuple2_ed404424 { f_0: x_78, f_1: x_277 };
t_66 = (t_66).wrapping_add(1u64);
}
x_278 = t_64;
r_279 = x_278.f_1;
return r_279;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o10(mut t_65: Tstrata_types_AggregateDef, mut x_94: Arc<Vec<Arc<String>>>, mut x_71: Arc<String>) -> Arc<Vec<Arc<String>>> {
let mut r_98: Arc<Vec<Arc<String>>>;
let mut r_135: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_65.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_98 = x_94;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_95: Tstrata_types_FieldId;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
v_95 = __f0;
t_96 = __nm_cat(x_71, &*{": a count names no field, not "});
t_97 = __nm_cat(t_96, &*{v_95.f_0});
r_98 = { let mut __t = x_94; let __v = t_97; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_135 = r_98;
return r_135;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o11(mut t_65: Tstrata_types_AggregateDef, mut x_71: Arc<String>, mut x_94: Arc<Vec<Arc<String>>>, mut x_7: Arc<Vec<Tstrata_types_FieldId>>, mut v_17: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Arc<String>>> {
let mut r_110: Arc<Vec<Arc<String>>>;
let mut r_135: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_65.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
let mut t_99: Arc<String>;
t_99 = __nm_cat(x_71, &*{": a sum names a field"});
r_110 = { let mut __t = x_94; let __v = t_99; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_100: Tstrata_types_FieldId;
let mut t_109: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>;
v_100 = __f0;
t_109 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_101(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_110 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_94, x_71, x_7, v_17, __nm_t3ca1a1fc7dc75a76(), v_100, t_109);
}
_ => {
__nm_trap();
}
}
}
r_135 = r_110;
return r_135;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o12(mut t_65: Tstrata_types_AggregateDef, mut x_71: Arc<String>, mut x_94: Arc<Vec<Arc<String>>>, mut x_7: Arc<Vec<Tstrata_types_FieldId>>, mut v_17: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Arc<String>>> {
let mut r_122: Arc<Vec<Arc<String>>>;
let mut r_135: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_65.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
let mut t_111: Arc<String>;
t_111 = __nm_cat(x_71, &*{": a average names a field"});
r_122 = { let mut __t = x_94; let __v = t_111; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_112: Tstrata_types_FieldId;
let mut t_121: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>;
v_112 = __f0;
t_121 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_113(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_122 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_94, x_71, x_7, v_17, __nm_t3ca1a1fc7dc75a76(), v_112, t_121);
}
_ => {
__nm_trap();
}
}
}
r_135 = r_122;
return r_135;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o13(mut t_65: Tstrata_types_AggregateDef, mut x_71: Arc<String>, mut x_94: Arc<Vec<Arc<String>>>, mut x_7: Arc<Vec<Tstrata_types_FieldId>>, mut v_17: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Arc<String>>> {
let mut r_126: Arc<Vec<Arc<String>>>;
let mut r_135: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_65.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
let mut t_123: Arc<String>;
t_123 = __nm_cat(x_71, &*{": a minimum names a field"});
r_126 = { let mut __t = x_94; let __v = t_123; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_124: Tstrata_types_FieldId;
let mut t_125: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>;
v_124 = __f0;
t_125 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_orderable_bbc8a36a(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_126 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_94, x_71, x_7, v_17, __nm_t9314295f797c7411(), v_124, t_125);
}
_ => {
__nm_trap();
}
}
}
r_135 = r_126;
return r_135;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o14(mut t_65: Tstrata_types_AggregateDef, mut x_71: Arc<String>, mut x_94: Arc<Vec<Arc<String>>>, mut x_7: Arc<Vec<Tstrata_types_FieldId>>, mut v_17: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Arc<String>>> {
let mut r_130: Arc<Vec<Arc<String>>>;
let mut r_135: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_65.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
let mut t_127: Arc<String>;
t_127 = __nm_cat(x_71, &*{": a maximum names a field"});
r_130 = { let mut __t = x_94; let __v = t_127; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_128: Tstrata_types_FieldId;
let mut t_129: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>;
v_128 = __f0;
t_129 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_orderable_bbc8a36a(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_130 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_94, x_71, x_7, v_17, __nm_t9314295f797c7411(), v_128, t_129);
}
_ => {
__nm_trap();
}
}
}
r_135 = r_130;
return r_135;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o15(mut t_65: Tstrata_types_AggregateDef, mut x_71: Arc<String>, mut x_94: Arc<Vec<Arc<String>>>, mut x_7: Arc<Vec<Tstrata_types_FieldId>>, mut v_17: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Arc<String>>> {
let mut r_134: Arc<Vec<Arc<String>>>;
let mut r_135: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_65.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
let mut t_131: Arc<String>;
t_131 = __nm_cat(x_71, &*{": a top names a field"});
r_134 = { let mut __t = x_94; let __v = t_131; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_132: Tstrata_types_FieldId;
let mut t_133: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>;
v_132 = __f0;
t_133 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_orderable_bbc8a36a(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_134 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_94, x_71, x_7, v_17, __nm_t9314295f797c7411(), v_132, t_133);
}
_ => {
__nm_trap();
}
}
}
r_135 = r_134;
return r_135;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o16(mut t_65: Tstrata_types_AggregateDef, mut x_136: Arc<Vec<Arc<String>>>, mut x_71: Arc<String>) -> Arc<Vec<Arc<String>>> {
let mut r_139: Arc<Vec<Arc<String>>>;
let mut r_165: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_65.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d2b846bf::C0 => {
r_139 = x_136;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
let mut t_138: Arc<String>;
t_138 = __nm_cat(x_71, &*{": a time bucket needs a group field"});
r_139 = { let mut __t = x_136; let __v = t_138; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_165 = r_139;
return r_165;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o17(mut t_65: Tstrata_types_AggregateDef, mut x_220: Arc<Vec<Arc<String>>>, mut x_71: Arc<String>) -> Arc<Vec<Arc<String>>> {
let mut r_226: Arc<Vec<Arc<String>>>;
let mut r_276: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_65.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_226 = x_220;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_221: u32;
let mut t_222: Arc<String>;
let mut t_223: Big;
let mut t_224: Arc<String>;
let mut t_225: Arc<String>;
v_221 = __f0;
t_222 = __nm_cat(x_71, &*{": only a top list states a length, not "});
t_223 = __nm_bofu(((v_221) as u128));
t_224 = __nm_bdec(t_223);
t_225 = __nm_cat(t_222, &*{t_224});
r_226 = { let mut __t = x_220; let __v = t_225; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_276 = r_226;
return r_276;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o18(mut t_290: Tstd_Tuple2_12d38a66, mut a0: Tstrata_types_TenantSchema, mut t_289: Arc<Vec<Arc<String>>>, mut v_295: Tstrata_types_AggregateId, mut t_284: Tstrata_types_ViewDef) -> Arc<Vec<Arc<String>>> {
let mut t_296: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_297: Tstrata_types_QueryId;
let mut t_298: Tstd_Option_deb6976a;
let mut r_333: Arc<Vec<Arc<String>>>;
let mut x_334: Arc<Vec<Arc<String>>>;
let mut r_335: Arc<Vec<Arc<String>>>;
t_296 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_297 = t_290.f_1.f_0.clone();
t_298 = k_std_map_get_44a7418e_u(t_296, a0.f_8, t_297);
{ let __nm_s = t_298;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_333 = t_289;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_299: Tstrata_types_QueryDef;
let mut t_302: Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>;
let mut t_303: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_304: u8;
let mut r_314: Arc<Vec<Arc<String>>>;
let mut x_315: Arc<Vec<Arc<String>>>;
let mut t_316: Big;
let mut t_317: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_318: Big;
let mut t_319: u8;
let mut t_320: Big;
let mut t_321: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_322: Big;
let mut t_323: u8;
let mut t_324: u8;
let mut t_325: u8;
let mut t_326: u8;
let mut r_332: Arc<Vec<Arc<String>>>;
v_299 = __f0;
t_302 = { let __c0 = v_295.clone(); (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_300(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>) };
t_303 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_299.clone());
t_304 = k_std_array_any_bec6bf04_u(t_302, t_303);
if (t_304) != 0 {
r_314 = t_289;
} else {
let mut t_305: Arc<String>;
let mut t_306: Arc<String>;
let mut t_307: Arc<String>;
let mut t_308: Arc<String>;
let mut t_309: Arc<String>;
let mut t_310: Arc<String>;
let mut t_311: Arc<String>;
let mut t_312: Arc<String>;
let mut t_313: Arc<String>;
t_305 = t_284.f_0.f_0.clone();
t_306 = __nm_cat(__nm_td79b6f1757cf6cb1(), &*{t_305});
t_307 = __nm_cat(t_306, &*{"."});
t_308 = __nm_cat(t_307, &*{t_290.f_0.clone()});
t_309 = __nm_cat(t_308, &*{": query "});
t_310 = v_299.f_0.f_0;
t_311 = __nm_cat(t_309, &*{t_310});
t_312 = __nm_cat(t_311, &*{" declares no aggregate "});
t_313 = __nm_cat(t_312, &*{v_295.f_0});
r_314 = { let mut __t = t_289; let __v = t_313; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
x_315 = r_314;
t_316 = Big::S(0i64);
t_317 = t_290.f_1.f_2.clone();
t_318 = __nm_bofu(((({t_317}.len() as u64)) as u128));
t_319 = __nm_blt(t_316, t_318);
t_320 = Big::S(0i64);
t_321 = t_290.f_1.f_3.clone();
t_322 = __nm_bofu(((({t_321}.len() as u64)) as u128));
t_323 = __nm_blt(t_320, t_322);
t_324 = t_290.f_1.f_4;
t_325 = ((t_323) | (t_324));
t_326 = ((t_319) | (t_325));
if (t_326) != 0 {
let mut t_327: Arc<String>;
let mut t_328: Arc<String>;
let mut t_329: Arc<String>;
let mut t_330: Arc<String>;
let mut t_331: Arc<String>;
t_327 = t_284.f_0.f_0;
t_328 = __nm_cat(__nm_td79b6f1757cf6cb1(), &*{t_327});
t_329 = __nm_cat(t_328, &*{"."});
t_330 = __nm_cat(t_329, &*{t_290.f_0});
t_331 = __nm_cat(t_330, &*{": a section that names an aggregate delivers no rows, so it includes and renders no field and is not single"});
r_332 = { let mut __t = x_315; let __v = t_331; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_332 = x_315;
}
r_333 = r_332;
}
_ => {
__nm_trap();
}
}
}
x_334 = r_333;
r_335 = x_334;
return r_335;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o2(mut t_65: Tstrata_types_AggregateDef, mut x_136: Arc<Vec<Arc<String>>>, mut x_71: Arc<String>, mut x_7: Arc<Vec<Tstrata_types_FieldId>>, mut v_17: Tstrata_types_ObjectTypeDef, mut v_140: Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>> {
let mut t_141: u8;
let mut r_164: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>;
let mut r_165: Arc<Vec<Arc<String>>>;
t_141 = k_strata_kernel_aggregates_roll_up_02d74ad1(t_65.clone());
if (t_141) != 0 {
r_164 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_142(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
} else {
let mut r_154: u8;
let mut r_163: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>;
{ let __nm_s = t_65.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d2b846bf::C0 => {
r_154 = 0u8;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
r_154 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_154) != 0 {
r_163 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_155(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
} else {
r_163 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_groupable_a46a7dc0(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
}
r_164 = r_163;
}
r_165 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_136, x_71, x_7, v_17, __nm_tab89c4df50bc2344(), v_140, r_164);
return r_165;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o3(mut t_65: Tstrata_types_AggregateDef, mut x_71: Arc<String>, mut x_166: Arc<Vec<Arc<String>>>, mut v_167: Tstrata_types_SummaryDecl) -> Arc<Vec<Arc<String>>> {
let mut r_168: u8;
let mut r_170: Arc<Vec<Arc<String>>>;
let mut x_171: Arc<Vec<Arc<String>>>;
let mut t_172: Big;
let mut t_173: Big;
let mut t_174: u8;
let mut r_176: Arc<Vec<Arc<String>>>;
let mut x_177: Arc<Vec<Arc<String>>>;
let mut x_178: Arc<Vec<Arc<String>>>;
let mut r_199: Arc<Vec<Arc<String>>>;
let mut r_200: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_65.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AggregateKind::C5 => {
r_168 = 1u8;
}
_ => {
r_168 = 0u8;
}
}
}
if (r_168) != 0 {
let mut t_169: Arc<String>;
t_169 = __nm_cat(x_71.clone(), &*{": a top list is not maintained"});
r_170 = { let mut __t = x_166; let __v = t_169; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_170 = x_166;
}
x_171 = r_170;
t_172 = k_std_set_size_906a4d9b(v_167.f_0);
t_173 = Big::S(0i64);
t_174 = __nm_beq(t_172, t_173);
if (t_174) != 0 {
let mut t_175: Arc<String>;
t_175 = __nm_cat(x_71.clone(), &*{": a maintained summary names its audience"});
r_176 = { let mut __t = x_171; let __v = t_175; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_176 = x_171;
}
x_177 = r_176;
x_178 = x_177;
{ let __nm_s = v_167.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_199 = x_178;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_179: u32;
let mut t_180: u8;
let mut t_181: u32;
let mut t_182: u8;
let mut t_183: u8;
let mut r_198: Arc<Vec<Arc<String>>>;
v_179 = __f0;
t_180 = (((v_179) == (0u32)) as u8);
t_181 = k_strata_kernel_limits_MAX_SUMMARY_FAN_OUT_392c7181(0u8);
t_182 = (((t_181) < (v_179)) as u8);
t_183 = ((t_180) | (t_182));
if (t_183) != 0 {
let mut t_184: Arc<String>;
let mut t_185: Arc<String>;
let mut t_186: Big;
let mut t_187: Arc<String>;
let mut t_188: Arc<String>;
let mut t_189: Arc<String>;
let mut t_190: u32;
let mut t_191: Big;
let mut t_192: Arc<String>;
let mut t_193: Arc<String>;
t_184 = __nm_cat(__nm_t59cd9d22f132bbb7(), &*{x_71});
t_185 = __nm_cat(t_184, &*{": a fan-out cap of "});
t_186 = __nm_bofu(((v_179) as u128));
t_187 = __nm_bdec(t_186);
t_188 = __nm_cat(t_185, &*{t_187});
t_189 = __nm_cat(t_188, &*{" is outside 1 to "});
t_190 = k_strata_kernel_limits_MAX_SUMMARY_FAN_OUT_392c7181(0u8);
t_191 = __nm_bofu(((t_190) as u128));
t_192 = __nm_bdec(t_191);
t_193 = __nm_cat(t_189, &*{t_192});
r_198 = { let mut __t = x_178; let __v = t_193; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
let mut r_195: u8;
let mut r_197: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_65.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_195 = 0u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
r_195 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_195) != 0 {
let mut t_196: Arc<String>;
t_196 = __nm_cat(x_71, &*{": a roll-up groups by its list of references alone"});
r_197 = { let mut __t = x_178; let __v = t_196; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_197 = x_178;
}
r_198 = r_197;
}
r_199 = r_198;
}
_ => {
__nm_trap();
}
}
}
r_200 = r_199;
return r_200;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o4(mut t_65: Tstrata_types_AggregateDef, mut x_71: Arc<String>, mut x_208: Arc<Vec<Arc<String>>>, mut v_209: Tstrata_types_FieldId, mut x_7: Arc<Vec<Tstrata_types_FieldId>>, mut v_17: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Arc<String>>> {
let mut r_216: Arc<Vec<Arc<String>>>;
let mut x_217: Arc<Vec<Arc<String>>>;
let mut t_218: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>;
let mut r_219: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_65.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
let mut t_210: Arc<String>;
t_210 = __nm_cat(x_71.clone(), &*{": a second group field needs a first one"});
r_216 = { let mut __t = x_208; let __v = t_210; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_211: Tstrata_types_FieldId;
let mut t_212: u8;
let mut r_215: Arc<Vec<Arc<String>>>;
v_211 = __f0;
t_212 = k_strata_types_FieldId_eq_929a38f5_u(v_211, v_209.clone());
if (t_212) != 0 {
let mut t_213: Arc<String>;
let mut t_214: Arc<String>;
t_213 = __nm_cat(x_71.clone(), &*{": the group fields are both "});
t_214 = __nm_cat(t_213, &*{v_209.f_0.clone()});
r_215 = { let mut __t = x_208; let __v = t_214; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_215 = x_208;
}
r_216 = r_215;
}
_ => {
__nm_trap();
}
}
}
x_217 = r_216;
t_218 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_groupable_a46a7dc0(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_219 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_217, x_71, x_7, v_17, __nm_tab89c4df50bc2344(), v_209, t_218);
return r_219;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o5(mut t_65: Tstrata_types_AggregateDef, mut x_71: Arc<String>, mut x_220: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_275: Arc<Vec<Arc<String>>>;
let mut r_276: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_65.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
let mut t_251: Arc<String>;
let mut t_252: u32;
let mut t_253: Big;
let mut t_254: Arc<String>;
let mut t_255: Arc<String>;
let mut t_256: Arc<String>;
let mut t_257: Arc<dyn Fn(u32) -> Arc<String>>;
let mut t_258: Arc<String>;
let mut t_259: Arc<String>;
t_251 = __nm_cat(x_71, &*{": a top list is of 1 to "});
t_252 = k_strata_kernel_limits_MAX_TOP_LEN_70abd6e7(0u8);
t_253 = __nm_bofu(((t_252) as u128));
t_254 = __nm_bdec(t_253);
t_255 = __nm_cat(t_251, &*{t_254});
t_256 = __nm_cat(t_255, &*{" records, not "});
t_257 = { (Arc::new(move |_a0: u32| -> Arc<String> { k_strata_kernel_debug_u32_b59a57a5(_a0) }) as Arc<dyn Fn(u32) -> Arc<String>>) };
t_258 = k_strata_kernel_debug_option_20a64c27_u(t_257, t_65.f_5);
t_259 = __nm_cat(t_256, &*{t_258});
r_275 = { let mut __t = x_220; let __v = t_259; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_260: u32;
let mut t_261: u8;
let mut t_262: u32;
let mut t_263: u8;
let mut t_264: u8;
let mut r_274: Arc<Vec<Arc<String>>>;
v_260 = __f0.clone();
t_261 = (((1u32) <= (v_260)) as u8);
t_262 = k_strata_kernel_limits_MAX_TOP_LEN_70abd6e7(0u8);
t_263 = (((v_260) <= (t_262)) as u8);
t_264 = ((t_261) & (t_263));
if (t_264) != 0 {
r_274 = x_220;
} else {
let mut t_265: Arc<String>;
let mut t_266: u32;
let mut t_267: Big;
let mut t_268: Arc<String>;
let mut t_269: Arc<String>;
let mut t_270: Arc<String>;
let mut t_271: Arc<dyn Fn(u32) -> Arc<String>>;
let mut t_272: Arc<String>;
let mut t_273: Arc<String>;
t_265 = __nm_cat(x_71, &*{": a top list is of 1 to "});
t_266 = k_strata_kernel_limits_MAX_TOP_LEN_70abd6e7(0u8);
t_267 = __nm_bofu(((t_266) as u128));
t_268 = __nm_bdec(t_267);
t_269 = __nm_cat(t_265, &*{t_268});
t_270 = __nm_cat(t_269, &*{" records, not "});
t_271 = { (Arc::new(move |_a0: u32| -> Arc<String> { k_strata_kernel_debug_u32_b59a57a5(_a0) }) as Arc<dyn Fn(u32) -> Arc<String>>) };
t_272 = k_strata_kernel_debug_option_20a64c27_u(t_271, t_65.f_5);
t_273 = __nm_cat(t_270, &*{t_272});
r_274 = { let mut __t = x_220; let __v = t_273; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
r_275 = r_274;
}
_ => {
__nm_trap();
}
}
}
r_276 = r_275;
return r_276;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o6(mut x_19: Arc<String>, mut t_23: Tstrata_types_FieldId, mut v_17: Tstrata_types_ObjectTypeDef, mut t_22: Tstd_Tuple2_6ad711f0) -> Arc<Vec<Arc<String>>> {
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut r_35: Arc<Vec<Arc<String>>>;
t_29 = __nm_cat(x_19, &*{": declares "});
t_30 = __nm_cat(t_29, &*{t_23.f_0});
t_31 = __nm_cat(t_30, &*{", which "});
t_32 = v_17.f_0.f_0;
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = __nm_cat(t_33, &*{" lacks"});
r_35 = { let mut __t = t_22.f_0; let __v = t_34; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
return r_35;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o7(mut x_19: Arc<String>, mut t_23: Tstrata_types_FieldId, mut x_36: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut r_42: Arc<Vec<Arc<String>>>;
t_39 = __nm_cat(x_19, &*{": declares "});
t_40 = __nm_cat(t_39, &*{t_23.f_0});
t_41 = __nm_cat(t_40, &*{" twice"});
r_42 = { let mut __t = x_36; let __v = t_41; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
return r_42;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o8(mut x_19: Arc<String>, mut x_6: Arc<Vec<Tstrata_types_AggregateDef>>, mut x_47: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Big;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Big;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut r_60: Arc<Vec<Arc<String>>>;
t_51 = __nm_cat(__nm_t59cd9d22f132bbb7(), &*{x_19});
t_52 = __nm_cat(t_51, &*{" declares "});
t_53 = __nm_bofu(((({x_6}.len() as u64)) as u128));
t_54 = __nm_bdec(t_53);
t_55 = __nm_cat(t_52, &*{t_54});
t_56 = __nm_cat(t_55, &*{" aggregates, more than the maximum of "});
t_57 = k_strata_kernel_limits_MAX_AGGREGATES_PER__65799278(0u8);
t_58 = __nm_bdec(t_57);
t_59 = __nm_cat(t_56, &*{t_58});
r_60 = { let mut __t = x_47; let __v = t_59; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
return r_60;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_o9(mut x_71: Arc<String>, mut t_65: Tstrata_types_AggregateDef, mut x_76: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Big;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: u32;
let mut t_90: Big;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut r_93: Arc<Vec<Arc<String>>>;
t_83 = __nm_cat(__nm_t59cd9d22f132bbb7(), &*{x_71});
t_84 = __nm_cat(t_83, &*{": a scan bound of "});
t_85 = __nm_bofu(((t_65.f_7) as u128));
t_86 = __nm_bdec(t_85);
t_87 = __nm_cat(t_84, &*{t_86});
t_88 = __nm_cat(t_87, &*{" is outside 1 to "});
t_89 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_90 = __nm_bofu(((t_89) as u128));
t_91 = __nm_bdec(t_90);
t_92 = __nm_cat(t_88, &*{t_91});
r_93 = { let mut __t = x_76; let __v = t_92; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
return r_93;
}

pub fn k_strata_kernel_aggregates_refusal_864b78ef_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<String>, mut a2: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_DomainError;
let mut t_1: Arc<Vec<Tstrata_types_Check>>;
let mut t_2: Tstrata_types_Check;
let mut t_3: Arc<Vec<Tstrata_types_Check>>;
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u(a0, a2.clone());
t_1 = k_strata_kernel_aggregates_refusal_864b78ef_u_k8e10d99c();
t_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(a1, a2);
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.aggregates.refusal", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_0, t_3);
}

fn k_strata_kernel_aggregates_refusal_864b78ef_u_k8e10d99c__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_aggregates_refusal_864b78ef_u_k8e10d99c() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_aggregates_refusal_864b78ef_u_k8e10d99c, k_strata_kernel_aggregates_refusal_864b78ef_u_k8e10d99c__nm_init)) }

pub fn k_strata_kernel_aggregates_roll_up_02d74ad1(mut a0: Tstrata_types_AggregateDef) -> u8 {
let mut r_3: u8;
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ff8609c::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
let mut v_0: Tstrata_types_SummaryDecl;
let mut r_2: u8;
v_0 = __f0;
{ let __nm_s = v_0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_2 = 0u8;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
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
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut x_1: Tstd_Option_deb6976a;
let mut r_105: Arc<Vec<Arc<String>>>;
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_44a7418e_u(t_0, a0.f_8.clone(), a3.f_0.clone());
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_2 = __nm_cat(__nm_t3776096e9733584b(), &*{a1});
t_3 = __nm_cat(t_2, &*{": unknown query "});
t_4 = a3.f_0.f_0;
t_5 = __nm_cat(t_3, &*{t_4});
r_105 = { let mut __t = a5; let __v = t_5; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_6: Tstrata_types_QueryDef;
v_6 = __f0;
r_105 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_o0(v_6, a3, a5, a1, a0, a2, a4);
}
_ => {
__nm_trap();
}
}
}
return r_105;
}

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k9367a3ff__nm_init() -> Arc<Vec<Tstd_Tuple2_ee79482c>> {
return Arc::new(Vec::<Tstd_Tuple2_ee79482c>::new());
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k9367a3ff() -> Arc<Vec<Tstd_Tuple2_ee79482c>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k9367a3ff, k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k9367a3ff__nm_init)) }

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_o0(mut v_6: Tstrata_types_QueryDef, mut a3: Tstd_Tuple4_4e479f68, mut a5: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a0: Tstrata_types_TenantSchema, mut a2: Tstrata_types_ObjectTypeId, mut a4: u8) -> Arc<Vec<Arc<String>>> {
let mut x_7: Tstd_Set_284063f7;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: u8;
let mut r_16: Arc<Vec<Arc<String>>>;
let mut x_17: Arc<Vec<Arc<String>>>;
let mut r_19: Arc<Vec<Tstd_Tuple2_ee79482c>>;
let mut x_20: Arc<Vec<Tstd_Tuple2_ee79482c>>;
let mut t_21: Arc<Vec<Arc<String>>>;
let mut t_23: u64;
let mut t_24: u64;
let mut x_51: Arc<Vec<Arc<String>>>;
let mut t_52: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_53: Tstd_Option_414b82b7;
let mut t_54: Tstd_Option_414b82b7;
let mut t_56: u64;
let mut t_57: u64;
let mut x_63: Tstd_Option_414b82b7;
let mut r_104: Arc<Vec<Arc<String>>>;
let mut r_105: Arc<Vec<Arc<String>>>;
x_7 = v_6.f_3.clone();
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_set_has_d3ea80de_u(t_8, x_7.clone(), a3.f_2.clone());
if (t_9) != 0 {
r_16 = a5;
} else {
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
t_10 = __nm_cat(a1.clone(), &*{": query "});
t_11 = a3.f_0.f_0.clone();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = __nm_cat(t_12, &*{" has no list parameter "});
t_14 = __nm_cat(t_13, &*{a3.f_2.clone()});
t_15 = __nm_cat(t_14, &*{" for the rows"});
r_16 = { let mut __t = a5; let __v = t_15; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
x_17 = r_16;
{ let __nm_s = a3.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4754939d::C0 => {
r_19 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k9367a3ff();
}
__nm_Tstd_Option_4754939d::C1(__f0) => {
let mut v_18: Tstd_Map_be31dcb4;
v_18 = __f0.clone();
r_19 = k_std_map_entries_1d1ceaac(v_18);
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
t_21 = x_17;
t_23 = 0u64;
t_24 = (x_20.len() as u64);
'l_L_25: loop {
__nm_tick("strata.kernel.aggregates.row_lookup_problems");
let mut t_22: Tstd_Tuple2_ee79482c;
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_27: u8;
let mut r_33: Arc<Vec<Arc<String>>>;
let mut x_34: Arc<Vec<Arc<String>>>;
let mut t_35: u8;
let mut r_39: Arc<Vec<Arc<String>>>;
let mut x_40: Arc<Vec<Arc<String>>>;
let mut r_50: Arc<Vec<Arc<String>>>;
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = x_20[__nm_ix(t_23)].clone();
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_27 = k_std_set_has_d3ea80de_u(t_26, x_7.clone(), t_22.f_0.clone());
if (t_27) != 0 {
r_33 = t_21;
} else {
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
t_28 = __nm_cat(a1.clone(), &*{": query "});
t_29 = a3.f_0.f_0.clone();
t_30 = __nm_cat(t_28, &*{t_29});
t_31 = __nm_cat(t_30, &*{" has no parameter "});
t_32 = __nm_cat(t_31, &*{t_22.f_0.clone()});
r_33 = { let mut __t = t_21; let __v = t_32; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
x_34 = r_33;
t_35 = __nm_seq(&*{t_22.f_0.clone()}, &*{a3.f_2.clone()});
if (t_35) != 0 {
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
t_36 = __nm_cat(a1.clone(), &*{": "});
t_37 = __nm_cat(t_36, &*{a3.f_2.clone()});
t_38 = __nm_cat(t_37, &*{" is given the rows, not an argument"});
r_39 = { let mut __t = x_34; let __v = t_38; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
} else {
r_39 = x_34;
}
x_40 = r_39;
{ let __nm_s = t_22.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
t_46 = __nm_cat(a1.clone(), &*{": "});
t_47 = __nm_cat(t_46, &*{t_22.f_0});
t_48 = __nm_cat(t_47, &*{" reads a section, which a row lookup does not"});
r_50 = { let mut __t = x_40; let __v = t_48; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
_ => {
r_50 = x_40;
}
}
}
t_21 = r_50;
t_23 = (t_23).wrapping_add(1u64);
}
x_51 = t_21;
t_52 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_6.clone());
t_53 = __nm_c809350a0c7113943();
t_54 = t_53;
t_56 = 0u64;
t_57 = (t_52.len() as u64);
'l_L_58: loop {
__nm_tick("strata.kernel.aggregates.row_lookup_problems");
let mut t_55: Tstrata_types_AggregateDef;
let mut r_62: Tstd_Option_414b82b7;
if ((((t_56) >= (t_57)) as u8)) != 0 {
break 'l_L_58;
} else {
}
t_55 = t_52[__nm_ix(t_56)].clone();
{ let __nm_s = t_54.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
let mut t_59: u8;
let mut r_60: Tstd_Option_414b82b7;
t_59 = k_strata_types_AggregateId_eq_ff20ac64_u(t_55.f_0.clone(), a3.f_1.clone());
if (t_59) != 0 {
r_60 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_55)) };
} else {
r_60 = __nm_c809350a0c7113943();
}
r_62 = r_60;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
r_62 = t_54;
}
_ => {
__nm_trap();
}
}
}
t_54 = r_62;
t_56 = (t_56).wrapping_add(1u64);
}
x_63 = t_54;
{ let __nm_s = x_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_414b82b7::C0 => {
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
t_64 = __nm_cat(a1, &*{": query "});
t_65 = a3.f_0.f_0;
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = __nm_cat(t_66, &*{" declares no aggregate "});
t_68 = a3.f_1.f_0;
t_69 = __nm_cat(t_67, &*{t_68});
r_104 = { let mut __t = x_51; let __v = t_69; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
let mut v_70: Tstrata_types_AggregateDef;
v_70 = __f0;
r_104 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_o1(v_70, a0, v_6, a2, x_51, a1, a3, a4);
}
_ => {
__nm_trap();
}
}
}
r_105 = r_104;
return r_105;
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_o1(mut v_70: Tstrata_types_AggregateDef, mut a0: Tstrata_types_TenantSchema, mut v_6: Tstrata_types_QueryDef, mut a2: Tstrata_types_ObjectTypeId, mut x_51: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a3: Tstd_Tuple4_4e479f68, mut a4: u8) -> Arc<Vec<Arc<String>>> {
let mut r_83: u8;
let mut r_89: Arc<Vec<Arc<String>>>;
let mut x_90: Arc<Vec<Arc<String>>>;
let mut r_102: Arc<Vec<Arc<String>>>;
let mut x_103: Arc<Vec<Arc<String>>>;
let mut r_104: Arc<Vec<Arc<String>>>;
{ let __nm_s = v_70.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_83 = 0u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_71: Tstrata_types_FieldId;
let mut t_72: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_73: Tstd_Option_c840c1c2;
let mut r_82: u8;
v_71 = __f0;
t_72 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_73 = k_std_map_get_72d7be2b_u(t_72, a0.f_1, v_6.f_1);
{ let __nm_s = t_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_82 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_74: Tstrata_types_ObjectTypeDef;
let mut t_75: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_76: Tstd_Option_0e9265c3;
let mut r_81: u8;
v_74 = __f0;
t_75 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_76 = k_std_map_get_57f6cd71_u(t_75, v_74.f_2, v_71);
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_81 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_77: Tstrata_types_FieldDef;
let mut t_78: Tstd_Option_7c596d00;
let mut r_80: u8;
v_77 = __f0;
t_78 = k_strata_kernel_types_FieldType_ref_target_01044950(v_77.f_2);
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_80 = 0u8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_79: Tstd_Tuple3_80823475;
v_79 = __f0;
r_80 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_79.f_0, a2.clone());
}
_ => {
__nm_trap();
}
}
}
r_81 = r_80;
}
_ => {
__nm_trap();
}
}
}
r_82 = r_81;
}
_ => {
__nm_trap();
}
}
}
r_83 = r_82;
}
_ => {
__nm_trap();
}
}
}
if (r_83) != 0 {
r_89 = x_51;
} else {
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
t_84 = __nm_cat(a1.clone(), &*{": aggregate "});
t_85 = a3.f_1.f_0;
t_86 = __nm_cat(t_84, &*{t_85});
t_87 = __nm_cat(t_86, &*{" must group by a reference field to "});
t_88 = __nm_cat(t_87, &*{a2.f_0});
r_89 = { let mut __t = x_51; let __v = t_88; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
x_90 = r_89;
if (a4) != 0 {
let mut r_91: u8;
let mut t_92: u8;
let mut r_94: u8;
let mut t_95: u8;
let mut r_97: Arc<Vec<Arc<String>>>;
{ let __nm_s = v_70.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AggregateKind::C0 => {
r_91 = 1u8;
}
_ => {
r_91 = 0u8;
}
}
}
t_92 = ((r_91) ^ (1u8));
{ let __nm_s = v_70.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_94 = 0u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
r_94 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_95 = ((t_92) | (r_94));
if (t_95) != 0 {
let mut t_96: Arc<String>;
t_96 = __nm_cat(a1, &*{": a mark is a count grouped by the row reference alone"});
r_97 = { let mut __t = x_90; let __v = t_96; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
} else {
r_97 = x_90;
}
r_102 = r_97;
} else {
let mut r_99: u8;
let mut r_101: Arc<Vec<Arc<String>>>;
{ let __nm_s = v_70.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_99 = 1u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
r_99 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_99) != 0 {
let mut t_100: Arc<String>;
t_100 = __nm_cat(a1, &*{": a join groups by the row reference and a second field"});
r_101 = { let mut __t = x_90; let __v = t_100; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
} else {
r_101 = x_90;
}
r_102 = r_101;
}
x_103 = r_102;
r_104 = x_103;
return r_104;
}

struct __nm_Ks {
__nm_c809350a0c7113943: std::cell::RefCell<Option<Tstd_Option_414b82b7>>,
__nm_t1a8ecd217493c0a3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3ca1a1fc7dc75a76: std::cell::RefCell<Option<Arc<String>>>,
__nm_t59cd9d22f132bbb7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9314295f797c7411: std::cell::RefCell<Option<Arc<String>>>,
__nm_tab89c4df50bc2344: std::cell::RefCell<Option<Arc<String>>>,
__nm_td79b6f1757cf6cb1: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_AggregateDef>>>>,
k_strata_kernel_aggregates_declared_of_bb9a615b_k81d7ab1a: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_FieldId>>>>,
k_strata_kernel_aggregates_refusal_864b78ef_u_k8e10d99c: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k9367a3ff: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_ee79482c>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c809350a0c7113943: std::cell::RefCell::new(None), __nm_t1a8ecd217493c0a3: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t3ca1a1fc7dc75a76: std::cell::RefCell::new(None), __nm_t59cd9d22f132bbb7: std::cell::RefCell::new(None), __nm_t9314295f797c7411: std::cell::RefCell::new(None), __nm_tab89c4df50bc2344: std::cell::RefCell::new(None), __nm_td79b6f1757cf6cb1: std::cell::RefCell::new(None), k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970: std::cell::RefCell::new(None), k_strata_kernel_aggregates_declared_of_bb9a615b_k81d7ab1a: std::cell::RefCell::new(None), k_strata_kernel_aggregates_refusal_864b78ef_u_k8e10d99c: std::cell::RefCell::new(None), k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k9367a3ff: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c809350a0c7113943() -> Tstd_Option_414b82b7 { __NM_KS.with(|k| __nm_kget(&k.__nm_c809350a0c7113943, || Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) })) }
#[inline]
fn __nm_t1a8ecd217493c0a3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1a8ecd217493c0a3, || Arc::new(String::from("query ")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t3ca1a1fc7dc75a76() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3ca1a1fc7dc75a76, || Arc::new(String::from("sum field")))) }
#[inline]
fn __nm_t59cd9d22f132bbb7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t59cd9d22f132bbb7, || Arc::new(String::from("limit: ")))) }
#[inline]
fn __nm_t9314295f797c7411() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9314295f797c7411, || Arc::new(String::from("field")))) }
#[inline]
fn __nm_tab89c4df50bc2344() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tab89c4df50bc2344, || Arc::new(String::from("group field")))) }
#[inline]
fn __nm_td79b6f1757cf6cb1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td79b6f1757cf6cb1, || Arc::new(String::from("view ")))) }

