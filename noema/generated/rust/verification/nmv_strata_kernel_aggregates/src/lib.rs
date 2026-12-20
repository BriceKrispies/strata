#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc_1::*;
use nmv_std_char_cyc_2::*;
use nmv_std_char_cyc_3::*;
use nmv_std_char_cyc_4::*;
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
use nmv_strata_types_2::*;

pub fn k_strata_kernel_aggregates_aggregates_of_f9b6f456(mut a0: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_types_AggregateDef>> {
let mut t_0: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut r_2: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
t_0 = a0.f_6.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_AggregateDef>::new());
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_aggregates_declared_of_bb9a615b(mut a0: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_types_FieldId>> {
let mut t_0: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_2: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
t_0 = a0.f_7.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_aggregates_groupable_a46a7dc0(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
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
v_0 = __f0.clone();
v_1 = __f1.clone();
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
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

pub fn k_strata_kernel_aggregates_named_field_bc1da15c_u(mut a0: Arc<Vec<Arc<str>>>, mut a1: Arc<str>, mut a2: Arc<Vec<Tstrata_types_FieldId>>, mut a3: Tstrata_types_ObjectTypeDef, mut a4: Arc<str>, mut a5: Tstrata_types_FieldId, mut a6: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut x_1: u8 = 0u8;
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut r_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_12: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut v_23: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_24: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut r_37: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = k_strata_types_FieldId_eq_929a38f5(a5.clone());
x_1 = k_std_array_any_5fb98682_u(t_0, a2);
if (x_1) != 0 {
r_8 = a0;
} else {
t_2 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(": ")));
t_3 = __nm_cat(&*(t_2), &*(a4.clone()));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(" ")));
t_5 = a5.f_0.clone();
t_6 = __nm_cat(&*(t_4), &*(t_5));
t_7 = __nm_cat(&*(t_6), &*(Arc::<str>::from(" is not a declared field")));
r_8 = { let mut __t = a0; let __v = t_7; __nm_push("strata.kernel.aggregates.named_field", &mut __t, __v); __t };
}
x_9 = r_8;
t_10 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_11 = a3.f_2.clone();
x_12 = k_std_map_get_57f6cd71_u(t_10, t_11, a5.clone());
{ let __nm_s = x_12;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_13 = __nm_cat(&*(a1), &*(Arc::<str>::from(": ")));
t_14 = __nm_cat(&*(t_13), &*(a4));
t_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from(" ")));
t_16 = a5.f_0.clone();
t_17 = __nm_cat(&*(t_15), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(", which ")));
t_19 = a3.f_0.clone();
t_20 = t_19.f_0.clone();
t_21 = __nm_cat(&*(t_18), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(" lacks")));
r_38 = { let mut __t = x_9; let __v = t_22; __nm_push("strata.kernel.aggregates.named_field", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_23 = __f0.clone();
t_24 = v_23.f_2.clone();
t_25 = (&*(a6))(t_24);
t_26 = ((t_25) ^ (1u8));
if (t_26) != 0 {
t_27 = __nm_cat(&*(a1), &*(Arc::<str>::from(": ")));
t_28 = __nm_cat(&*(t_27), &*(a4));
t_29 = __nm_cat(&*(t_28), &*(Arc::<str>::from(" ")));
t_30 = a5.f_0.clone();
t_31 = __nm_cat(&*(t_29), &*(t_30));
t_32 = __nm_cat(&*(t_31), &*(Arc::<str>::from(" of type ")));
t_33 = v_23.f_2.clone();
t_34 = k_strata_kernel_types_FieldType_name_f8696b0f(t_33);
t_35 = __nm_cat(&*(t_32), &*(t_34));
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(" is not one this aggregate admits")));
r_37 = { let mut __t = x_9; let __v = t_36; __nm_push("strata.kernel.aggregates.named_field", &mut __t, __v); __t };
} else {
r_37 = x_9;
}
r_38 = r_37;
}
_ => {
__nm_trap();
}
}
}
return r_38;
}

pub fn k_strata_kernel_aggregates_orderable_bbc8a36a(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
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
v_0 = __f0.clone();
v_1 = __f1.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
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

pub fn k_strata_kernel_aggregates_problems_17b05020_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_QueryDef>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_7: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut x_8: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_17: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_19: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_20: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_21: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut x_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_25: Tstd_Tuple2_6ad711f0 = Tstd_Tuple2_6ad711f0::__nm_zero();
let mut t_26: Tstd_Tuple2_6ad711f0 = Tstd_Tuple2_6ad711f0::__nm_zero();
let mut t_27: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut t_31: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_32: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_33: u8 = 0u8;
let mut t_34: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut r_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_46: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_47: u8 = 0u8;
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut r_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_53: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_54: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_55: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_56: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut x_57: Tstd_Tuple2_6ad711f0 = Tstd_Tuple2_6ad711f0::__nm_zero();
let mut x_58: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: u8 = 0u8;
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Big = Big::default();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Big = Big::default();
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut r_71: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_72: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_73: Tstd_Set_5459b631 = Tstd_Set_5459b631::__nm_zero();
let mut t_74: Tstd_Tuple2_ed404424 = Tstd_Tuple2_ed404424::__nm_zero();
let mut t_75: Tstd_Tuple2_ed404424 = Tstd_Tuple2_ed404424::__nm_zero();
let mut t_76: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_77: u64 = 0u64;
let mut t_78: u64 = 0u64;
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut x_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>>);
let mut t_85: Tstd_Set_5459b631 = Tstd_Set_5459b631::__nm_zero();
let mut t_86: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut x_87: u8 = 0u8;
let mut t_88: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut r_90: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_91: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_92: Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>>);
let mut t_93: Tstd_Set_5459b631 = Tstd_Set_5459b631::__nm_zero();
let mut t_94: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut x_95: Tstd_Set_5459b631 = Tstd_Set_5459b631::__nm_zero();
let mut t_96: u32 = 0u32;
let mut t_97: u8 = 0u8;
let mut t_98: u32 = 0u32;
let mut t_99: u32 = 0u32;
let mut t_100: u8 = 0u8;
let mut t_101: u8 = 0u8;
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: u32 = 0u32;
let mut t_105: Big = Big::default();
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: u32 = 0u32;
let mut t_110: Big = Big::default();
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut r_113: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_114: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_115: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_116: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_117: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut r_121: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_122: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut v_124: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_133: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_134: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_135: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut v_137: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_146: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_147: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_148: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut v_150: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_151: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_152: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_153: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut v_155: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_156: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_157: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_158: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut v_160: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_161: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_162: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_163: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_164: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_165: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_166: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut v_167: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut r_169: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_170: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_171: u8 = 0u8;
let mut t_183: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut v_184: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut r_185: u8 = 0u8;
let mut r_194: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_195: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_196: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_197: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_198: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut v_199: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_200: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut r_201: u8 = 0u8;
let mut t_202: Arc<str> = Arc::<str>::from("");
let mut r_203: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_204: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_205: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_206: Big = Big::default();
let mut t_207: Big = Big::default();
let mut t_208: u8 = 0u8;
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut r_210: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_211: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_212: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_213: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_214: u32 = 0u32;
let mut t_215: u8 = 0u8;
let mut t_216: u32 = 0u32;
let mut t_217: u8 = 0u8;
let mut t_218: u8 = 0u8;
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Big = Big::default();
let mut t_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: u32 = 0u32;
let mut t_226: Big = Big::default();
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_230: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_231: u8 = 0u8;
let mut t_232: Arc<str> = Arc::<str>::from("");
let mut r_233: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_234: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_235: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_236: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_237: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_238: u8 = 0u8;
let mut t_239: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut v_240: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut r_241: u8 = 0u8;
let mut t_242: u8 = 0u8;
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut r_244: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_245: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_246: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_247: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_248: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_249: Arc<str> = Arc::<str>::from("");
let mut v_250: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_251: u8 = 0u8;
let mut t_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Arc<str> = Arc::<str>::from("");
let mut t_254: Arc<str> = Arc::<str>::from("");
let mut r_255: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_256: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_257: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_258: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_259: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_260: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_261: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_262: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_263: u32 = 0u32;
let mut t_264: Arc<str> = Arc::<str>::from("");
let mut t_265: Big = Big::default();
let mut t_266: Arc<str> = Arc::<str>::from("");
let mut t_267: Arc<str> = Arc::<str>::from("");
let mut r_268: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_269: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_270: u32 = 0u32;
let mut t_271: Arc<str> = Arc::<str>::from("");
let mut t_272: Big = Big::default();
let mut t_273: Arc<str> = Arc::<str>::from("");
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut r_275: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_276: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_277: u32 = 0u32;
let mut t_278: Arc<str> = Arc::<str>::from("");
let mut t_279: Big = Big::default();
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Arc<str> = Arc::<str>::from("");
let mut r_282: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_283: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_284: u32 = 0u32;
let mut t_285: Arc<str> = Arc::<str>::from("");
let mut t_286: Big = Big::default();
let mut t_287: Arc<str> = Arc::<str>::from("");
let mut t_288: Arc<str> = Arc::<str>::from("");
let mut r_289: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_290: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_291: u32 = 0u32;
let mut t_292: Arc<str> = Arc::<str>::from("");
let mut t_293: Big = Big::default();
let mut t_294: Arc<str> = Arc::<str>::from("");
let mut t_295: Arc<str> = Arc::<str>::from("");
let mut r_296: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_297: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_298: Arc<str> = Arc::<str>::from("");
let mut t_299: u32 = 0u32;
let mut t_300: Big = Big::default();
let mut t_301: Arc<str> = Arc::<str>::from("");
let mut t_302: Arc<str> = Arc::<str>::from("");
let mut t_303: Arc<str> = Arc::<str>::from("");
let mut t_304: Arc<dyn Fn(u32) -> Arc<str>> = (Arc::new(|_p0: u32| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(u32) -> Arc<str>>);
let mut t_305: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_306: Arc<str> = Arc::<str>::from("");
let mut t_307: Arc<str> = Arc::<str>::from("");
let mut v_308: u32 = 0u32;
let mut t_309: u8 = 0u8;
let mut t_310: u32 = 0u32;
let mut t_311: u8 = 0u8;
let mut t_312: u8 = 0u8;
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut t_314: u32 = 0u32;
let mut t_315: Big = Big::default();
let mut t_316: Arc<str> = Arc::<str>::from("");
let mut t_317: Arc<str> = Arc::<str>::from("");
let mut t_318: Arc<str> = Arc::<str>::from("");
let mut t_319: Arc<dyn Fn(u32) -> Arc<str>> = (Arc::new(|_p0: u32| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(u32) -> Arc<str>>);
let mut t_320: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_321: Arc<str> = Arc::<str>::from("");
let mut t_322: Arc<str> = Arc::<str>::from("");
let mut r_323: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_324: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_325: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_326: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_327: Tstd_Tuple2_ed404424 = Tstd_Tuple2_ed404424::__nm_zero();
let mut r_328: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_329: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_330: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_331: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_332: Arc<Vec<Tstrata_types_ViewDef>> = Arc::new(Vec::new());
let mut t_333: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_334: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_335: u64 = 0u64;
let mut t_336: u64 = 0u64;
let mut t_338: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_339: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_340: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_341: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_342: u64 = 0u64;
let mut t_343: u64 = 0u64;
let mut t_345: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_346: Tstd_Option_b8b0810d = Tstd_Option_b8b0810d::__nm_zero();
let mut v_347: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_348: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_349: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_350: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_351: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_352: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_356: Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8> = (Arc::new(|_p0: Tstrata_types_AggregateDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>);
let mut t_357: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_358: u8 = 0u8;
let mut t_359: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_360: Arc<str> = Arc::<str>::from("");
let mut t_361: Arc<str> = Arc::<str>::from("");
let mut t_362: Arc<str> = Arc::<str>::from("");
let mut t_363: Arc<str> = Arc::<str>::from("");
let mut t_364: Arc<str> = Arc::<str>::from("");
let mut t_365: Arc<str> = Arc::<str>::from("");
let mut t_366: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_367: Arc<str> = Arc::<str>::from("");
let mut t_368: Arc<str> = Arc::<str>::from("");
let mut t_369: Arc<str> = Arc::<str>::from("");
let mut t_370: Arc<str> = Arc::<str>::from("");
let mut t_371: Arc<str> = Arc::<str>::from("");
let mut r_372: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_373: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_374: Big = Big::default();
let mut t_375: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_376: Big = Big::default();
let mut t_377: u8 = 0u8;
let mut t_378: Big = Big::default();
let mut t_379: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_380: Big = Big::default();
let mut t_381: u8 = 0u8;
let mut t_382: u8 = 0u8;
let mut t_383: u8 = 0u8;
let mut t_384: u8 = 0u8;
let mut t_385: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_386: Arc<str> = Arc::<str>::from("");
let mut t_387: Arc<str> = Arc::<str>::from("");
let mut t_388: Arc<str> = Arc::<str>::from("");
let mut t_389: Arc<str> = Arc::<str>::from("");
let mut t_390: Arc<str> = Arc::<str>::from("");
let mut t_391: Arc<str> = Arc::<str>::from("");
let mut r_392: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_393: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_394: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_395: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_396: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_8.clone();
t_1 = k_std_map_values_2725ca6a(t_0);
t_2 = a1;
t_4 = 0u64;
t_5 = (t_1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.aggregates.problems");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_1[__nm_ix(t_4)].clone();
x_7 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(t_3.clone());
x_8 = k_strata_kernel_aggregates_declared_of_bb9a615b(t_3.clone());
t_9 = __nm_bofu((((x_7.len() as u64)) as u128));
t_10 = Big::S(0i64);
t_11 = __nm_beq(t_9, t_10);
t_12 = __nm_bofu((((x_8.len() as u64)) as u128));
t_13 = Big::S(0i64);
t_14 = __nm_beq(t_12, t_13);
t_15 = ((t_11) & (t_14));
if (t_15) != 0 {
r_329 = t_2;
} else {
t_16 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_17 = a0.f_1.clone();
t_18 = t_3.f_1.clone();
t_19 = k_std_map_get_72d7be2b_u(t_16, t_17, t_18);
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_328 = t_2;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_20 = __f0.clone();
t_21 = t_3.f_0.clone();
t_22 = t_21.f_0.clone();
x_23 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_22));
t_24 = k_std_set_empty_2e508217();
t_25 = Tstd_Tuple2_6ad711f0 { f_0: t_2, f_1: t_24 };
t_26 = t_25;
t_28 = 0u64;
t_29 = (x_8.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.aggregates.problems");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = x_8[__nm_ix(t_28)].clone();
t_31 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_32 = v_20.f_2.clone();
t_33 = k_std_map_has_e02d1ba1_u(t_31, t_32, t_27.clone());
if (t_33) != 0 {
r_43 = t_26.f_0.clone();
} else {
t_34 = t_26.f_0.clone();
t_35 = __nm_cat(&*(x_23.clone()), &*(Arc::<str>::from(": declares ")));
t_36 = t_27.f_0.clone();
t_37 = __nm_cat(&*(t_35), &*(t_36));
t_38 = __nm_cat(&*(t_37), &*(Arc::<str>::from(", which ")));
t_39 = v_20.f_0.clone();
t_40 = t_39.f_0.clone();
t_41 = __nm_cat(&*(t_38), &*(t_40));
t_42 = __nm_cat(&*(t_41), &*(Arc::<str>::from(" lacks")));
r_43 = { let mut __t = t_34; let __v = t_42; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
x_44 = r_43;
t_45 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_46 = t_26.f_1.clone();
t_47 = k_std_set_has_f402d93c_u(t_45, t_46, t_27.clone());
if (t_47) != 0 {
t_48 = __nm_cat(&*(x_23.clone()), &*(Arc::<str>::from(": declares ")));
t_49 = t_27.f_0.clone();
t_50 = __nm_cat(&*(t_48), &*(t_49));
t_51 = __nm_cat(&*(t_50), &*(Arc::<str>::from(" twice")));
r_52 = { let mut __t = x_44; let __v = t_51; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_52 = x_44;
}
x_53 = r_52;
t_54 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_55 = t_26.f_1.clone();
t_56 = k_std_set_insert_7629e770_u(t_54, t_55, t_27);
t_26 = Tstd_Tuple2_6ad711f0 { f_0: x_53, f_1: t_56 };
t_28 = (t_28).wrapping_add(1u64);
}
x_57 = t_26;
x_58 = x_57.f_0.clone();
t_59 = k_strata_kernel_limits_MAX_AGGREGATES_PER__65799278(0u8);
t_60 = __nm_bofu((((x_7.len() as u64)) as u128));
t_61 = __nm_blt(t_59, t_60);
if (t_61) != 0 {
t_62 = __nm_cat(&*(Arc::<str>::from("limit: ")), &*(x_23.clone()));
t_63 = __nm_cat(&*(t_62), &*(Arc::<str>::from(" declares ")));
t_64 = __nm_bofu((((x_7.len() as u64)) as u128));
t_65 = __nm_bdec(t_64);
t_66 = __nm_cat(&*(t_63), &*(t_65));
t_67 = __nm_cat(&*(t_66), &*(Arc::<str>::from(" aggregates, more than the maximum of ")));
t_68 = k_strata_kernel_limits_MAX_AGGREGATES_PER__65799278(0u8);
t_69 = __nm_bdec(t_68);
t_70 = __nm_cat(&*(t_67), &*(t_69));
r_71 = { let mut __t = x_58; let __v = t_70; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_71 = x_58;
}
x_72 = r_71;
t_73 = k_std_set_empty_2988aa5d();
t_74 = Tstd_Tuple2_ed404424 { f_0: t_73, f_1: x_72 };
t_75 = t_74;
t_77 = 0u64;
t_78 = (x_7.len() as u64);
'l_L_79: loop {
__nm_tick("strata.kernel.aggregates.problems");
if ((((t_77) >= (t_78)) as u8)) != 0 {
break 'l_L_79;
} else {
}
t_76 = x_7[__nm_ix(t_77)].clone();
t_80 = __nm_cat(&*(x_23.clone()), &*(Arc::<str>::from(".")));
t_81 = t_76.f_0.clone();
t_82 = t_81.f_0.clone();
x_83 = __nm_cat(&*(t_80), &*(t_82));
t_84 = { (Arc::new(move |_a0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering> { k_strata_types_AggregateId_cmp_639224e4(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>>) };
t_85 = t_75.f_0.clone();
t_86 = t_76.f_0.clone();
x_87 = k_std_set_has_1d897544_u(t_84, t_85, t_86);
if (x_87) != 0 {
t_88 = t_75.f_1.clone();
t_89 = __nm_cat(&*(x_83.clone()), &*(Arc::<str>::from(": aggregate declared twice")));
r_90 = { let mut __t = t_88; let __v = t_89; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_90 = t_75.f_1.clone();
}
x_91 = r_90;
t_92 = { (Arc::new(move |_a0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering> { k_strata_types_AggregateId_cmp_639224e4(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>>) };
t_93 = t_75.f_0.clone();
t_94 = t_76.f_0.clone();
x_95 = k_std_set_insert_5be38d10_u(t_92, t_93, t_94);
t_96 = t_76.f_7.clone();
t_97 = (((t_96) == (0u32)) as u8);
t_98 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_99 = t_76.f_7.clone();
t_100 = (((t_98) < (t_99)) as u8);
t_101 = ((t_97) | (t_100));
if (t_101) != 0 {
t_102 = __nm_cat(&*(Arc::<str>::from("limit: ")), &*(x_83.clone()));
t_103 = __nm_cat(&*(t_102), &*(Arc::<str>::from(": a scan bound of ")));
t_104 = t_76.f_7.clone();
t_105 = __nm_bofu(((t_104) as u128));
t_106 = __nm_bdec(t_105);
t_107 = __nm_cat(&*(t_103), &*(t_106));
t_108 = __nm_cat(&*(t_107), &*(Arc::<str>::from(" is outside 1 to ")));
t_109 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_110 = __nm_bofu(((t_109) as u128));
t_111 = __nm_bdec(t_110);
t_112 = __nm_cat(&*(t_108), &*(t_111));
r_113 = { let mut __t = x_91; let __v = t_112; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_113 = x_91;
}
x_114 = r_113;
t_115 = t_76.f_1.clone();
{ let __nm_s = t_115;
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
t_116 = t_76.f_2.clone();
{ let __nm_s = t_116;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_121 = x_114;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_117 = __f0.clone();
t_118 = __nm_cat(&*(x_83.clone()), &*(Arc::<str>::from(": a count names no field, not ")));
t_119 = v_117.f_0.clone();
t_120 = __nm_cat(&*(t_118), &*(t_119));
r_121 = { let mut __t = x_114; let __v = t_120; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_163 = r_121;
}
__nm_Tstrata_types_AggregateKind::C1 => {
t_122 = t_76.f_2.clone();
{ let __nm_s = t_122;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_123 = __nm_cat(&*(x_83.clone()), &*(Arc::<str>::from(": a sum names a field")));
r_134 = { let mut __t = x_114; let __v = t_123; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_124 = __f0.clone();
t_133 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_125(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_134 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_114, x_83.clone(), x_8.clone(), v_20.clone(), Arc::<str>::from("sum field"), v_124, t_133);
}
_ => {
__nm_trap();
}
}
}
r_163 = r_134;
}
__nm_Tstrata_types_AggregateKind::C2 => {
t_135 = t_76.f_2.clone();
{ let __nm_s = t_135;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_136 = __nm_cat(&*(x_83.clone()), &*(Arc::<str>::from(": a average names a field")));
r_147 = { let mut __t = x_114; let __v = t_136; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_137 = __f0.clone();
t_146 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_138(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_147 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_114, x_83.clone(), x_8.clone(), v_20.clone(), Arc::<str>::from("sum field"), v_137, t_146);
}
_ => {
__nm_trap();
}
}
}
r_163 = r_147;
}
__nm_Tstrata_types_AggregateKind::C3 => {
t_148 = t_76.f_2.clone();
{ let __nm_s = t_148;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_149 = __nm_cat(&*(x_83.clone()), &*(Arc::<str>::from(": a minimum names a field")));
r_152 = { let mut __t = x_114; let __v = t_149; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_150 = __f0.clone();
t_151 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_orderable_bbc8a36a(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_152 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_114, x_83.clone(), x_8.clone(), v_20.clone(), Arc::<str>::from("field"), v_150, t_151);
}
_ => {
__nm_trap();
}
}
}
r_163 = r_152;
}
__nm_Tstrata_types_AggregateKind::C4 => {
t_153 = t_76.f_2.clone();
{ let __nm_s = t_153;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_154 = __nm_cat(&*(x_83.clone()), &*(Arc::<str>::from(": a maximum names a field")));
r_157 = { let mut __t = x_114; let __v = t_154; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_155 = __f0.clone();
t_156 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_orderable_bbc8a36a(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_157 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_114, x_83.clone(), x_8.clone(), v_20.clone(), Arc::<str>::from("field"), v_155, t_156);
}
_ => {
__nm_trap();
}
}
}
r_163 = r_157;
}
__nm_Tstrata_types_AggregateKind::C5 => {
t_158 = t_76.f_2.clone();
{ let __nm_s = t_158;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_159 = __nm_cat(&*(x_83.clone()), &*(Arc::<str>::from(": a top names a field")));
r_162 = { let mut __t = x_114; let __v = t_159; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_160 = __f0.clone();
t_161 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_orderable_bbc8a36a(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_162 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_114, x_83.clone(), x_8.clone(), v_20.clone(), Arc::<str>::from("field"), v_160, t_161);
}
_ => {
__nm_trap();
}
}
}
r_163 = r_162;
}
_ => {
__nm_trap();
}
}
}
x_164 = r_163;
t_165 = t_76.f_3.clone();
{ let __nm_s = t_165;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_166 = t_76.f_8.clone();
{ let __nm_s = t_166;
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
r_169 = x_164;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_167 = __f0.clone();
t_168 = __nm_cat(&*(x_83.clone()), &*(Arc::<str>::from(": a time bucket needs a group field")));
r_169 = { let mut __t = x_164; let __v = t_168; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_196 = r_169;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_170 = __f0.clone();
t_171 = k_strata_kernel_aggregates_roll_up_02d74ad1(t_76.clone());
if (t_171) != 0 {
r_195 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_172(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
} else {
t_183 = t_76.f_8.clone();
{ let __nm_s = t_183;
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
r_185 = 0u8;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_184 = __f0.clone();
r_185 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_185) != 0 {
r_194 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_186(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
} else {
r_194 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_groupable_a46a7dc0(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
}
r_195 = r_194;
}
r_196 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_164, x_83.clone(), x_8.clone(), v_20.clone(), Arc::<str>::from("group field"), v_170, r_195);
}
_ => {
__nm_trap();
}
}
}
x_197 = r_196;
t_198 = t_76.f_9.clone();
{ let __nm_s = t_198;
match &*__nm_s.v {
__nm_Tstd_Option_2ff8609c::C0 => {
r_236 = x_197;
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_199 = __f0.clone();
t_200 = t_76.f_1.clone();
{ let __nm_s = t_200;
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
r_201 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C1 => {
r_201 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C2 => {
r_201 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C3 => {
r_201 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C4 => {
r_201 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C5 => {
r_201 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_201) != 0 {
t_202 = __nm_cat(&*(x_83.clone()), &*(Arc::<str>::from(": a top list is not maintained")));
r_203 = { let mut __t = x_197; let __v = t_202; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_203 = x_197;
}
x_204 = r_203;
t_205 = v_199.f_0.clone();
t_206 = k_std_set_size_906a4d9b(t_205);
t_207 = Big::S(0i64);
t_208 = __nm_beq(t_206, t_207);
if (t_208) != 0 {
t_209 = __nm_cat(&*(x_83.clone()), &*(Arc::<str>::from(": a maintained summary names its audience")));
r_210 = { let mut __t = x_204; let __v = t_209; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_210 = x_204;
}
x_211 = r_210;
x_212 = x_211;
t_213 = v_199.f_1.clone();
{ let __nm_s = t_213;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_235 = x_212;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_214 = __f0.clone();
t_215 = (((v_214) == (0u32)) as u8);
t_216 = k_strata_kernel_limits_MAX_SUMMARY_FAN_OUT_392c7181(0u8);
t_217 = (((t_216) < (v_214)) as u8);
t_218 = ((t_215) | (t_217));
if (t_218) != 0 {
t_219 = __nm_cat(&*(Arc::<str>::from("limit: ")), &*(x_83.clone()));
t_220 = __nm_cat(&*(t_219), &*(Arc::<str>::from(": a fan-out cap of ")));
t_221 = __nm_bofu(((v_214) as u128));
t_222 = __nm_bdec(t_221);
t_223 = __nm_cat(&*(t_220), &*(t_222));
t_224 = __nm_cat(&*(t_223), &*(Arc::<str>::from(" is outside 1 to ")));
t_225 = k_strata_kernel_limits_MAX_SUMMARY_FAN_OUT_392c7181(0u8);
t_226 = __nm_bofu(((t_225) as u128));
t_227 = __nm_bdec(t_226);
t_228 = __nm_cat(&*(t_224), &*(t_227));
r_234 = { let mut __t = x_212; let __v = t_228; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
t_229 = t_76.f_4.clone();
{ let __nm_s = t_229;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_231 = 0u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_230 = __f0.clone();
r_231 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_231) != 0 {
t_232 = __nm_cat(&*(x_83.clone()), &*(Arc::<str>::from(": a roll-up groups by its list of references alone")));
r_233 = { let mut __t = x_212; let __v = t_232; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_233 = x_212;
}
r_234 = r_233;
}
r_235 = r_234;
}
_ => {
__nm_trap();
}
}
}
r_236 = r_235;
}
_ => {
__nm_trap();
}
}
}
x_237 = r_236;
t_238 = k_strata_kernel_aggregates_roll_up_02d74ad1(t_76.clone());
t_239 = t_76.f_8.clone();
{ let __nm_s = t_239;
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
r_241 = 0u8;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_240 = __f0.clone();
r_241 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_242 = ((t_238) & (r_241));
if (t_242) != 0 {
t_243 = __nm_cat(&*(x_83.clone()), &*(Arc::<str>::from(": a roll-up has no time bucket")));
r_244 = { let mut __t = x_237; let __v = t_243; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_244 = x_237;
}
x_245 = r_244;
t_246 = t_76.f_4.clone();
{ let __nm_s = t_246;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_259 = x_245;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_247 = __f0.clone();
t_248 = t_76.f_3.clone();
{ let __nm_s = t_248;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_249 = __nm_cat(&*(x_83.clone()), &*(Arc::<str>::from(": a second group field needs a first one")));
r_256 = { let mut __t = x_245; let __v = t_249; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_250 = __f0.clone();
t_251 = k_strata_types_FieldId_eq_929a38f5_u(v_250, v_247.clone());
if (t_251) != 0 {
t_252 = __nm_cat(&*(x_83.clone()), &*(Arc::<str>::from(": the group fields are both ")));
t_253 = v_247.f_0.clone();
t_254 = __nm_cat(&*(t_252), &*(t_253));
r_255 = { let mut __t = x_245; let __v = t_254; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_255 = x_245;
}
r_256 = r_255;
}
_ => {
__nm_trap();
}
}
}
x_257 = r_256;
t_258 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_groupable_a46a7dc0(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_259 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_257, x_83.clone(), x_8.clone(), v_20.clone(), Arc::<str>::from("group field"), v_247, t_258);
}
_ => {
__nm_trap();
}
}
}
x_260 = r_259;
t_261 = t_76.f_1.clone();
{ let __nm_s = t_261;
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
t_262 = t_76.f_5.clone();
{ let __nm_s = t_262;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_268 = x_260;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_263 = __f0.clone();
t_264 = __nm_cat(&*(x_83), &*(Arc::<str>::from(": only a top list states a length, not ")));
t_265 = __nm_bofu(((v_263) as u128));
t_266 = __nm_bdec(t_265);
t_267 = __nm_cat(&*(t_264), &*(t_266));
r_268 = { let mut __t = x_260; let __v = t_267; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_325 = r_268;
}
__nm_Tstrata_types_AggregateKind::C1 => {
t_269 = t_76.f_5.clone();
{ let __nm_s = t_269;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_275 = x_260;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_270 = __f0.clone();
t_271 = __nm_cat(&*(x_83), &*(Arc::<str>::from(": only a top list states a length, not ")));
t_272 = __nm_bofu(((v_270) as u128));
t_273 = __nm_bdec(t_272);
t_274 = __nm_cat(&*(t_271), &*(t_273));
r_275 = { let mut __t = x_260; let __v = t_274; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_325 = r_275;
}
__nm_Tstrata_types_AggregateKind::C2 => {
t_276 = t_76.f_5.clone();
{ let __nm_s = t_276;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_282 = x_260;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_277 = __f0.clone();
t_278 = __nm_cat(&*(x_83), &*(Arc::<str>::from(": only a top list states a length, not ")));
t_279 = __nm_bofu(((v_277) as u128));
t_280 = __nm_bdec(t_279);
t_281 = __nm_cat(&*(t_278), &*(t_280));
r_282 = { let mut __t = x_260; let __v = t_281; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_325 = r_282;
}
__nm_Tstrata_types_AggregateKind::C3 => {
t_283 = t_76.f_5.clone();
{ let __nm_s = t_283;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_289 = x_260;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_284 = __f0.clone();
t_285 = __nm_cat(&*(x_83), &*(Arc::<str>::from(": only a top list states a length, not ")));
t_286 = __nm_bofu(((v_284) as u128));
t_287 = __nm_bdec(t_286);
t_288 = __nm_cat(&*(t_285), &*(t_287));
r_289 = { let mut __t = x_260; let __v = t_288; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_325 = r_289;
}
__nm_Tstrata_types_AggregateKind::C4 => {
t_290 = t_76.f_5.clone();
{ let __nm_s = t_290;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_296 = x_260;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_291 = __f0.clone();
t_292 = __nm_cat(&*(x_83), &*(Arc::<str>::from(": only a top list states a length, not ")));
t_293 = __nm_bofu(((v_291) as u128));
t_294 = __nm_bdec(t_293);
t_295 = __nm_cat(&*(t_292), &*(t_294));
r_296 = { let mut __t = x_260; let __v = t_295; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_325 = r_296;
}
__nm_Tstrata_types_AggregateKind::C5 => {
t_297 = t_76.f_5.clone();
{ let __nm_s = t_297;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
t_298 = __nm_cat(&*(x_83), &*(Arc::<str>::from(": a top list is of 1 to ")));
t_299 = k_strata_kernel_limits_MAX_TOP_LEN_70abd6e7(0u8);
t_300 = __nm_bofu(((t_299) as u128));
t_301 = __nm_bdec(t_300);
t_302 = __nm_cat(&*(t_298), &*(t_301));
t_303 = __nm_cat(&*(t_302), &*(Arc::<str>::from(" records, not ")));
t_304 = { (Arc::new(move |_a0: u32| -> Arc<str> { k_strata_kernel_debug_u32_b59a57a5(_a0) }) as Arc<dyn Fn(u32) -> Arc<str>>) };
t_305 = t_76.f_5.clone();
t_306 = k_strata_kernel_debug_option_20a64c27_u(t_304, t_305);
t_307 = __nm_cat(&*(t_303), &*(t_306));
r_324 = { let mut __t = x_260; let __v = t_307; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_308 = __f0.clone();
t_309 = (((1u32) <= (v_308)) as u8);
t_310 = k_strata_kernel_limits_MAX_TOP_LEN_70abd6e7(0u8);
t_311 = (((v_308) <= (t_310)) as u8);
t_312 = ((t_309) & (t_311));
if (t_312) != 0 {
r_323 = x_260;
} else {
t_313 = __nm_cat(&*(x_83), &*(Arc::<str>::from(": a top list is of 1 to ")));
t_314 = k_strata_kernel_limits_MAX_TOP_LEN_70abd6e7(0u8);
t_315 = __nm_bofu(((t_314) as u128));
t_316 = __nm_bdec(t_315);
t_317 = __nm_cat(&*(t_313), &*(t_316));
t_318 = __nm_cat(&*(t_317), &*(Arc::<str>::from(" records, not ")));
t_319 = { (Arc::new(move |_a0: u32| -> Arc<str> { k_strata_kernel_debug_u32_b59a57a5(_a0) }) as Arc<dyn Fn(u32) -> Arc<str>>) };
t_320 = t_76.f_5.clone();
t_321 = k_strata_kernel_debug_option_20a64c27_u(t_319, t_320);
t_322 = __nm_cat(&*(t_318), &*(t_321));
r_323 = { let mut __t = x_260; let __v = t_322; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
r_324 = r_323;
}
_ => {
__nm_trap();
}
}
}
r_325 = r_324;
}
_ => {
__nm_trap();
}
}
}
x_326 = r_325;
t_75 = Tstd_Tuple2_ed404424 { f_0: x_95, f_1: x_326 };
t_77 = (t_77).wrapping_add(1u64);
}
x_327 = t_75;
r_328 = x_327.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
r_329 = r_328;
}
t_2 = r_329;
t_4 = (t_4).wrapping_add(1u64);
}
x_330 = t_2;
t_331 = a0.f_9.clone();
t_332 = k_std_map_values_24f5f66b(t_331);
t_333 = x_330;
t_335 = 0u64;
t_336 = (t_332.len() as u64);
'l_L_337: loop {
__nm_tick("strata.kernel.aggregates.problems");
if ((((t_335) >= (t_336)) as u8)) != 0 {
break 'l_L_337;
} else {
}
t_334 = t_332[__nm_ix(t_335)].clone();
t_338 = t_334.f_3.clone();
t_339 = k_std_map_entries_c42aab45(t_338);
t_340 = t_333;
t_342 = 0u64;
t_343 = (t_339.len() as u64);
'l_L_344: loop {
__nm_tick("strata.kernel.aggregates.problems");
if ((((t_342) >= (t_343)) as u8)) != 0 {
break 'l_L_344;
} else {
}
t_341 = t_339[__nm_ix(t_342)].clone();
t_345 = t_341.f_1.clone();
t_346 = t_345.f_5.clone();
{ let __nm_s = t_346;
match &*__nm_s.v {
__nm_Tstd_Option_b8b0810d::C0 => {
r_395 = t_340;
}
__nm_Tstd_Option_b8b0810d::C1(__f0) => {
v_347 = __f0.clone();
t_348 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_349 = a0.f_8.clone();
t_350 = t_345.f_0.clone();
t_351 = k_std_map_get_44a7418e_u(t_348, t_349, t_350);
{ let __nm_s = t_351;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_393 = t_340;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_352 = __f0.clone();
t_356 = { let __c0 = v_347.clone(); (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_353(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>) };
t_357 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_352.clone());
t_358 = k_std_array_any_bec6bf04_u(t_356, t_357);
if (t_358) != 0 {
r_372 = t_340;
} else {
t_359 = t_334.f_0.clone();
t_360 = t_359.f_0.clone();
t_361 = __nm_cat(&*(Arc::<str>::from("view ")), &*(t_360));
t_362 = __nm_cat(&*(t_361), &*(Arc::<str>::from(".")));
t_363 = t_341.f_0.clone();
t_364 = __nm_cat(&*(t_362), &*(t_363));
t_365 = __nm_cat(&*(t_364), &*(Arc::<str>::from(": query ")));
t_366 = v_352.f_0.clone();
t_367 = t_366.f_0.clone();
t_368 = __nm_cat(&*(t_365), &*(t_367));
t_369 = __nm_cat(&*(t_368), &*(Arc::<str>::from(" declares no aggregate ")));
t_370 = v_347.f_0.clone();
t_371 = __nm_cat(&*(t_369), &*(t_370));
r_372 = { let mut __t = t_340; let __v = t_371; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
x_373 = r_372;
t_374 = Big::S(0i64);
t_375 = t_345.f_2.clone();
t_376 = __nm_bofu((((t_375.len() as u64)) as u128));
t_377 = __nm_blt(t_374, t_376);
t_378 = Big::S(0i64);
t_379 = t_345.f_3.clone();
t_380 = __nm_bofu((((t_379.len() as u64)) as u128));
t_381 = __nm_blt(t_378, t_380);
t_382 = t_345.f_4.clone();
t_383 = ((t_381) | (t_382));
t_384 = ((t_377) | (t_383));
if (t_384) != 0 {
t_385 = t_334.f_0.clone();
t_386 = t_385.f_0.clone();
t_387 = __nm_cat(&*(Arc::<str>::from("view ")), &*(t_386));
t_388 = __nm_cat(&*(t_387), &*(Arc::<str>::from(".")));
t_389 = t_341.f_0.clone();
t_390 = __nm_cat(&*(t_388), &*(t_389));
t_391 = __nm_cat(&*(t_390), &*(Arc::<str>::from(": a section that names an aggregate delivers no rows, so it includes and renders no field and is not single")));
r_392 = { let mut __t = x_373; let __v = t_391; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_392 = x_373;
}
r_393 = r_392;
}
_ => {
__nm_trap();
}
}
}
x_394 = r_393;
r_395 = x_394;
}
_ => {
__nm_trap();
}
}
}
t_340 = r_395;
t_342 = (t_342).wrapping_add(1u64);
}
t_333 = t_340;
t_335 = (t_335).wrapping_add(1u64);
}
x_396 = t_333;
return x_396;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_125(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_127: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_128: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_129: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_130: u64 = 0u64;
let mut v_131: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_132: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_132 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_132 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_132 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_132 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_126 = __f0.clone();
v_127 = __f1.clone();
r_132 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_128 = __f0.clone();
r_132 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_129 = __f0.clone();
v_130 = __f1.clone();
v_131 = __f2.clone();
r_132 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_132 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_132;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_138(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_139: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_140: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_141: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_142: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_143: u64 = 0u64;
let mut v_144: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_145: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_145 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_145 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_145 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_145 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_139 = __f0.clone();
v_140 = __f1.clone();
r_145 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_141 = __f0.clone();
r_145 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_142 = __f0.clone();
v_143 = __f1.clone();
v_144 = __f2.clone();
r_145 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_145 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_145;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_172(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_173: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_174: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_175: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_176: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_177: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut r_178: u8 = 0u8;
let mut v_179: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_180: u64 = 0u64;
let mut v_181: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_182: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_182 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_182 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_182 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_182 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_173 = __f0.clone();
v_174 = __f1.clone();
r_182 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_175 = __f0.clone();
t_176 = k_strata_kernel_types_FieldType_ref_target_01044950(v_175);
{ let __nm_s = t_176;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_178 = 0u8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_177 = __f0.clone();
r_178 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_182 = r_178;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_179 = __f0.clone();
v_180 = __f1.clone();
v_181 = __f2.clone();
r_182 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_182 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_182;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_186(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_187: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_188: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_189: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_190: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_191: u64 = 0u64;
let mut v_192: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_193: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_193 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_193 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_193 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_193 = 1u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_187 = __f0.clone();
v_188 = __f1.clone();
r_193 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_189 = __f0.clone();
r_193 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_190 = __f0.clone();
v_191 = __f1.clone();
v_192 = __f2.clone();
r_193 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_193 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_193;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_353(mut cp_355: Tstrata_types_AggregateId, mut a0: Tstrata_types_AggregateDef) -> u8 {
let mut t_354: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
t_354 = a0.f_0.clone();
return k_strata_types_AggregateId_eq_ff20ac64_u(t_354, cp_355);
}

pub fn k_strata_kernel_aggregates_refusal_864b78ef_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<str>, mut a2: Arc<str>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u(a0, a2.clone());
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(a1, a2);
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.aggregates.refusal", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_0, t_3);
}

pub fn k_strata_kernel_aggregates_roll_up_02d74ad1(mut a0: Tstrata_types_AggregateDef) -> u8 {
let mut t_0: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut v_1: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_2: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_3: u32 = 0u32;
let mut r_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
t_0 = a0.f_9.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_2ff8609c::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_1.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_4 = 0u8;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_3 = __f0.clone();
r_4 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_5 = r_4;
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstd_Tuple4_4e479f68, mut a4: u8, mut a5: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_2: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut x_3: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_10: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: u8 = 0u8;
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut r_22: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_24: Tstd_Option_4754939d = Tstd_Option_4754939d::__nm_zero();
let mut v_25: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut r_26: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut x_27: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: u8 = 0u8;
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut r_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: u8 = 0u8;
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut r_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_53: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_54: Tstrata_types_ArgSource = Tstrata_types_ArgSource::__nm_zero();
let mut v_55: Arc<str> = Arc::<str>::from("");
let mut v_56: Arc<str> = Arc::<str>::from("");
let mut v_57: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_58: Arc<str> = Arc::<str>::from("");
let mut v_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut v_64: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_65: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_66: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_67: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_68: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_69: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_70: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_71: u64 = 0u64;
let mut t_72: u64 = 0u64;
let mut t_74: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_75: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_76: u8 = 0u8;
let mut r_77: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_78: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_79: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut x_80: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut v_89: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_90: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_91: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_92: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_93: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_95: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_96: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_97: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_98: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_99: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_100: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_101: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_102: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_103: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_104: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_105: u8 = 0u8;
let mut r_106: u8 = 0u8;
let mut r_107: u8 = 0u8;
let mut r_108: u8 = 0u8;
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut r_116: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_117: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_118: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut r_119: u8 = 0u8;
let mut t_120: u8 = 0u8;
let mut t_121: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_122: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_123: u8 = 0u8;
let mut t_124: u8 = 0u8;
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut r_126: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_127: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_128: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_129: u8 = 0u8;
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut r_131: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_132: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_133: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_134: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_135: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_1 = a0.f_8.clone();
t_2 = a3.f_0.clone();
x_3 = k_std_map_get_44a7418e_u(t_0, t_1, t_2);
{ let __nm_s = x_3;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
t_4 = __nm_cat(&*(Arc::<str>::from("")), &*(a1));
t_5 = __nm_cat(&*(t_4), &*(Arc::<str>::from(": unknown query ")));
t_6 = a3.f_0.clone();
t_7 = t_6.f_0.clone();
t_8 = __nm_cat(&*(t_5), &*(t_7));
r_135 = { let mut __t = a5; let __v = t_8; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_9 = __f0.clone();
x_10 = v_9.f_3.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = a3.f_2.clone();
t_13 = k_std_set_has_d3ea80de_u(t_11, x_10.clone(), t_12);
if (t_13) != 0 {
r_22 = a5;
} else {
t_14 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(": query ")));
t_15 = a3.f_0.clone();
t_16 = t_15.f_0.clone();
t_17 = __nm_cat(&*(t_14), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(" has no list parameter ")));
t_19 = a3.f_2.clone();
t_20 = __nm_cat(&*(t_18), &*(t_19));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(" for the rows")));
r_22 = { let mut __t = a5; let __v = t_21; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
x_23 = r_22;
t_24 = a3.f_3.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_4754939d::C0 => {
r_26 = Arc::new(Vec::<Tstd_Tuple2_ee79482c>::new());
}
__nm_Tstd_Option_4754939d::C1(__f0) => {
v_25 = __f0.clone();
r_26 = k_std_map_entries_1d1ceaac(v_25);
}
_ => {
__nm_trap();
}
}
}
x_27 = r_26;
t_28 = x_23;
t_30 = 0u64;
t_31 = (x_27.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.aggregates.row_lookup_problems");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = x_27[__nm_ix(t_30)].clone();
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_34 = t_29.f_0.clone();
t_35 = k_std_set_has_d3ea80de_u(t_33, x_10.clone(), t_34);
if (t_35) != 0 {
r_43 = t_28;
} else {
t_36 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(": query ")));
t_37 = a3.f_0.clone();
t_38 = t_37.f_0.clone();
t_39 = __nm_cat(&*(t_36), &*(t_38));
t_40 = __nm_cat(&*(t_39), &*(Arc::<str>::from(" has no parameter ")));
t_41 = t_29.f_0.clone();
t_42 = __nm_cat(&*(t_40), &*(t_41));
r_43 = { let mut __t = t_28; let __v = t_42; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
x_44 = r_43;
t_45 = t_29.f_0.clone();
t_46 = a3.f_2.clone();
t_47 = __nm_seq(&*(t_45), &*(t_46));
if (t_47) != 0 {
t_48 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(": ")));
t_49 = a3.f_2.clone();
t_50 = __nm_cat(&*(t_48), &*(t_49));
t_51 = __nm_cat(&*(t_50), &*(Arc::<str>::from(" is given the rows, not an argument")));
r_52 = { let mut __t = x_44; let __v = t_51; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
} else {
r_52 = x_44;
}
x_53 = r_52;
t_54 = t_29.f_1.clone();
{ let __nm_s = t_54;
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_55 = __f0.clone();
r_65 = x_53;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_56 = __f0.clone();
r_65 = x_53;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_57 = __f0.clone();
r_65 = x_53;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
t_60 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(": ")));
t_61 = t_29.f_0.clone();
t_62 = __nm_cat(&*(t_60), &*(t_61));
t_63 = __nm_cat(&*(t_62), &*(Arc::<str>::from(" reads a section, which a row lookup does not")));
r_65 = { let mut __t = x_53; let __v = t_63; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_64 = __f0.clone();
r_65 = x_53;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_65 = x_53;
}
_ => {
__nm_trap();
}
}
}
t_28 = r_65;
t_30 = (t_30).wrapping_add(1u64);
}
x_66 = t_28;
t_67 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_9.clone());
t_68 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
t_69 = t_68;
t_71 = 0u64;
t_72 = (t_67.len() as u64);
'l_L_73: loop {
__nm_tick("strata.kernel.aggregates.row_lookup_problems");
if ((((t_71) >= (t_72)) as u8)) != 0 {
break 'l_L_73;
} else {
}
t_70 = t_67[__nm_ix(t_71)].clone();
{ let __nm_s = t_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_74 = t_70.f_0.clone();
t_75 = a3.f_1.clone();
t_76 = k_strata_types_AggregateId_eq_ff20ac64_u(t_74, t_75);
if (t_76) != 0 {
r_77 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_70)) };
} else {
r_77 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}
r_79 = r_77;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_78 = __f0.clone();
r_79 = t_69;
}
_ => {
__nm_trap();
}
}
}
t_69 = r_79;
t_71 = (t_71).wrapping_add(1u64);
}
x_80 = t_69;
{ let __nm_s = x_80;
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_81 = __nm_cat(&*(a1), &*(Arc::<str>::from(": query ")));
t_82 = a3.f_0.clone();
t_83 = t_82.f_0.clone();
t_84 = __nm_cat(&*(t_81), &*(t_83));
t_85 = __nm_cat(&*(t_84), &*(Arc::<str>::from(" declares no aggregate ")));
t_86 = a3.f_1.clone();
t_87 = t_86.f_0.clone();
t_88 = __nm_cat(&*(t_85), &*(t_87));
r_134 = { let mut __t = x_66; let __v = t_88; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_89 = __f0.clone();
t_90 = v_89.f_3.clone();
{ let __nm_s = t_90;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_108 = 0u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_91 = __f0.clone();
t_92 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_93 = a0.f_1.clone();
t_94 = v_9.f_1.clone();
t_95 = k_std_map_get_72d7be2b_u(t_92, t_93, t_94);
{ let __nm_s = t_95;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_107 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_96 = __f0.clone();
t_97 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_98 = v_96.f_2.clone();
t_99 = k_std_map_get_57f6cd71_u(t_97, t_98, v_91);
{ let __nm_s = t_99;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_106 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_100 = __f0.clone();
t_101 = v_100.f_2.clone();
t_102 = k_strata_kernel_types_FieldType_ref_target_01044950(t_101);
{ let __nm_s = t_102;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_105 = 0u8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_103 = __f0.clone();
t_104 = v_103.f_0.clone();
r_105 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_104, a2.clone());
}
_ => {
__nm_trap();
}
}
}
r_106 = r_105;
}
_ => {
__nm_trap();
}
}
}
r_107 = r_106;
}
_ => {
__nm_trap();
}
}
}
r_108 = r_107;
}
_ => {
__nm_trap();
}
}
}
if (r_108) != 0 {
r_116 = x_66;
} else {
t_109 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(": aggregate ")));
t_110 = a3.f_1.clone();
t_111 = t_110.f_0.clone();
t_112 = __nm_cat(&*(t_109), &*(t_111));
t_113 = __nm_cat(&*(t_112), &*(Arc::<str>::from(" must group by a reference field to ")));
t_114 = a2.f_0.clone();
t_115 = __nm_cat(&*(t_113), &*(t_114));
r_116 = { let mut __t = x_66; let __v = t_115; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
x_117 = r_116;
if (a4) != 0 {
t_118 = v_89.f_1.clone();
{ let __nm_s = t_118;
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
r_119 = 1u8;
}
__nm_Tstrata_types_AggregateKind::C1 => {
r_119 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C2 => {
r_119 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C3 => {
r_119 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C4 => {
r_119 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C5 => {
r_119 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_120 = ((r_119) ^ (1u8));
t_121 = v_89.f_4.clone();
{ let __nm_s = t_121;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_123 = 0u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_122 = __f0.clone();
r_123 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_124 = ((t_120) | (r_123));
if (t_124) != 0 {
t_125 = __nm_cat(&*(a1), &*(Arc::<str>::from(": a mark is a count grouped by the row reference alone")));
r_126 = { let mut __t = x_117; let __v = t_125; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
} else {
r_126 = x_117;
}
r_132 = r_126;
} else {
t_127 = v_89.f_4.clone();
{ let __nm_s = t_127;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_129 = 1u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_128 = __f0.clone();
r_129 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_129) != 0 {
t_130 = __nm_cat(&*(a1), &*(Arc::<str>::from(": a join groups by the row reference and a second field")));
r_131 = { let mut __t = x_117; let __v = t_130; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
} else {
r_131 = x_117;
}
r_132 = r_131;
}
x_133 = r_132;
r_134 = x_133;
}
_ => {
__nm_trap();
}
}
}
r_135 = r_134;
}
_ => {
__nm_trap();
}
}
}
return r_135;
}

