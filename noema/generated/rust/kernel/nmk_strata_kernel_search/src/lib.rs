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
use nmk_strata_kernel_blocks::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_json_str::*;
use nmk_strata_kernel_json_types_1::*;
use nmk_strata_kernel_limits::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_b2fc6127 {
C0,
C1(Tstrata_kernel_search_SearchCursor),
}
#[derive(Clone)]
pub struct Tstd_Option_b2fc6127 { pub v: Arc<__nm_Tstd_Option_b2fc6127> }

impl Tstd_Option_b2fc6127 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_b2fc6127 { v: Arc::new(__nm_Tstd_Option_b2fc6127::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_search_SearchCursor {
pub f_0: Tstrata_types_ObjectTypeId,
pub f_1: Tstrata_types_RecordId,
}

impl Tstrata_kernel_search_SearchCursor {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_search_SearchCursor { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_RecordId { f_0: 0u64 } } }
}

pub fn k_strata_kernel_search_MAX_FIELD_TOKENS_de208c29(mut a0: u8) -> Big {
return Big::S(1000i64);
}

pub fn k_strata_kernel_search_MAX_SEARCHABLE_FIEL_83e32d6a(mut a0: u8) -> Big {
return Big::S(20i64);
}

pub fn k_strata_kernel_search_MAX_TOKEN_CHARS_e6288f4a(mut a0: u8) -> Big {
return Big::S(64i64);
}

pub fn k_strata_kernel_search_SearchCursor_decode_2dea1a6f(mut a0: Arc<String>) -> Tstd_Option_b2fc6127 {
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
let mut t_24: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u32 = 0u32;
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut x_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut t_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_46: u64 = 0u64;
let mut t_47: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_48: Tstrata_kernel_search_SearchCursor = Tstrata_kernel_search_SearchCursor::__nm_zero();
let mut r_49: Tstd_Option_b2fc6127 = Tstd_Option_b2fc6127::__nm_zero();
let mut r_50: Tstd_Option_b2fc6127 = Tstd_Option_b2fc6127::__nm_zero();
let mut r_51: Tstd_Option_b2fc6127 = Tstd_Option_b2fc6127::__nm_zero();
let mut r_52: Tstd_Option_b2fc6127 = Tstd_Option_b2fc6127::__nm_zero();
t_0 = k_strata_kernel_search_SearchCursor_decode_2dea1a6f_kfa438f6c();
x_1 = k_std_str_find_f01bda8b_u(a0.clone(), t_0);
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_1.clone(), t_2);
if (t_3) != 0 {
r_52 = k_strata_kernel_search_SearchCursor_decode_2dea1a6f_k14bae13f();
} else {
t_4 = Big::S(0i64);
t_5 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(x_1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_5.clone(), t_4.clone()), x_1.clone())))))))) != 0 {
__nm_fail("strata.kernel.search.SearchCursor.decode", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_6 = (((__nm_btos(t_4.clone())) as u64)).wrapping_add(((__nm_btos(x_1.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_4.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_6)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.search.SearchCursor.decode", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_7 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_4)) as u64), ((__nm_btos(x_1.clone())) as u64));
t_8 = Big::S(1i64);
t_9 = __nm_badd(x_1.clone(), t_8);
t_10 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_11 = __nm_bsub(t_10, x_1);
t_12 = Big::S(1i64);
t_13 = __nm_bsub(t_11, t_12);
t_14 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), t_9.clone())) | (__nm_blt(__nm_bsub(t_14.clone(), t_9.clone()), t_13.clone())))))))) != 0 {
__nm_fail("strata.kernel.search.SearchCursor.decode", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_15 = (((__nm_btos(t_9.clone())) as u64)).wrapping_add(((__nm_btos(t_13.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_9.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_15)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.search.SearchCursor.decode", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_16 = __nm_sslice(&*{a0}, ((__nm_btos(t_9)) as u64), ((__nm_btos(t_13)) as u64));
t_17 = __nm_bofu(((__nm_sblen(&*{x_7.clone()})) as u128));
t_18 = Big::S(0i64);
t_19 = __nm_beq(t_17, t_18);
t_20 = Big::S(20i64);
t_21 = __nm_bofu(((__nm_sblen(&*{x_7.clone()})) as u128));
t_22 = __nm_blt(t_20, t_21);
t_24 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_search_SearchCursor_decode_2dea1a6f_l_23(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_25 = k_std_str_all_chars_2cab6ee1_u(x_7.clone(), t_24);
t_26 = ((t_25) ^ (1u8));
t_27 = ((t_22) | (t_26));
t_28 = ((t_19) | (t_27));
if (t_28) != 0 {
r_51 = k_strata_kernel_search_SearchCursor_decode_2dea1a6f_k14bae13f();
} else {
t_29 = k_std_str_chars_34ebed42(x_7);
t_30 = Big::S(0i64);
t_31 = t_30;
t_33 = 0u64;
t_34 = (t_29.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.search.SearchCursor.decode");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = t_29[__nm_ix(t_33)].clone();
t_36 = Big::S(10i64);
t_37 = __nm_bmul(t_31, t_36);
t_38 = k_std_char_code_b1b749bb(t_32);
t_39 = Big::S(48i64);
t_40 = __nm_bsub(t_38, t_39);
t_31 = __nm_badd(t_37, t_40);
t_33 = (t_33).wrapping_add(1u64);
}
x_41 = t_31;
t_42 = k_strata_kernel_search_SearchCursor_decode_2dea1a6f_kc5f3b2b4();
t_43 = __nm_blt(x_41.clone(), t_42);
if (t_43) != 0 {
t_44 = k_strata_kernel_blocks_is_name_8ec86330(x_16.clone());
if (t_44) != 0 {
t_45 = Tstrata_types_ObjectTypeId { f_0: x_16 };
if (((__nm_blt(x_41.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), x_41.clone())))) != 0 {
__nm_fail("strata.kernel.search.SearchCursor.decode", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_46 = ((__nm_btos(x_41)) as u64);
t_47 = Tstrata_types_RecordId { f_0: t_46 };
t_48 = Tstrata_kernel_search_SearchCursor { f_0: t_45, f_1: t_47 };
r_49 = Tstd_Option_b2fc6127 { v: Arc::new(__nm_Tstd_Option_b2fc6127::C1(t_48)) };
} else {
r_49 = k_strata_kernel_search_SearchCursor_decode_2dea1a6f_k14bae13f();
}
r_50 = r_49;
} else {
r_50 = k_strata_kernel_search_SearchCursor_decode_2dea1a6f_k14bae13f();
}
r_51 = r_50;
}
r_52 = r_51;
}
return r_52;
}

fn k_strata_kernel_search_SearchCursor_decode_2dea1a6f_k14bae13f__nm_init() -> Tstd_Option_b2fc6127 {
return Tstd_Option_b2fc6127 { v: Arc::new(__nm_Tstd_Option_b2fc6127::C0) };
}

pub fn k_strata_kernel_search_SearchCursor_decode_2dea1a6f_k14bae13f() -> Tstd_Option_b2fc6127 { __nm_konst(8374298462585491499u64, "k_strata_kernel_search_SearchCursor_decode_2dea1a6f_k14bae13f", k_strata_kernel_search_SearchCursor_decode_2dea1a6f_k14bae13f__nm_init) }

fn k_strata_kernel_search_SearchCursor_decode_2dea1a6f_kc5f3b2b4__nm_init() -> Big {
return __nm_blit("18446744073709551616");
}

pub fn k_strata_kernel_search_SearchCursor_decode_2dea1a6f_kc5f3b2b4() -> Big { __nm_konst(3527608699499074430u64, "k_strata_kernel_search_SearchCursor_decode_2dea1a6f_kc5f3b2b4", k_strata_kernel_search_SearchCursor_decode_2dea1a6f_kc5f3b2b4__nm_init) }

fn k_strata_kernel_search_SearchCursor_decode_2dea1a6f_kfa438f6c__nm_init() -> Arc<String> {
return Arc::new(String::from("~"));
}

pub fn k_strata_kernel_search_SearchCursor_decode_2dea1a6f_kfa438f6c() -> Arc<String> { __nm_konst(5316594058980005751u64, "k_strata_kernel_search_SearchCursor_decode_2dea1a6f_kfa438f6c", k_strata_kernel_search_SearchCursor_decode_2dea1a6f_kfa438f6c__nm_init) }

pub fn k_strata_kernel_search_SearchCursor_decode_2dea1a6f_l_23(mut a0: u32) -> u8 {
return k_std_char_is_ascii_digit_17c11b4a(a0);
}

pub fn k_strata_kernel_search_SearchCursor_encode_8657b833(mut a0: Tstrata_kernel_search_SearchCursor) -> Arc<String> {
let mut t_0: u64 = 0u64;
let mut t_1: Big = Big::default();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
t_0 = a0.f_1.f_0;
t_1 = __nm_bofu(((t_0) as u128));
t_2 = __nm_bdec(t_1);
t_3 = k_strata_kernel_search_SearchCursor_encode_8657b833_k359c9ad4();
t_4 = a0.f_0.f_0;
t_5 = __nm_cat(t_3, &*{t_4});
return __nm_cat(t_2, &*{t_5});
}

fn k_strata_kernel_search_SearchCursor_encode_8657b833_k359c9ad4__nm_init() -> Arc<String> {
return Arc::new(String::from("~"));
}

pub fn k_strata_kernel_search_SearchCursor_encode_8657b833_k359c9ad4() -> Arc<String> { __nm_konst(7930326789166099882u64, "k_strata_kernel_search_SearchCursor_encode_8657b833_k359c9ad4", k_strata_kernel_search_SearchCursor_encode_8657b833_k359c9ad4__nm_init) }

pub fn k_strata_kernel_search_apply_95751212_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut x_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_9: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_19: u8 = 0u8;
let mut x_20: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_27: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut x_34: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_39: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_40: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut x_41: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_46: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut x_47: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_52: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_53: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut x_54: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_59: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut x_60: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_65: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut x_66: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_71: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut x_72: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_77: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut x_78: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_83: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_84: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_89: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut x_90: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_95: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut x_96: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_101: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut x_102: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_107: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut x_108: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_113: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut x_114: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_119: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut x_120: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_125: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut x_126: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_131: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut x_132: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_137: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut x_138: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_144: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut x_145: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_150: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_151: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut x_152: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_157: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut x_158: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_163: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut x_164: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: Arc<String> = Arc::new(String::new());
let mut t_168: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_169: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut x_170: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_171: Arc<String> = Arc::new(String::new());
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_175: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut x_176: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Arc<String> = Arc::new(String::new());
let mut t_180: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_181: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut x_182: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Arc<String> = Arc::new(String::new());
let mut t_185: Arc<String> = Arc::new(String::new());
let mut t_186: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_187: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut x_188: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_189: Arc<String> = Arc::new(String::new());
let mut t_190: Arc<String> = Arc::new(String::new());
let mut t_191: Arc<String> = Arc::new(String::new());
let mut t_192: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_193: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut x_194: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_199: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut x_200: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_201: Arc<String> = Arc::new(String::new());
let mut t_202: Arc<String> = Arc::new(String::new());
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_205: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_206: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut x_207: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_208: Arc<String> = Arc::new(String::new());
let mut t_209: Arc<String> = Arc::new(String::new());
let mut t_210: Arc<String> = Arc::new(String::new());
let mut t_211: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_212: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_213: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: Arc<String> = Arc::new(String::new());
let mut t_216: Arc<String> = Arc::new(String::new());
let mut t_217: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_218: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_219: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut x_220: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_221: Arc<String> = Arc::new(String::new());
let mut t_222: Arc<String> = Arc::new(String::new());
let mut t_223: Arc<String> = Arc::new(String::new());
let mut t_224: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_225: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_226: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_227: Arc<String> = Arc::new(String::new());
let mut t_228: Arc<String> = Arc::new(String::new());
let mut t_229: Arc<String> = Arc::new(String::new());
let mut t_230: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_231: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_232: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_233: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_234: Arc<String> = Arc::new(String::new());
let mut t_235: Arc<String> = Arc::new(String::new());
let mut t_236: Arc<String> = Arc::new(String::new());
let mut t_237: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_238: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_239: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_240: Arc<String> = Arc::new(String::new());
let mut t_241: Arc<String> = Arc::new(String::new());
let mut t_242: Arc<String> = Arc::new(String::new());
let mut t_243: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_244: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_245: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_246: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_247: Arc<String> = Arc::new(String::new());
let mut t_248: Arc<String> = Arc::new(String::new());
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_251: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_252: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_253: Arc<String> = Arc::new(String::new());
let mut t_254: Arc<String> = Arc::new(String::new());
let mut t_255: Arc<String> = Arc::new(String::new());
let mut t_256: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_257: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_258: u8 = 0u8;
let mut x_259: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_260: Arc<String> = Arc::new(String::new());
let mut t_261: Arc<String> = Arc::new(String::new());
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_264: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut x_265: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Arc<String> = Arc::new(String::new());
let mut t_269: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_270: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut x_271: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_272: Arc<String> = Arc::new(String::new());
let mut t_273: Arc<String> = Arc::new(String::new());
let mut t_274: Arc<String> = Arc::new(String::new());
let mut t_275: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_276: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut x_277: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_278: Arc<String> = Arc::new(String::new());
let mut t_279: Arc<String> = Arc::new(String::new());
let mut t_280: Arc<String> = Arc::new(String::new());
let mut t_281: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_282: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut x_283: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_284: Arc<String> = Arc::new(String::new());
let mut t_285: Arc<String> = Arc::new(String::new());
let mut t_286: Arc<String> = Arc::new(String::new());
let mut t_287: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_288: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut x_289: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_290: Arc<String> = Arc::new(String::new());
let mut t_291: Arc<String> = Arc::new(String::new());
let mut t_292: Arc<String> = Arc::new(String::new());
let mut t_293: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_294: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut x_295: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_296: Arc<String> = Arc::new(String::new());
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Arc<String> = Arc::new(String::new());
let mut t_299: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_300: Arc<String> = Arc::new(String::new());
let mut x_301: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_302: Arc<String> = Arc::new(String::new());
let mut t_303: Arc<String> = Arc::new(String::new());
let mut t_304: Arc<String> = Arc::new(String::new());
let mut t_305: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_306: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut x_307: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_308: Arc<String> = Arc::new(String::new());
let mut t_309: Arc<String> = Arc::new(String::new());
let mut t_310: Arc<String> = Arc::new(String::new());
let mut t_311: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_312: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut x_313: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_314: Arc<String> = Arc::new(String::new());
let mut t_315: Arc<String> = Arc::new(String::new());
let mut t_316: Arc<String> = Arc::new(String::new());
let mut t_317: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_318: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_319: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_320: Arc<String> = Arc::new(String::new());
let mut t_321: Big = Big::default();
let mut t_322: Big = Big::default();
let mut t_323: u8 = 0u8;
let mut t_324: Arc<String> = Arc::new(String::new());
let mut t_325: Arc<String> = Arc::new(String::new());
let mut t_326: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_327: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_328: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_329: Arc<String> = Arc::new(String::new());
let mut t_330: Arc<String> = Arc::new(String::new());
let mut t_331: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_332: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_333: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut x_334: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_335: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_336: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_337: Arc<String> = Arc::new(String::new());
let mut t_338: Arc<String> = Arc::new(String::new());
let mut t_339: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_340: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_341: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_342: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_343: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_344: Arc<String> = Arc::new(String::new());
let mut t_345: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_346: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_347: Arc<String> = Arc::new(String::new());
let mut t_348: Arc<String> = Arc::new(String::new());
let mut t_349: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_350: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_351: Arc<String> = Arc::new(String::new());
let mut t_352: Arc<String> = Arc::new(String::new());
let mut t_353: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_354: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_355: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut x_356: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_357: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_358: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_359: Arc<String> = Arc::new(String::new());
let mut t_360: Arc<String> = Arc::new(String::new());
let mut t_361: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_362: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_363: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_364: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_365: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_366: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_367: Arc<String> = Arc::new(String::new());
let mut t_368: Arc<String> = Arc::new(String::new());
let mut t_369: Arc<String> = Arc::new(String::new());
let mut t_370: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_371: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_372: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_373: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_374: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_375: Arc<String> = Arc::new(String::new());
let mut t_376: Arc<String> = Arc::new(String::new());
let mut t_377: Arc<String> = Arc::new(String::new());
let mut t_378: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_379: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_380: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_381: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_382: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_383: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_384: Arc<String> = Arc::new(String::new());
let mut t_385: Arc<String> = Arc::new(String::new());
let mut t_386: Arc<String> = Arc::new(String::new());
let mut t_387: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_388: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_389: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_390: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_391: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_392: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_393: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut x_394: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_395: Arc<String> = Arc::new(String::new());
let mut t_396: Arc<String> = Arc::new(String::new());
let mut t_397: Arc<String> = Arc::new(String::new());
let mut t_398: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_399: Arc<String> = Arc::new(String::new());
let mut v_400: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut x_401: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_402: Arc<String> = Arc::new(String::new());
let mut t_403: Arc<String> = Arc::new(String::new());
let mut t_404: Arc<String> = Arc::new(String::new());
let mut t_405: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_406: Arc<String> = Arc::new(String::new());
let mut x_407: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_408: Arc<String> = Arc::new(String::new());
let mut t_409: Arc<String> = Arc::new(String::new());
let mut t_410: Arc<String> = Arc::new(String::new());
let mut t_411: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_412: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut x_413: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_414: Arc<String> = Arc::new(String::new());
let mut t_415: Arc<String> = Arc::new(String::new());
let mut t_416: Arc<String> = Arc::new(String::new());
let mut t_417: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_418: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut x_419: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_420: Arc<String> = Arc::new(String::new());
let mut t_421: Arc<String> = Arc::new(String::new());
let mut t_422: Arc<String> = Arc::new(String::new());
let mut t_423: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_424: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut x_425: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_426: Arc<String> = Arc::new(String::new());
let mut t_427: Arc<String> = Arc::new(String::new());
let mut t_428: Arc<String> = Arc::new(String::new());
let mut t_429: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_430: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut x_431: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_432: Arc<String> = Arc::new(String::new());
let mut t_433: Arc<String> = Arc::new(String::new());
let mut t_434: Arc<String> = Arc::new(String::new());
let mut t_435: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_436: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
x_2 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(v_0, v_1)) };
t_3 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_2);
t_4 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_5 = __nm_cat(t_3, &*{t_4});
t_6 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_5)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_6, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_7 = __f0;
v_8 = __f1;
x_9 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C1(v_7, v_8)) };
t_10 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_9);
t_11 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_12)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_13, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_14 = __f0;
v_15 = __f1;
v_16 = __f2;
v_17 = __f3;
v_18 = __f4;
v_19 = __f5;
x_20 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C2(v_14, v_15, v_16, v_17, v_18, v_19)) };
t_21 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_20);
t_22 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_23)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_24, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_25 = __f0;
v_26 = __f1;
x_27 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C3(v_25, v_26)) };
t_28 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_27);
t_29 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_30 = __nm_cat(t_28, &*{t_29});
t_31 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_30)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_31, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_32 = __f0;
v_33 = __f1;
x_34 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C4(v_32, v_33)) };
t_35 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_34);
t_36 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_37)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_38, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_39 = __f0;
v_40 = __f1;
x_41 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C5(v_39, v_40)) };
t_42 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_41);
t_43 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_44)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_45, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_46 = __f0;
x_47 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C6(v_46)) };
t_48 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_47);
t_49 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_50 = __nm_cat(t_48, &*{t_49});
t_51 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_50)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_51, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_52 = __f0;
v_53 = __f1;
x_54 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C7(v_52, v_53)) };
t_55 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_54);
t_56 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_57 = __nm_cat(t_55, &*{t_56});
t_58 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_57)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_58, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_59 = __f0;
x_60 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(v_59)) };
t_61 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_60);
t_62 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_63 = __nm_cat(t_61, &*{t_62});
t_64 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_63)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_64, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_65 = __f0;
x_66 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C9(v_65)) };
t_67 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_66);
t_68 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_69 = __nm_cat(t_67, &*{t_68});
t_70 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_69)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_70, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_71 = __f0;
x_72 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C10(v_71)) };
t_73 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_72);
t_74 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_75 = __nm_cat(t_73, &*{t_74});
t_76 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_75)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_76, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_77 = __f0;
x_78 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C11(v_77)) };
t_79 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_78);
t_80 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_81 = __nm_cat(t_79, &*{t_80});
t_82 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_81)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_82, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_83 = __f0;
x_84 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(v_83)) };
t_85 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_84);
t_86 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_87 = __nm_cat(t_85, &*{t_86});
t_88 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_87)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_88, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_89 = __f0;
x_90 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C13(v_89)) };
t_91 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_90);
t_92 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_93 = __nm_cat(t_91, &*{t_92});
t_94 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_93)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_94, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_95 = __f0;
x_96 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C14(v_95)) };
t_97 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_96);
t_98 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_99)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_100, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_101 = __f0;
x_102 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C15(v_101)) };
t_103 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_102);
t_104 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_105 = __nm_cat(t_103, &*{t_104});
t_106 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_105)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_106, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_107 = __f0;
x_108 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(v_107)) };
t_109 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_108);
t_110 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_111 = __nm_cat(t_109, &*{t_110});
t_112 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_111)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_112, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_113 = __f0;
x_114 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C17(v_113)) };
t_115 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_114);
t_116 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_117 = __nm_cat(t_115, &*{t_116});
t_118 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_117)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_118, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_119 = __f0;
x_120 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C18(v_119)) };
t_121 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_120);
t_122 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_123 = __nm_cat(t_121, &*{t_122});
t_124 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_123)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_124, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_125 = __f0;
x_126 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C19(v_125)) };
t_127 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_126);
t_128 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_129 = __nm_cat(t_127, &*{t_128});
t_130 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_129)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_130, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_131 = __f0;
x_132 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C20(v_131)) };
t_133 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_132);
t_134 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_135 = __nm_cat(t_133, &*{t_134});
t_136 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_135)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_136, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_137 = __f0;
x_138 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C21(v_137)) };
t_139 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_138);
t_140 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_141 = __nm_cat(t_139, &*{t_140});
t_142 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_141)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_142, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_143 = __f0;
v_144 = __f1;
x_145 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C22(v_143, v_144)) };
t_146 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_145);
t_147 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_148 = __nm_cat(t_146, &*{t_147});
t_149 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_148)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_149, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_150 = __f0;
v_151 = __f1;
x_152 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C23(v_150, v_151)) };
t_153 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_152);
t_154 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_155 = __nm_cat(t_153, &*{t_154});
t_156 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_155)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_156, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_157 = __f0;
x_158 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C24(v_157)) };
t_159 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_158);
t_160 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_161 = __nm_cat(t_159, &*{t_160});
t_162 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_161)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_162, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_163 = __f0;
x_164 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C25(v_163)) };
t_165 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_164);
t_166 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_167 = __nm_cat(t_165, &*{t_166});
t_168 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_167)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_168, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_169 = __f0;
x_170 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C26(v_169)) };
t_171 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_170);
t_172 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_173 = __nm_cat(t_171, &*{t_172});
t_174 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_173)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_174, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_175 = __f0;
x_176 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C27(v_175)) };
t_177 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_176);
t_178 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_179 = __nm_cat(t_177, &*{t_178});
t_180 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_179)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_180, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_181 = __f0;
x_182 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C28(v_181)) };
t_183 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_182);
t_184 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_185 = __nm_cat(t_183, &*{t_184});
t_186 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_185)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_186, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_187 = __f0;
x_188 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C29(v_187)) };
t_189 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_188);
t_190 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_191 = __nm_cat(t_189, &*{t_190});
t_192 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_191)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_192, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_193 = __f0;
x_194 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C30(v_193)) };
t_195 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_194);
t_196 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_197 = __nm_cat(t_195, &*{t_196});
t_198 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_197)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_198, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_199 = __f0;
x_200 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C31(v_199)) };
t_201 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_200);
t_202 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_203 = __nm_cat(t_201, &*{t_202});
t_204 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_203)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_204, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_205 = __f0;
v_206 = __f1;
x_207 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C32(v_205, v_206)) };
t_208 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_207);
t_209 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_210 = __nm_cat(t_208, &*{t_209});
t_211 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_210)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_211, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_212 = __f0;
x_213 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C33(v_212)) };
t_214 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_213);
t_215 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_216 = __nm_cat(t_214, &*{t_215});
t_217 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_216)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_217, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_218 = __f0;
v_219 = __f1;
x_220 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C34(v_218, v_219)) };
t_221 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_220);
t_222 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_223 = __nm_cat(t_221, &*{t_222});
t_224 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_223)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_224, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_225 = __f0;
x_226 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C35(v_225)) };
t_227 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_226);
t_228 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_229 = __nm_cat(t_227, &*{t_228});
t_230 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_229)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_230, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_231 = __f0;
v_232 = __f1;
x_233 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C36(v_231, v_232)) };
t_234 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_233);
t_235 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_236 = __nm_cat(t_234, &*{t_235});
t_237 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_236)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_237, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_238 = __f0;
x_239 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C37(v_238)) };
t_240 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_239);
t_241 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_242 = __nm_cat(t_240, &*{t_241});
t_243 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_242)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_243, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_244 = __f0;
v_245 = __f1;
x_246 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C38(v_244, v_245)) };
t_247 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_246);
t_248 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_249 = __nm_cat(t_247, &*{t_248});
t_250 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_249)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_250, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_251 = __f0;
x_252 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C39(v_251)) };
t_253 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_252);
t_254 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_255 = __nm_cat(t_253, &*{t_254});
t_256 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_255)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_256, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_257 = __f0;
v_258 = __f1;
x_259 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C40(v_257, v_258)) };
t_260 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_259);
t_261 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_262 = __nm_cat(t_260, &*{t_261});
t_263 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_262)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_263, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_264 = __f0;
x_265 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C41(v_264)) };
t_266 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_265);
t_267 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_268 = __nm_cat(t_266, &*{t_267});
t_269 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_268)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_269, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_270 = __f0;
x_271 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C42(v_270)) };
t_272 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_271);
t_273 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_274 = __nm_cat(t_272, &*{t_273});
t_275 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_274)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_275, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_276 = __f0;
x_277 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C43(v_276)) };
t_278 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_277);
t_279 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_280 = __nm_cat(t_278, &*{t_279});
t_281 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_280)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_281, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_282 = __f0;
x_283 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C44(v_282)) };
t_284 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_283);
t_285 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_286 = __nm_cat(t_284, &*{t_285});
t_287 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_286)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_287, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_288 = __f0;
x_289 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C45(v_288)) };
t_290 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_289);
t_291 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_292 = __nm_cat(t_290, &*{t_291});
t_293 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_292)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_293, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_294 = __f0;
x_295 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C46(v_294)) };
t_296 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_295);
t_297 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_298 = __nm_cat(t_296, &*{t_297});
t_299 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_298)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_299, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_300 = __f0;
x_301 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C47(v_300)) };
t_302 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_301);
t_303 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_304 = __nm_cat(t_302, &*{t_303});
t_305 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_304)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_305, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_306 = __f0;
x_307 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_306)) };
t_308 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_307);
t_309 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_310 = __nm_cat(t_308, &*{t_309});
t_311 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_310)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_311, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_312 = __f0;
x_313 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C49(v_312)) };
t_314 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_313);
t_315 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_316 = __nm_cat(t_314, &*{t_315});
t_317 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_316)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_317, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_318 = __f0;
v_319 = __f1;
x_320 = v_318.f_0.clone();
t_321 = __nm_bofu((((v_319.len() as u64)) as u128));
t_322 = Big::S(0i64);
t_323 = __nm_beq(t_321, t_322);
if (t_323) != 0 {
t_324 = k_strata_kernel_search_apply_95751212_u_k995cb31d();
t_325 = __nm_cat(x_320, &*{t_324});
t_326 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_325)) };
r_342 = Tstd_Tuple2_19b4253f { f_0: t_326, f_1: a0 };
} else {
t_327 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_328 = k_std_map_get_72d7be2b_u(t_327, a0.f_1.clone(), v_318.clone());
{ let __nm_s = x_328;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_329 = k_strata_kernel_search_apply_95751212_u_k8fb3aca7();
t_330 = __nm_cat(t_329, &*{x_320});
t_331 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_330)) };
r_341 = Tstd_Tuple2_19b4253f { f_0: t_331, f_1: a0 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_332 = __f0;
t_333 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C1(v_319)) };
x_334 = Tstrata_types_ObjectTypeDef { f_0: v_332.f_0, f_1: v_332.f_1, f_2: v_332.f_2, f_3: v_332.f_3, f_4: v_332.f_4, f_5: v_332.f_5, f_6: v_332.f_6, f_7: v_332.f_7, f_8: v_332.f_8, f_9: t_333, f_10: v_332.f_10 };
t_335 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_336 = k_std_map_insert_45005843_u(t_335, a0.f_1, v_318, x_334);
t_337 = k_strata_kernel_search_apply_95751212_u_k2da20109();
t_338 = __nm_cat(t_337, &*{x_320});
t_339 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_338)) };
t_340 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: x_336, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_341 = Tstd_Tuple2_19b4253f { f_0: t_339, f_1: t_340 };
}
_ => {
__nm_trap();
}
}
}
r_342 = r_341;
}
r_436 = r_342;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_343 = __f0;
x_344 = v_343.f_0.clone();
t_345 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_346 = k_std_map_get_72d7be2b_u(t_345, a0.f_1.clone(), v_343.clone());
{ let __nm_s = x_346;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_347 = k_strata_kernel_search_apply_95751212_u_k8fb3aca7();
t_348 = __nm_cat(t_347, &*{x_344});
t_349 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_348)) };
r_364 = Tstd_Tuple2_19b4253f { f_0: t_349, f_1: a0 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_350 = __f0;
{ let __nm_s = v_350.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1c65d1b::C0 => {
t_351 = k_strata_kernel_search_apply_95751212_u_kf17cc51c();
t_352 = __nm_cat(x_344, &*{t_351});
t_353 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_352)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_353, f_1: a0 };
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_354 = __f0;
t_355 = k_strata_kernel_search_apply_95751212_u_k09e9846c();
x_356 = Tstrata_types_ObjectTypeDef { f_0: v_350.f_0, f_1: v_350.f_1, f_2: v_350.f_2, f_3: v_350.f_3, f_4: v_350.f_4, f_5: v_350.f_5, f_6: v_350.f_6, f_7: v_350.f_7, f_8: v_350.f_8, f_9: t_355, f_10: v_350.f_10 };
t_357 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_358 = k_std_map_insert_45005843_u(t_357, a0.f_1, v_343, x_356);
t_359 = k_strata_kernel_search_apply_95751212_u_kdf184183();
t_360 = __nm_cat(t_359, &*{x_344});
t_361 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_360)) };
t_362 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: x_358, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_361, f_1: t_362 };
}
_ => {
__nm_trap();
}
}
}
r_364 = r_363;
}
_ => {
__nm_trap();
}
}
}
r_436 = r_364;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_365 = __f0;
x_366 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C52(v_365)) };
t_367 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_366);
t_368 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_369 = __nm_cat(t_367, &*{t_368});
t_370 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_369)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_370, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_371 = __f0;
v_372 = __f1;
v_373 = __f2;
x_374 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C53(v_371, v_372, v_373)) };
t_375 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_374);
t_376 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_377 = __nm_cat(t_375, &*{t_376});
t_378 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_377)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_378, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_379 = __f0;
v_380 = __f1;
v_381 = __f2;
v_382 = __f3;
x_383 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C54(v_379, v_380, v_381, v_382)) };
t_384 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_383);
t_385 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_386 = __nm_cat(t_384, &*{t_385});
t_387 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_386)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_387, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_388 = __f0;
v_389 = __f1;
v_390 = __f2;
v_391 = __f3;
v_392 = __f4;
v_393 = __f5;
x_394 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C55(v_388, v_389, v_390, v_391, v_392, v_393)) };
t_395 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_394);
t_396 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_397 = __nm_cat(t_395, &*{t_396});
t_398 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_397)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_398, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_399 = __f0;
v_400 = __f1;
x_401 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C56(v_399, v_400)) };
t_402 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_401);
t_403 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_404 = __nm_cat(t_402, &*{t_403});
t_405 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_404)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_405, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_406 = __f0;
x_407 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C57(v_406)) };
t_408 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_407);
t_409 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_410 = __nm_cat(t_408, &*{t_409});
t_411 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_410)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_411, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_412 = __f0;
x_413 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C58(v_412)) };
t_414 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_413);
t_415 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_416 = __nm_cat(t_414, &*{t_415});
t_417 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_416)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_417, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_418 = __f0;
x_419 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C59(v_418)) };
t_420 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_419);
t_421 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_422 = __nm_cat(t_420, &*{t_421});
t_423 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_422)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_423, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_424 = __f0;
x_425 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C60(v_424)) };
t_426 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_425);
t_427 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_428 = __nm_cat(t_426, &*{t_427});
t_429 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_428)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_429, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_430 = __f0;
x_431 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C61(v_430)) };
t_432 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_431);
t_433 = k_strata_kernel_search_apply_95751212_u_kc6367d91();
t_434 = __nm_cat(t_432, &*{t_433});
t_435 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_434)) };
r_436 = Tstd_Tuple2_19b4253f { f_0: t_435, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_436;
}

fn k_strata_kernel_search_apply_95751212_u_k09e9846c__nm_init() -> Tstd_Option_a1c65d1b {
return Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) };
}

pub fn k_strata_kernel_search_apply_95751212_u_k09e9846c() -> Tstd_Option_a1c65d1b { __nm_konst(4584303417932151965u64, "k_strata_kernel_search_apply_95751212_u_k09e9846c", k_strata_kernel_search_apply_95751212_u_k09e9846c__nm_init) }

fn k_strata_kernel_search_apply_95751212_u_k2da20109__nm_init() -> Arc<String> {
return Arc::new(String::from("set searchable fields of "));
}

pub fn k_strata_kernel_search_apply_95751212_u_k2da20109() -> Arc<String> { __nm_konst(8039767633366826941u64, "k_strata_kernel_search_apply_95751212_u_k2da20109", k_strata_kernel_search_apply_95751212_u_k2da20109__nm_init) }

fn k_strata_kernel_search_apply_95751212_u_k8fb3aca7__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_search_apply_95751212_u_k8fb3aca7() -> Arc<String> { __nm_konst(4317384860250345132u64, "k_strata_kernel_search_apply_95751212_u_k8fb3aca7", k_strata_kernel_search_apply_95751212_u_k8fb3aca7__nm_init) }

fn k_strata_kernel_search_apply_95751212_u_k995cb31d__nm_init() -> Arc<String> {
return Arc::new(String::from(": a searchable declaration names a field; clear it to index none"));
}

pub fn k_strata_kernel_search_apply_95751212_u_k995cb31d() -> Arc<String> { __nm_konst(6385580516040913030u64, "k_strata_kernel_search_apply_95751212_u_k995cb31d", k_strata_kernel_search_apply_95751212_u_k995cb31d__nm_init) }

fn k_strata_kernel_search_apply_95751212_u_kc6367d91__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a change of searchable fields"));
}

pub fn k_strata_kernel_search_apply_95751212_u_kc6367d91() -> Arc<String> { __nm_konst(7511562394551718117u64, "k_strata_kernel_search_apply_95751212_u_kc6367d91", k_strata_kernel_search_apply_95751212_u_kc6367d91__nm_init) }

fn k_strata_kernel_search_apply_95751212_u_kdf184183__nm_init() -> Arc<String> {
return Arc::new(String::from("clear searchable fields of "));
}

pub fn k_strata_kernel_search_apply_95751212_u_kdf184183() -> Arc<String> { __nm_konst(1214547300421270326u64, "k_strata_kernel_search_apply_95751212_u_kdf184183", k_strata_kernel_search_apply_95751212_u_kdf184183__nm_init) }

fn k_strata_kernel_search_apply_95751212_u_kf17cc51c__nm_init() -> Arc<String> {
return Arc::new(String::from(" declares no searchable fields"));
}

pub fn k_strata_kernel_search_apply_95751212_u_kf17cc51c() -> Arc<String> { __nm_konst(8763178946298502849u64, "k_strata_kernel_search_apply_95751212_u_kf17cc51c", k_strata_kernel_search_apply_95751212_u_kf17cc51c__nm_init) }

pub fn k_strata_kernel_search_entries_of_821c06e8(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<Vec<Tstd_Tuple2_98a2d717>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<Vec<Tstd_Tuple2_98a2d717>> { k_strata_kernel_search_entries_of_821c06e8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<Vec<Tstd_Tuple2_98a2d717>>>) };
}

fn k_strata_kernel_search_entries_of_821c06e8_ka3e2c3b6__nm_init() -> Arc<Vec<Tstd_Tuple2_98a2d717>> {
return Arc::new(Vec::<Tstd_Tuple2_98a2d717>::new());
}

pub fn k_strata_kernel_search_entries_of_821c06e8_ka3e2c3b6() -> Arc<Vec<Tstd_Tuple2_98a2d717>> { __nm_konst(17750568265355050u64, "k_strata_kernel_search_entries_of_821c06e8_ka3e2c3b6", k_strata_kernel_search_entries_of_821c06e8_ka3e2c3b6__nm_init) }

pub fn k_strata_kernel_search_entries_of_821c06e8_l_0(mut cp_1: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_Record) -> Arc<Vec<Tstd_Tuple2_98a2d717>> {
let mut t_2: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_98a2d717>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstd_Tuple2_98a2d717>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_11: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Tstd_Tuple2_98a2d717 = Tstd_Tuple2_98a2d717::__nm_zero();
let mut r_16: Arc<Vec<Tstd_Tuple2_98a2d717>> = Arc::new(Vec::new());
t_2 = k_strata_kernel_search_indexed_fields_f99e694d(cp_1);
t_3 = k_std_set_elements_78e553b6(t_2);
t_4 = k_strata_kernel_search_entries_of_821c06e8_ka3e2c3b6();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.search.entries_of");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = k_strata_kernel_state_Record_get_4ef205d7_u(a0.clone(), t_6.clone());
x_11 = k_strata_kernel_search_field_tokens_c17dc30e(t_10);
t_12 = Big::S(0i64);
t_13 = __nm_bofu((((x_11.len() as u64)) as u128));
t_14 = __nm_blt(t_12, t_13);
if (t_14) != 0 {
t_15 = Tstd_Tuple2_98a2d717 { f_0: t_6, f_1: x_11 };
r_16 = { let mut __t = t_5; let __v = t_15; __nm_push("strata.kernel.search.entries_of", &mut __t, __v); __t };
} else {
r_16 = t_5;
}
t_5 = r_16;
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_kernel_search_entries_of_821c06e8_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record) -> Arc<Vec<Tstd_Tuple2_98a2d717>> {
let mut t_0: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstd_Tuple2_98a2d717>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_98a2d717>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_9: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Tstd_Tuple2_98a2d717 = Tstd_Tuple2_98a2d717::__nm_zero();
let mut r_14: Arc<Vec<Tstd_Tuple2_98a2d717>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_search_indexed_fields_f99e694d(a0);
t_1 = k_std_set_elements_78e553b6(t_0);
t_2 = k_strata_kernel_search_entries_of_821c06e8_u_k551f4ad0();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.search.entries_of");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = k_strata_kernel_state_Record_get_4ef205d7_u(a1.clone(), t_4.clone());
x_9 = k_strata_kernel_search_field_tokens_c17dc30e(t_8);
t_10 = Big::S(0i64);
t_11 = __nm_bofu((((x_9.len() as u64)) as u128));
t_12 = __nm_blt(t_10, t_11);
if (t_12) != 0 {
t_13 = Tstd_Tuple2_98a2d717 { f_0: t_4, f_1: x_9 };
r_14 = { let mut __t = t_3; let __v = t_13; __nm_push("strata.kernel.search.entries_of", &mut __t, __v); __t };
} else {
r_14 = t_3;
}
t_3 = r_14;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

fn k_strata_kernel_search_entries_of_821c06e8_u_k551f4ad0__nm_init() -> Arc<Vec<Tstd_Tuple2_98a2d717>> {
return Arc::new(Vec::<Tstd_Tuple2_98a2d717>::new());
}

pub fn k_strata_kernel_search_entries_of_821c06e8_u_k551f4ad0() -> Arc<Vec<Tstd_Tuple2_98a2d717>> { __nm_konst(5391169987978878969u64, "k_strata_kernel_search_entries_of_821c06e8_u_k551f4ad0", k_strata_kernel_search_entries_of_821c06e8_u_k551f4ad0__nm_init) }

pub fn k_strata_kernel_search_field_tokens_c17dc30e(mut a0: Tstrata_types_Value) -> Arc<Vec<Arc<String>>> {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_6: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_7: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut v_12: u8 = 0u8;
let mut v_13: i64 = 0i64;
let mut v_14: Arc<String> = Arc::new(String::new());
let mut v_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut r_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_20: i64 = 0i64;
let mut v_21: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_22: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_24: Arc<String> = Arc::new(String::new());
let mut r_25: Arc<String> = Arc::new(String::new());
let mut r_26: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_26 = k_strata_kernel_search_field_tokens_c17dc30e_kc570162d();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
r_26 = k_strata_kernel_search_field_tokens_c17dc30e_kc570162d();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0;
r_26 = k_strata_kernel_search_field_tokens_c17dc30e_kc570162d();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0;
r_26 = k_strata_kernel_search_tokens_of_dd27961b(v_2);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0;
r_26 = k_strata_kernel_search_field_tokens_c17dc30e_kc570162d();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0;
r_26 = k_strata_kernel_search_field_tokens_c17dc30e_kc570162d();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_search_field_tokens_c17dc30e_k5f347993();
t_7 = t_6;
t_9 = 0u64;
t_10 = (v_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.search.field_tokens");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = v_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_23 = t_7;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_12 = __f0;
r_23 = t_7;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_13 = __f0;
r_23 = t_7;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_14 = __f0;
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_19 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_14)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_15 = __f0;
t_16 = k_strata_kernel_search_field_tokens_c17dc30e_k82b1470b();
t_17 = __nm_cat(t_16, &*{v_14});
t_18 = __nm_cat(v_15, &*{t_17});
r_19 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_18)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_19;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_20 = __f0;
r_23 = t_7;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_21 = __f0;
r_23 = t_7;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_22 = __f0;
r_23 = t_7;
}
_ => {
__nm_trap();
}
}
}
t_7 = r_23;
t_9 = (t_9).wrapping_add(1u64);
}
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_25 = k_strata_kernel_search_field_tokens_c17dc30e_k7a5b0f1d();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_24 = __f0;
r_25 = v_24;
}
_ => {
__nm_trap();
}
}
}
r_26 = k_strata_kernel_search_tokens_of_dd27961b(r_25);
}
_ => {
__nm_trap();
}
}
}
return r_26;
}

fn k_strata_kernel_search_field_tokens_c17dc30e_k5f347993__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_search_field_tokens_c17dc30e_k5f347993() -> Tstd_Option_ac72a09a { __nm_konst(14404434794837055538u64, "k_strata_kernel_search_field_tokens_c17dc30e_k5f347993", k_strata_kernel_search_field_tokens_c17dc30e_k5f347993__nm_init) }

fn k_strata_kernel_search_field_tokens_c17dc30e_k7a5b0f1d__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_search_field_tokens_c17dc30e_k7a5b0f1d() -> Arc<String> { __nm_konst(85291072984187920u64, "k_strata_kernel_search_field_tokens_c17dc30e_k7a5b0f1d", k_strata_kernel_search_field_tokens_c17dc30e_k7a5b0f1d__nm_init) }

fn k_strata_kernel_search_field_tokens_c17dc30e_k82b1470b__nm_init() -> Arc<String> {
return Arc::new(String::from("\u{a}"));
}

pub fn k_strata_kernel_search_field_tokens_c17dc30e_k82b1470b() -> Arc<String> { __nm_konst(404577757344852562u64, "k_strata_kernel_search_field_tokens_c17dc30e_k82b1470b", k_strata_kernel_search_field_tokens_c17dc30e_k82b1470b__nm_init) }

fn k_strata_kernel_search_field_tokens_c17dc30e_kc570162d__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_search_field_tokens_c17dc30e_kc570162d() -> Arc<Vec<Arc<String>>> { __nm_konst(4280485163562062780u64, "k_strata_kernel_search_field_tokens_c17dc30e_kc570162d", k_strata_kernel_search_field_tokens_c17dc30e_kc570162d__nm_init) }

pub fn k_strata_kernel_search_indexed_fields_f99e694d(mut a0: Tstrata_types_ObjectTypeDef) -> Tstd_Set_9f8c6afd {
let mut v_0: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_1: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_2: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_3: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_15: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_1 = k_strata_kernel_search_indexed_fields_f99e694d_k7e440b8b();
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
x_2 = r_1;
t_3 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_14 = { let __c0 = a0.f_2; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_search_indexed_fields_f99e694d_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_15 = k_std_array_filter_39d6e810_u(t_14, x_2);
return k_std_set_of_array_9490bc44_u(t_3, t_15);
}

fn k_strata_kernel_search_indexed_fields_f99e694d_k7e440b8b__nm_init() -> Arc<Vec<Tstrata_types_FieldId>> {
return Arc::new(Vec::<Tstrata_types_FieldId>::new());
}

pub fn k_strata_kernel_search_indexed_fields_f99e694d_k7e440b8b() -> Arc<Vec<Tstrata_types_FieldId>> { __nm_konst(1634397582933413296u64, "k_strata_kernel_search_indexed_fields_f99e694d_k7e440b8b", k_strata_kernel_search_indexed_fields_f99e694d_k7e440b8b__nm_init) }

pub fn k_strata_kernel_search_indexed_fields_f99e694d_l_4(mut cp_6: Tstd_Map_32c06dab, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_5: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_7: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_8: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_9: u8 = 0u8;
let mut v_10: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
let mut r_13: u8 = 0u8;
t_5 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_7 = k_std_map_get_57f6cd71_u(t_5, cp_6, a0);
{ let __nm_s = x_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_13 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_8 = __f0;
t_9 = k_strata_kernel_search_text_like_31815e69(v_8.f_2);
if (t_9) != 0 {
{ let __nm_s = v_8.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_10 = __f0;
r_11 = v_10.f_2;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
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

pub fn k_strata_kernel_search_is_search_40ee9cb6(mut a0: Tstrata_types_SchemaChange) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_9: u8 = 0u8;
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_16: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_17: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_18: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_19: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_20: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_21: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_22: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_23: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_24: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_25: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_26: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_27: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_28: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_29: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_30: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_31: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_32: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_37: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_38: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_39: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_40: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_41: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_42: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_43: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_44: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_46: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_47: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_52: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: u8 = 0u8;
let mut v_59: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_60: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_61: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_62: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_63: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_64: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_65: Arc<String> = Arc::new(String::new());
let mut v_66: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_67: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_69: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_74: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_82: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_83: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_84: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_85: Arc<String> = Arc::new(String::new());
let mut v_86: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_87: Arc<String> = Arc::new(String::new());
let mut v_88: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_89: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_90: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_91: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_92: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0;
v_3 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_4 = __f0;
v_5 = __f1;
v_6 = __f2;
v_7 = __f3;
v_8 = __f4;
v_9 = __f5;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_10 = __f0;
v_11 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_16 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_19 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_20 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_21 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_22 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_23 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_24 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_25 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_26 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_27 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_28 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_29 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_30 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_31 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_32 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_33 = __f0;
v_34 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_35 = __f0;
v_36 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_37 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_38 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_39 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_40 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_41 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_42 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_43 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_44 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_45 = __f0;
v_46 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_47 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_48 = __f0;
v_49 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_50 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_51 = __f0;
v_52 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_53 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_54 = __f0;
v_55 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_56 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_57 = __f0;
v_58 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_59 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_60 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_61 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_62 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_63 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_64 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_65 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_66 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_67 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_68 = __f0;
v_69 = __f1;
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_70 = __f0;
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_71 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_72 = __f0;
v_73 = __f1;
v_74 = __f2;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_75 = __f0;
v_76 = __f1;
v_77 = __f2;
v_78 = __f3;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_79 = __f0;
v_80 = __f1;
v_81 = __f2;
v_82 = __f3;
v_83 = __f4;
v_84 = __f5;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_85 = __f0;
v_86 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_87 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_88 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_89 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_90 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_91 = __f0;
r_92 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_92;
}

pub fn k_strata_kernel_search_problems_833baaed_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<String> = Arc::new(String::new());
let mut v_7: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut r_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Big = Big::default();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut r_28: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_29: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_30: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_31: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut t_32: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut t_33: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut x_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_39: u8 = 0u8;
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut r_45: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_46: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_47: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_48: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut v_54: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_55: u8 = 0u8;
let mut x_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut r_65: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_66: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_67: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_68: u8 = 0u8;
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut r_74: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_75: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_76: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_77: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_78: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_79: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut x_80: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut r_81: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_std_map_values_0e7cc881(a0.f_1);
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.search.problems");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
x_6 = t_2.f_0.f_0;
{ let __nm_s = t_2.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_81 = t_1;
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_7 = __f0;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_beq(x_8.clone(), t_9);
if (t_10) != 0 {
t_11 = k_strata_kernel_search_problems_833baaed_u_k1cd12403();
t_12 = __nm_cat(x_6.clone(), &*{t_11});
r_13 = { let mut __t = t_1; let __v = t_12; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_13 = t_1;
}
x_14 = r_13;
t_15 = k_strata_kernel_search_MAX_SEARCHABLE_FIEL_83e32d6a(0u8);
t_16 = __nm_blt(t_15, x_8.clone());
if (t_16) != 0 {
t_17 = k_strata_kernel_search_problems_833baaed_u_ke20c9bfb();
t_18 = k_strata_kernel_search_problems_833baaed_u_kf2f63640();
t_19 = __nm_bdec(x_8);
t_20 = k_strata_kernel_search_problems_833baaed_u_k7c0d579d();
t_21 = k_strata_kernel_search_MAX_SEARCHABLE_FIEL_83e32d6a(0u8);
t_22 = __nm_bdec(t_21);
t_23 = __nm_cat(t_20, &*{t_22});
t_24 = __nm_cat(t_19, &*{t_23});
t_25 = __nm_cat(t_18, &*{t_24});
t_26 = __nm_cat(x_6.clone(), &*{t_25});
t_27 = __nm_cat(t_17, &*{t_26});
r_28 = { let mut __t = x_14; let __v = t_27; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_28 = x_14;
}
x_29 = r_28;
t_30 = k_std_set_empty_2e508217();
t_31 = Tstd_Tuple2_bf336508 { f_0: t_30, f_1: x_29 };
t_32 = t_31;
t_34 = 0u64;
t_35 = (v_7.len() as u64);
'l_L_36: loop {
__nm_tick("strata.kernel.search.problems");
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = v_7[__nm_ix(t_34)].clone();
x_37 = t_33.f_0.clone();
t_38 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_39 = k_std_set_has_f402d93c_u(t_38, t_32.f_0.clone(), t_33.clone());
if (x_39) != 0 {
t_40 = k_strata_kernel_search_problems_833baaed_u_k21b44689();
t_41 = k_strata_kernel_search_problems_833baaed_u_k91492176();
t_42 = __nm_cat(x_37.clone(), &*{t_41});
t_43 = __nm_cat(t_40, &*{t_42});
t_44 = __nm_cat(x_6.clone(), &*{t_43});
r_45 = { let mut __t = t_32.f_1; let __v = t_44; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_45 = t_32.f_1;
}
x_46 = r_45;
t_47 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_48 = k_std_map_get_57f6cd71_u(t_47, t_2.f_2.clone(), t_33.clone());
{ let __nm_s = x_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_49 = k_strata_kernel_search_problems_833baaed_u_k21b44689();
t_50 = k_strata_kernel_search_problems_833baaed_u_k2160e7cd();
t_51 = __nm_cat(x_37, &*{t_50});
t_52 = __nm_cat(t_49, &*{t_51});
t_53 = __nm_cat(x_6.clone(), &*{t_52});
r_76 = { let mut __t = x_46; let __v = t_53; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_54 = __f0;
x_55 = k_strata_kernel_search_text_like_31815e69(v_54.f_2.clone());
x_56 = k_strata_kernel_types_FieldType_name_f8696b0f(v_54.f_2);
if (x_55) != 0 {
r_65 = x_46;
} else {
t_57 = k_strata_kernel_search_problems_833baaed_u_k21b44689();
t_58 = k_strata_kernel_search_problems_833baaed_u_k8cb0b9bc();
t_59 = k_strata_kernel_search_problems_833baaed_u_kd6a99c85();
t_60 = __nm_cat(x_56, &*{t_59});
t_61 = __nm_cat(t_58, &*{t_60});
t_62 = __nm_cat(x_37.clone(), &*{t_61});
t_63 = __nm_cat(t_57, &*{t_62});
t_64 = __nm_cat(x_6.clone(), &*{t_63});
r_65 = { let mut __t = x_46; let __v = t_64; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
}
x_66 = r_65;
{ let __nm_s = v_54.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_75 = x_66;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_67 = __f0;
t_68 = ((v_67.f_2) ^ (1u8));
if (t_68) != 0 {
t_69 = k_strata_kernel_search_problems_833baaed_u_k21b44689();
t_70 = k_strata_kernel_search_problems_833baaed_u_kc6809c39();
t_71 = __nm_cat(x_37, &*{t_70});
t_72 = __nm_cat(t_69, &*{t_71});
t_73 = __nm_cat(x_6.clone(), &*{t_72});
r_74 = { let mut __t = x_66; let __v = t_73; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_74 = x_66;
}
r_75 = r_74;
}
_ => {
__nm_trap();
}
}
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
x_77 = r_76;
t_78 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_79 = k_std_set_insert_7629e770_u(t_78, t_32.f_0, t_33);
t_32 = Tstd_Tuple2_bf336508 { f_0: t_79, f_1: x_77 };
t_34 = (t_34).wrapping_add(1u64);
}
x_80 = t_32;
r_81 = x_80.f_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_81;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_search_problems_833baaed_u_k1cd12403__nm_init() -> Arc<String> {
return Arc::new(String::from(": a searchable declaration names a field"));
}

pub fn k_strata_kernel_search_problems_833baaed_u_k1cd12403() -> Arc<String> { __nm_konst(3526825316409657648u64, "k_strata_kernel_search_problems_833baaed_u_k1cd12403", k_strata_kernel_search_problems_833baaed_u_k1cd12403__nm_init) }

fn k_strata_kernel_search_problems_833baaed_u_k2160e7cd__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a field"));
}

pub fn k_strata_kernel_search_problems_833baaed_u_k2160e7cd() -> Arc<String> { __nm_konst(10291831210692715226u64, "k_strata_kernel_search_problems_833baaed_u_k2160e7cd", k_strata_kernel_search_problems_833baaed_u_k2160e7cd__nm_init) }

fn k_strata_kernel_search_problems_833baaed_u_k21b44689__nm_init() -> Arc<String> {
return Arc::new(String::from(": searchable field "));
}

pub fn k_strata_kernel_search_problems_833baaed_u_k21b44689() -> Arc<String> { __nm_konst(10873821327382069929u64, "k_strata_kernel_search_problems_833baaed_u_k21b44689", k_strata_kernel_search_problems_833baaed_u_k21b44689__nm_init) }

fn k_strata_kernel_search_problems_833baaed_u_k7c0d579d__nm_init() -> Arc<String> {
return Arc::new(String::from(" searchable fields, more than the maximum of "));
}

pub fn k_strata_kernel_search_problems_833baaed_u_k7c0d579d() -> Arc<String> { __nm_konst(9520229137857758148u64, "k_strata_kernel_search_problems_833baaed_u_k7c0d579d", k_strata_kernel_search_problems_833baaed_u_k7c0d579d__nm_init) }

fn k_strata_kernel_search_problems_833baaed_u_k8cb0b9bc__nm_init() -> Arc<String> {
return Arc::new(String::from(" of type "));
}

pub fn k_strata_kernel_search_problems_833baaed_u_k8cb0b9bc() -> Arc<String> { __nm_konst(11050255789090191518u64, "k_strata_kernel_search_problems_833baaed_u_k8cb0b9bc", k_strata_kernel_search_problems_833baaed_u_k8cb0b9bc__nm_init) }

fn k_strata_kernel_search_problems_833baaed_u_k91492176__nm_init() -> Arc<String> {
return Arc::new(String::from(" is named twice"));
}

pub fn k_strata_kernel_search_problems_833baaed_u_k91492176() -> Arc<String> { __nm_konst(7696740894444832648u64, "k_strata_kernel_search_problems_833baaed_u_k91492176", k_strata_kernel_search_problems_833baaed_u_k91492176__nm_init) }

fn k_strata_kernel_search_problems_833baaed_u_kc6809c39__nm_init() -> Arc<String> {
return Arc::new(String::from(" is personal and its declaration is not searchable (D-6585)"));
}

pub fn k_strata_kernel_search_problems_833baaed_u_kc6809c39() -> Arc<String> { __nm_konst(5781531830781759808u64, "k_strata_kernel_search_problems_833baaed_u_kc6809c39", k_strata_kernel_search_problems_833baaed_u_kc6809c39__nm_init) }

fn k_strata_kernel_search_problems_833baaed_u_kd6a99c85__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not text"));
}

pub fn k_strata_kernel_search_problems_833baaed_u_kd6a99c85() -> Arc<String> { __nm_konst(3559054512329549429u64, "k_strata_kernel_search_problems_833baaed_u_kd6a99c85", k_strata_kernel_search_problems_833baaed_u_kd6a99c85__nm_init) }

fn k_strata_kernel_search_problems_833baaed_u_ke20c9bfb__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_search_problems_833baaed_u_ke20c9bfb() -> Arc<String> { __nm_konst(3334885804631972573u64, "k_strata_kernel_search_problems_833baaed_u_ke20c9bfb", k_strata_kernel_search_problems_833baaed_u_ke20c9bfb__nm_init) }

fn k_strata_kernel_search_problems_833baaed_u_kf2f63640__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_search_problems_833baaed_u_kf2f63640() -> Arc<String> { __nm_konst(13232854829108948151u64, "k_strata_kernel_search_problems_833baaed_u_kf2f63640", k_strata_kernel_search_problems_833baaed_u_kf2f63640__nm_init) }

pub fn k_strata_kernel_search_text_like_31815e69(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_5: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_6: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_7: u64 = 0u64;
let mut v_8: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_9: u8 = 0u8;
let mut v_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_11: u64 = 0u64;
let mut v_12: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0;
{ let __nm_s = v_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_9 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_3 = __f0;
v_4 = __f1;
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_5 = __f0;
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_6 = __f0;
v_7 = __f1;
v_8 = __f2;
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_9 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_13 = r_9;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_13 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

pub fn k_strata_kernel_search_tokens_of_dd27961b(mut a0: Arc<String>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut x_2: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_3: Tstd_Tuple2_26f6df2e = Tstd_Tuple2_26f6df2e::__nm_zero();
let mut t_4: Tstd_Tuple2_26f6df2e = Tstd_Tuple2_26f6df2e::__nm_zero();
let mut t_5: u32 = 0u32;
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: u8 = 0u8;
let mut t_10: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_11: Big = Big::default();
let mut t_12: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut r_19: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_20: Tstd_Tuple2_26f6df2e = Tstd_Tuple2_26f6df2e::__nm_zero();
let mut x_21: Tstd_Tuple2_26f6df2e = Tstd_Tuple2_26f6df2e::__nm_zero();
let mut x_22: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_23: Tstd_Tuple2_40db81b6 = Tstd_Tuple2_40db81b6::__nm_zero();
let mut t_24: Tstd_Tuple2_40db81b6 = Tstd_Tuple2_40db81b6::__nm_zero();
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Big = Big::default();
let mut x_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_33: u8 = 0u8;
let mut t_34: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_35: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_36: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_37: Tstd_Tuple2_40db81b6 = Tstd_Tuple2_40db81b6::__nm_zero();
let mut x_38: Tstd_Tuple2_40db81b6 = Tstd_Tuple2_40db81b6::__nm_zero();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: u8 = 0u8;
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut r_45: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_search_tokens_of_dd27961b_k1360245c();
t_1 = __nm_cat(a0, &*{t_0});
x_2 = k_std_str_chars_34ebed42(t_1);
t_3 = k_strata_kernel_search_tokens_of_dd27961b_k043bb412();
t_4 = t_3;
t_6 = 0u64;
t_7 = (x_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.search.tokens_of");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = x_2[__nm_ix(t_6)].clone();
t_9 = k_std_char_is_alphanumeric_87bc086a(t_5);
if (t_9) != 0 {
t_10 = k_strata_kernel_search_tokens_of_dd27961b_k101b28fd();
t_11 = k_std_char_code_b1b749bb(t_5);
t_12 = { let mut __t = t_10; let __v = t_11; __nm_push("strata.kernel.search.tokens_of", &mut __t, __v); __t };
t_13 = k_std_unicode_encode_7dd1ca56(t_12);
t_14 = __nm_cat(t_4.f_0, &*{t_13});
r_20 = Tstd_Tuple2_26f6df2e { f_0: t_14, f_1: t_4.f_1 };
} else {
t_15 = k_strata_kernel_search_tokens_of_dd27961b_k0f87aeae();
t_16 = __nm_bofu(((__nm_sblen(&*{t_4.f_0.clone()})) as u128));
t_17 = Big::S(0i64);
t_18 = __nm_beq(t_16, t_17);
if (t_18) != 0 {
r_19 = t_4.f_1;
} else {
r_19 = { let mut __t = t_4.f_1; let __v = t_4.f_0; __nm_push("strata.kernel.search.tokens_of", &mut __t, __v); __t };
}
r_20 = Tstd_Tuple2_26f6df2e { f_0: t_15, f_1: r_19 };
}
t_4 = r_20;
t_6 = (t_6).wrapping_add(1u64);
}
x_21 = t_4;
x_22 = x_21.f_1;
t_23 = k_strata_kernel_search_tokens_of_dd27961b_kdedfaa0f();
t_24 = t_23;
t_26 = 0u64;
t_27 = (x_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.search.tokens_of");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = x_22[__nm_ix(t_26)].clone();
t_29 = k_std_str_to_lowercase_dad1948f(t_25);
t_30 = k_strata_kernel_search_MAX_TOKEN_CHARS_e6288f4a(0u8);
x_31 = k_std_str_prefix_chars_8554a0ae_u(t_29, t_30);
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_33 = k_std_set_has_d3ea80de_u(t_32, t_24.f_0.clone(), x_31.clone());
if (t_33) != 0 {
r_37 = t_24;
} else {
t_34 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_35 = k_std_set_insert_9d1a40e7_u(t_34, t_24.f_0, x_31.clone());
t_36 = { let mut __t = t_24.f_1; let __v = x_31; __nm_push("strata.kernel.search.tokens_of", &mut __t, __v); __t };
r_37 = Tstd_Tuple2_40db81b6 { f_0: t_35, f_1: t_36 };
}
t_24 = r_37;
t_26 = (t_26).wrapping_add(1u64);
}
x_38 = t_24;
t_39 = k_strata_kernel_search_MAX_FIELD_TOKENS_de208c29(0u8);
t_40 = __nm_bofu((((x_38.f_1.len() as u64)) as u128));
t_41 = __nm_blt(t_39, t_40);
if (t_41) != 0 {
t_42 = Big::S(0i64);
t_43 = k_strata_kernel_search_MAX_FIELD_TOKENS_de208c29(0u8);
t_44 = __nm_bofu((((x_38.f_1.len() as u64)) as u128));
if (((__nm_blt(t_42.clone(), Big::S(0i64))) | (((__nm_blt(t_43.clone(), Big::S(0i64))) | (((__nm_blt(t_44.clone(), t_42.clone())) | (__nm_blt(__nm_bsub(t_44.clone(), t_42.clone()), t_43.clone())))))))) != 0 {
__nm_fail("strata.kernel.search.tokens_of", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_45 = __nm_arr_slice("strata.kernel.search.tokens_of", x_38.f_1, ((__nm_btos(t_42)) as u64), ((__nm_btos(t_43)) as u64));
} else {
r_45 = x_38.f_1;
}
return r_45;
}

fn k_strata_kernel_search_tokens_of_dd27961b_k043bb412__nm_init() -> Tstd_Tuple2_26f6df2e {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return Tstd_Tuple2_26f6df2e { f_0: Arc::new(String::new()), f_1: t_0 };
}

pub fn k_strata_kernel_search_tokens_of_dd27961b_k043bb412() -> Tstd_Tuple2_26f6df2e { __nm_konst(503690796948669814u64, "k_strata_kernel_search_tokens_of_dd27961b_k043bb412", k_strata_kernel_search_tokens_of_dd27961b_k043bb412__nm_init) }

fn k_strata_kernel_search_tokens_of_dd27961b_k0f87aeae__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_search_tokens_of_dd27961b_k0f87aeae() -> Arc<String> { __nm_konst(4476052746742243740u64, "k_strata_kernel_search_tokens_of_dd27961b_k0f87aeae", k_strata_kernel_search_tokens_of_dd27961b_k0f87aeae__nm_init) }

fn k_strata_kernel_search_tokens_of_dd27961b_k101b28fd__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_search_tokens_of_dd27961b_k101b28fd() -> Arc<Vec<Big>> { __nm_konst(13727662703293673351u64, "k_strata_kernel_search_tokens_of_dd27961b_k101b28fd", k_strata_kernel_search_tokens_of_dd27961b_k101b28fd__nm_init) }

fn k_strata_kernel_search_tokens_of_dd27961b_k1360245c__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_search_tokens_of_dd27961b_k1360245c() -> Arc<String> { __nm_konst(15226612989565772969u64, "k_strata_kernel_search_tokens_of_dd27961b_k1360245c", k_strata_kernel_search_tokens_of_dd27961b_k1360245c__nm_init) }

fn k_strata_kernel_search_tokens_of_dd27961b_kdedfaa0f__nm_init() -> Tstd_Tuple2_40db81b6 {
let mut t_0: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_std_set_empty_f00da84b();
t_1 = Arc::new(Vec::<Arc<String>>::new());
return Tstd_Tuple2_40db81b6 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_search_tokens_of_dd27961b_kdedfaa0f() -> Tstd_Tuple2_40db81b6 { __nm_konst(8131849375287944792u64, "k_strata_kernel_search_tokens_of_dd27961b_kdedfaa0f", k_strata_kernel_search_tokens_of_dd27961b_kdedfaa0f__nm_init) }

