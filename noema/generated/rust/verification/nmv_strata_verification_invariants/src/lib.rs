#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc::*;
use nmv_std_cmp::*;
use nmv_std_crypto::*;
use nmv_std_eq::*;
use nmv_std_f64::*;
use nmv_std_int::*;
use nmv_std_json::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_fn::*;
use nmv_strata_kernel_activation::*;
use nmv_strata_kernel_agents_cyc_1::*;
use nmv_strata_kernel_agents_cyc_2::*;
use nmv_strata_kernel_agents_cyc_3::*;
use nmv_strata_kernel_agents_cyc_4::*;
use nmv_strata_kernel_agents_cyc_5::*;
use nmv_strata_kernel_agents_cyc_6::*;
use nmv_strata_kernel_agents_cyc_7::*;
use nmv_strata_kernel_agents_cyc_8::*;
use nmv_strata_kernel_aggregates::*;
use nmv_strata_kernel_append_only::*;
use nmv_strata_kernel_approvals::*;
use nmv_strata_kernel_automation::*;
use nmv_strata_kernel_blocks::*;
use nmv_strata_kernel_canon::*;
use nmv_strata_kernel_capabilities::*;
use nmv_strata_kernel_debug_cyc_1::*;
use nmv_strata_kernel_debug_cyc_2::*;
use nmv_strata_kernel_debug_cyc_3::*;
use nmv_strata_kernel_declared_types::*;
use nmv_strata_kernel_intent::*;
use nmv_strata_kernel_json::*;
use nmv_strata_kernel_ledger_chain::*;
use nmv_strata_kernel_ledger_policy::*;
use nmv_strata_kernel_limits::*;
use nmv_strata_kernel_model::*;
use nmv_strata_kernel_normalise::*;
use nmv_strata_kernel_products::*;
use nmv_strata_kernel_query_plan::*;
use nmv_strata_kernel_search::*;
use nmv_strata_kernel_segments::*;
use nmv_strata_kernel_state::*;
use nmv_strata_kernel_templates::*;
use nmv_strata_kernel_types::*;
use nmv_strata_kernel_ui::*;
use nmv_strata_kernel_world::*;
use nmv_strata_types_1::*;
use nmv_strata_types_2::*;
use nmv_strata_types_3::*;
use nmv_strata_verification_evidence::*;

#[derive(Clone)]
pub struct Tstd_Tuple2_25b0533c {
pub f_0: Arc<Vec<Tstrata_verification_invariants_InvariantResult>>,
pub f_1: Arc<Vec<Arc<String>>>,
}

impl Tstd_Tuple2_25b0533c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_25b0533c { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_verification_invariants_InvariantResult {
pub f_0: Arc<String>,
pub f_1: Arc<String>,
pub f_2: u8,
pub f_3: Arc<Vec<Arc<String>>>,
pub f_4: Big,
pub f_5: Tstrata_verification_evidence_Class,
}

impl Tstrata_verification_invariants_InvariantResult {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_verification_invariants_InvariantResult { f_0: Arc::new(String::new()), f_1: Arc::new(String::new()), f_2: 0u8, f_3: Arc::new(Vec::new()), f_4: Big::default(), f_5: Tstrata_verification_evidence_Class { v: Arc::new(__nm_Tstrata_verification_evidence_Class::C0) } } }
}

pub fn k_std_array_any_03769a73_u(mut a0: Arc<dyn Fn(Tstrata_verification_invariants_InvariantResult) -> u8>, mut a1: Arc<Vec<Tstrata_verification_invariants_InvariantResult>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = 1u8;
} else {
r_5 = (&*(a0.clone()))(t_1);
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c(mut a0: Tstrata_types_TenantState) -> Arc<Vec<Tstrata_verification_invariants_InvariantResult>> {
let mut t_0: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_1: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_2: Arc<Vec<Tstd_Tuple2_f2b70a2f>> = Arc::new(Vec::new());
let mut t_3: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut t_4: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut t_5: Tstd_Tuple2_f2b70a2f = Tstd_Tuple2_f2b70a2f::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_10: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_11: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_12: Big = Big::default();
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_19: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_20: Arc<Vec<Tstd_Tuple2_6f32a235>> = Arc::new(Vec::new());
let mut t_21: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut t_22: Tstd_Tuple2_6f32a235 = Tstd_Tuple2_6f32a235::__nm_zero();
let mut t_23: u64 = 0u64;
let mut t_24: u64 = 0u64;
let mut x_26: Arc<String> = Arc::new(String::new());
let mut x_27: u64 = 0u64;
let mut t_28: Big = Big::default();
let mut x_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut x_32: Arc<String> = Arc::new(String::new());
let mut t_33: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_43: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut x_44: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Big = Big::default();
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_55: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut x_56: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut t_57: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_58: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_59: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_60: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_61: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_62: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut t_63: Tstrata_kernel_rules_Failure = Tstrata_kernel_rules_Failure::__nm_zero();
let mut t_64: u64 = 0u64;
let mut t_65: u64 = 0u64;
let mut t_67: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_68: u8 = 0u8;
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_80: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_81: u8 = 0u8;
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_93: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_94: u8 = 0u8;
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_117: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut r_118: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut r_119: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut v_120: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_126: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut r_127: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut x_128: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut t_132: Arc<dyn Fn(Tstd_Set_a4e5261e) -> u8> = (Arc::new(|_p0: Tstd_Set_a4e5261e| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_a4e5261e) -> u8>);
let mut t_133: Arc<Vec<Tstd_Set_a4e5261e>> = Arc::new(Vec::new());
let mut t_134: u8 = 0u8;
let mut t_135: u8 = 0u8;
let mut r_136: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_137: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_138: Arc<Vec<Tstd_Tuple2_2e9cfd43>> = Arc::new(Vec::new());
let mut t_139: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_140: Tstd_Tuple2_2e9cfd43 = Tstd_Tuple2_2e9cfd43::__nm_zero();
let mut t_141: u64 = 0u64;
let mut t_142: u64 = 0u64;
let mut x_144: Arc<String> = Arc::new(String::new());
let mut t_145: Big = Big::default();
let mut t_146: Big = Big::default();
let mut t_147: u8 = 0u8;
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut r_150: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_151: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_152: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_153: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_154: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_155: u64 = 0u64;
let mut t_156: u64 = 0u64;
let mut t_158: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_159: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_160: u8 = 0u8;
let mut t_161: u8 = 0u8;
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut r_165: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_166: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_167: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_168: Arc<String> = Arc::new(String::new());
let mut t_169: Arc<String> = Arc::new(String::new());
let mut t_170: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_171: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
let mut t_172: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
let mut t_176: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
let mut t_180: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
let mut t_184: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_185: Arc<String> = Arc::new(String::new());
let mut t_186: Arc<String> = Arc::new(String::new());
let mut t_187: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
let mut t_188: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_189: Arc<String> = Arc::new(String::new());
let mut t_190: Arc<String> = Arc::new(String::new());
let mut t_191: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
let mut t_192: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_193: Arc<String> = Arc::new(String::new());
let mut t_194: Arc<String> = Arc::new(String::new());
let mut t_195: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
t_0 = k_strata_verification_invariants_check_ten_4d769c2c_kff32adf3();
x_1 = Tstrata_kernel_rules_Lookup { f_0: a0.clone(), f_1: t_0 };
t_2 = k_std_map_entries_0156a372(a0.f_7);
t_3 = k_strata_verification_invariants_check_ten_4d769c2c_ka50873c3();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.verification.invariants.check_tenant");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_9 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_10 = a0.f_5.f_1.clone();
t_11 = k_std_map_get_72d7be2b_u(t_9, t_10, t_5.f_0.clone());
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_12 = k_std_map_size_83c467e1(t_5.f_1);
t_13 = __nm_bdec(t_12);
t_14 = k_strata_verification_invariants_check_ten_4d769c2c_k70ee8c50();
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = t_5.f_0.f_0;
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = { let mut __t = t_4.f_4; let __v = t_17; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_127 = Tstd_Tuple5_53b93f5a { f_0: t_4.f_0, f_1: t_4.f_1, f_2: t_4.f_2, f_3: t_4.f_3, f_4: t_18 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_19 = __f0;
t_20 = k_std_map_entries_3e431efe(t_5.f_1);
t_21 = t_4;
t_23 = 0u64;
t_24 = (t_20.len() as u64);
'l_L_25: loop {
__nm_tick("strata.verification.invariants.check_tenant");
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = t_20[__nm_ix(t_23)].clone();
x_26 = t_5.f_0.f_0.clone();
x_27 = t_22.f_0.f_0.clone();
t_28 = __nm_bofu(((x_27) as u128));
x_29 = __nm_bdec(t_28);
t_30 = k_strata_verification_invariants_check_ten_4d769c2c_kbe1ca70c();
t_31 = __nm_cat(x_26, &*{t_30});
x_32 = __nm_cat(t_31, &*{x_29});
t_33 = t_22.f_1.f_0.clone();
t_34 = k_strata_types_RecordId_eq_5262f089_u(t_33, t_22.f_0);
t_35 = ((t_34) ^ (1u8));
t_36 = t_22.f_1.f_1.clone();
t_37 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_36, t_5.f_0.clone());
t_38 = ((t_37) ^ (1u8));
t_39 = ((t_35) | (t_38));
if (t_39) != 0 {
t_40 = k_strata_verification_invariants_check_ten_4d769c2c_kefb84a99();
t_41 = __nm_cat(x_32.clone(), &*{t_40});
t_42 = { let mut __t = t_21.f_4; let __v = t_41; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_43 = Tstd_Tuple5_53b93f5a { f_0: t_21.f_0, f_1: t_21.f_1, f_2: t_21.f_2, f_3: t_21.f_3, f_4: t_42 };
} else {
r_43 = Tstd_Tuple5_53b93f5a { f_0: t_21.f_0, f_1: t_21.f_1, f_2: t_21.f_2, f_3: t_21.f_3, f_4: t_21.f_4 };
}
x_44 = r_43;
t_45 = (((x_27) < (a0.f_3.clone())) as u8);
t_46 = ((t_45) ^ (1u8));
if (t_46) != 0 {
t_47 = k_strata_verification_invariants_check_ten_4d769c2c_k12291157();
t_48 = __nm_cat(x_32.clone(), &*{t_47});
t_49 = __nm_bofu(((a0.f_3.clone()) as u128));
t_50 = __nm_bdec(t_49);
t_51 = __nm_cat(t_48, &*{t_50});
t_52 = k_strata_verification_invariants_check_ten_4d769c2c_k02a9f70c();
t_53 = __nm_cat(t_51, &*{t_52});
t_54 = { let mut __t = x_44.f_4; let __v = t_53; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_55 = Tstd_Tuple5_53b93f5a { f_0: x_44.f_0, f_1: x_44.f_1, f_2: x_44.f_2, f_3: x_44.f_3, f_4: t_54 };
} else {
r_55 = Tstd_Tuple5_53b93f5a { f_0: x_44.f_0, f_1: x_44.f_1, f_2: x_44.f_2, f_3: x_44.f_3, f_4: x_44.f_4 };
}
x_56 = r_55;
t_57 = k_strata_verification_invariants_check_ten_4d769c2c_kb5098448();
t_58 = k_strata_verification_invariants_check_ten_4d769c2c_kd8a53eae();
t_59 = t_22.f_1.f_5.clone();
x_60 = k_strata_kernel_rules_validate_record_0aafab07_u(x_1.clone(), a0.f_5.clone(), v_19.clone(), t_22.f_1, t_57, t_58, t_59);
{ let __nm_s = x_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_61 = __f0;
t_62 = x_56;
t_64 = 0u64;
t_65 = (v_61.f_1.len() as u64);
'l_L_66: loop {
__nm_tick("strata.verification.invariants.check_tenant");
if ((((t_64) >= (t_65)) as u8)) != 0 {
break 'l_L_66;
} else {
}
t_63 = v_61.f_1[__nm_ix(t_64)].clone();
t_67 = k_strata_verification_invariants_check_ten_4d769c2c_kb9128a8b();
t_68 = k_strata_types_ErrorKind_eq_2f326402_u(t_63.f_1.clone(), t_67);
if (t_68) != 0 {
t_69 = k_strata_verification_invariants_check_ten_4d769c2c_k82394543();
t_70 = __nm_cat(x_32.clone(), &*{t_69});
t_71 = t_63.f_0.f_0.clone();
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = k_strata_verification_invariants_check_ten_4d769c2c_k775d84eb();
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = t_63.f_0.f_2;
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = k_strata_verification_invariants_check_ten_4d769c2c_k02a9f70c();
t_78 = __nm_cat(t_76, &*{t_77});
t_79 = { let mut __t = t_62.f_1; let __v = t_78; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_119 = Tstd_Tuple5_53b93f5a { f_0: t_62.f_0, f_1: t_79, f_2: t_62.f_2, f_3: t_62.f_3, f_4: t_62.f_4 };
} else {
t_80 = k_strata_verification_invariants_check_ten_4d769c2c_k4d8d7ee6();
t_81 = k_strata_types_ErrorKind_eq_2f326402_u(t_63.f_1.clone(), t_80);
if (t_81) != 0 {
t_82 = k_strata_verification_invariants_check_ten_4d769c2c_k82394543();
t_83 = __nm_cat(x_32.clone(), &*{t_82});
t_84 = t_63.f_0.f_0.clone();
t_85 = __nm_cat(t_83, &*{t_84});
t_86 = k_strata_verification_invariants_check_ten_4d769c2c_k775d84eb();
t_87 = __nm_cat(t_85, &*{t_86});
t_88 = t_63.f_0.f_2;
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = k_strata_verification_invariants_check_ten_4d769c2c_k02a9f70c();
t_91 = __nm_cat(t_89, &*{t_90});
t_92 = { let mut __t = t_62.f_2; let __v = t_91; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_118 = Tstd_Tuple5_53b93f5a { f_0: t_62.f_0, f_1: t_62.f_1, f_2: t_92, f_3: t_62.f_3, f_4: t_62.f_4 };
} else {
t_93 = k_strata_verification_invariants_check_ten_4d769c2c_k4a6caa1c();
t_94 = k_strata_types_ErrorKind_eq_2f326402_u(t_63.f_1, t_93);
if (t_94) != 0 {
t_95 = k_strata_verification_invariants_check_ten_4d769c2c_k82394543();
t_96 = __nm_cat(x_32.clone(), &*{t_95});
t_97 = t_63.f_0.f_0.clone();
t_98 = __nm_cat(t_96, &*{t_97});
t_99 = k_strata_verification_invariants_check_ten_4d769c2c_k775d84eb();
t_100 = __nm_cat(t_98, &*{t_99});
t_101 = t_63.f_0.f_2;
t_102 = __nm_cat(t_100, &*{t_101});
t_103 = k_strata_verification_invariants_check_ten_4d769c2c_k02a9f70c();
t_104 = __nm_cat(t_102, &*{t_103});
t_105 = { let mut __t = t_62.f_3; let __v = t_104; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_117 = Tstd_Tuple5_53b93f5a { f_0: t_62.f_0, f_1: t_62.f_1, f_2: t_62.f_2, f_3: t_105, f_4: t_62.f_4 };
} else {
t_106 = k_strata_verification_invariants_check_ten_4d769c2c_k82394543();
t_107 = __nm_cat(x_32.clone(), &*{t_106});
t_108 = t_63.f_0.f_0.clone();
t_109 = __nm_cat(t_107, &*{t_108});
t_110 = k_strata_verification_invariants_check_ten_4d769c2c_k775d84eb();
t_111 = __nm_cat(t_109, &*{t_110});
t_112 = t_63.f_0.f_2;
t_113 = __nm_cat(t_111, &*{t_112});
t_114 = k_strata_verification_invariants_check_ten_4d769c2c_k02a9f70c();
t_115 = __nm_cat(t_113, &*{t_114});
t_116 = { let mut __t = t_62.f_0; let __v = t_115; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_117 = Tstd_Tuple5_53b93f5a { f_0: t_116, f_1: t_62.f_1, f_2: t_62.f_2, f_3: t_62.f_3, f_4: t_62.f_4 };
}
r_118 = r_117;
}
r_119 = r_118;
}
t_62 = r_119;
t_64 = (t_64).wrapping_add(1u64);
}
r_126 = t_62;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_120 = __f0;
t_121 = k_strata_verification_invariants_check_ten_4d769c2c_k82394543();
t_122 = __nm_cat(x_32, &*{t_121});
t_123 = k_strata_kernel_intent_DomainError_describ_6f64c79e(v_120);
t_124 = __nm_cat(t_122, &*{t_123});
t_125 = { let mut __t = x_56.f_0; let __v = t_124; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_126 = Tstd_Tuple5_53b93f5a { f_0: t_125, f_1: x_56.f_1, f_2: x_56.f_2, f_3: x_56.f_3, f_4: x_56.f_4 };
}
_ => {
__nm_trap();
}
}
}
t_21 = r_126;
t_23 = (t_23).wrapping_add(1u64);
}
r_127 = t_21;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_127;
t_6 = (t_6).wrapping_add(1u64);
}
x_128 = t_4;
t_132 = { (Arc::new(move |_a0: Tstd_Set_a4e5261e| -> u8 { k_strata_verification_invariants_check_ten_4d769c2c_l_129(_a0) }) as Arc<dyn Fn(Tstd_Set_a4e5261e) -> u8>) };
t_133 = k_std_map_values_87b83d1c(a0.f_6.clone());
t_134 = k_std_array_any_bc66c06f_u(t_132, t_133);
t_135 = ((t_134) ^ (1u8));
if (t_135) != 0 {
r_136 = k_strata_verification_invariants_check_ten_4d769c2c_k145a5f71();
} else {
r_136 = k_strata_verification_invariants_check_ten_4d769c2c_k688448b3();
}
x_137 = r_136;
t_138 = k_std_map_entries_120b7e2e(a0.f_6);
t_139 = x_137;
t_141 = 0u64;
t_142 = (t_138.len() as u64);
'l_L_143: loop {
__nm_tick("strata.verification.invariants.check_tenant");
if ((((t_141) >= (t_142)) as u8)) != 0 {
break 'l_L_143;
} else {
}
t_140 = t_138[__nm_ix(t_141)].clone();
x_144 = t_140.f_0.f_0;
t_145 = k_std_set_size_906a4d9b(t_140.f_1.clone());
t_146 = Big::S(0i64);
t_147 = __nm_beq(t_145, t_146);
if (t_147) != 0 {
t_148 = k_strata_verification_invariants_check_ten_4d769c2c_ke63f985a();
t_149 = __nm_cat(x_144.clone(), &*{t_148});
r_150 = { let mut __t = t_139; let __v = t_149; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
} else {
r_150 = t_139;
}
x_151 = r_150;
t_152 = k_std_set_elements_7ed4fff1(t_140.f_1);
t_153 = x_151;
t_155 = 0u64;
t_156 = (t_152.len() as u64);
'l_L_157: loop {
__nm_tick("strata.verification.invariants.check_tenant");
if ((((t_155) >= (t_156)) as u8)) != 0 {
break 'l_L_157;
} else {
}
t_154 = t_152[__nm_ix(t_155)].clone();
t_158 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_159 = a0.f_5.f_2.clone();
t_160 = k_std_map_has_17017063_u(t_158, t_159, t_154.clone());
t_161 = ((t_160) ^ (1u8));
if (t_161) != 0 {
t_162 = k_strata_verification_invariants_check_ten_4d769c2c_k4c93d03e();
t_163 = __nm_cat(x_144.clone(), &*{t_162});
t_164 = __nm_cat(t_163, &*{t_154.f_0});
r_165 = { let mut __t = t_153; let __v = t_164; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
} else {
r_165 = t_153;
}
t_153 = r_165;
t_155 = (t_155).wrapping_add(1u64);
}
t_139 = t_153;
t_141 = (t_141).wrapping_add(1u64);
}
x_166 = t_139;
t_167 = k_strata_verification_invariants_check_ten_4d769c2c_k4868ea21();
t_168 = k_strata_verification_invariants_check_ten_4d769c2c_k3b16ed9e();
t_169 = k_strata_verification_invariants_check_ten_4d769c2c_kb415410e();
t_170 = k_strata_kernel_schema_TenantSchema_proble_9329b14f(a0.f_5);
t_171 = k_strata_verification_invariants_result_b7e9dc69_u(t_168, t_169, t_170);
t_172 = { let mut __t = t_167; let __v = t_171; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_173 = k_strata_verification_invariants_check_ten_4d769c2c_kc0b10688();
t_174 = k_strata_verification_invariants_check_ten_4d769c2c_ke6f7bcf1();
t_175 = k_strata_verification_invariants_result_b7e9dc69_u(t_173, t_174, x_128.f_0);
t_176 = { let mut __t = t_172; let __v = t_175; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_177 = k_strata_verification_invariants_check_ten_4d769c2c_k8bf4b88c();
t_178 = k_strata_verification_invariants_check_ten_4d769c2c_k1fdf557f();
t_179 = k_strata_verification_invariants_result_b7e9dc69_u(t_177, t_178, x_128.f_1);
t_180 = { let mut __t = t_176; let __v = t_179; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_181 = k_strata_verification_invariants_check_ten_4d769c2c_k74f69838();
t_182 = k_strata_verification_invariants_check_ten_4d769c2c_k2c3a274a();
t_183 = k_strata_verification_invariants_result_b7e9dc69_u(t_181, t_182, x_128.f_2);
t_184 = { let mut __t = t_180; let __v = t_183; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_185 = k_strata_verification_invariants_check_ten_4d769c2c_k99a95684();
t_186 = k_strata_verification_invariants_check_ten_4d769c2c_kbc08190c();
t_187 = k_strata_verification_invariants_result_b7e9dc69_u(t_185, t_186, x_128.f_3);
t_188 = { let mut __t = t_184; let __v = t_187; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_189 = k_strata_verification_invariants_check_ten_4d769c2c_k4d57580e();
t_190 = k_strata_verification_invariants_check_ten_4d769c2c_k570d743d();
t_191 = k_strata_verification_invariants_result_b7e9dc69_u(t_189, t_190, x_128.f_4);
t_192 = { let mut __t = t_188; let __v = t_191; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_193 = k_strata_verification_invariants_check_ten_4d769c2c_k9fefa656();
t_194 = k_strata_verification_invariants_check_ten_4d769c2c_ka4c10d35();
t_195 = k_strata_verification_invariants_result_b7e9dc69_u(t_193, t_194, x_166);
return { let mut __t = t_192; let __v = t_195; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
}

fn k_strata_verification_invariants_check_ten_4d769c2c_k02a9f70c__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k02a9f70c() -> Arc<String> { __nm_konst(4167776229867142614u64, "k_strata_verification_invariants_check_ten_4d769c2c_k02a9f70c", k_strata_verification_invariants_check_ten_4d769c2c_k02a9f70c__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k12291157__nm_init() -> Arc<String> {
return Arc::new(String::from(" has an id the counter has not reached ("));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k12291157() -> Arc<String> { __nm_konst(13543888084379884768u64, "k_strata_verification_invariants_check_ten_4d769c2c_k12291157", k_strata_verification_invariants_check_ten_4d769c2c_k12291157__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k145a5f71__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("the tenant has no owner")); __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k145a5f71() -> Arc<Vec<Arc<String>>> { __nm_konst(18004659768049171215u64, "k_strata_verification_invariants_check_ten_4d769c2c_k145a5f71", k_strata_verification_invariants_check_ten_4d769c2c_k145a5f71__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k1fdf557f__nm_init() -> Arc<String> {
return Arc::new(String::from("No two records share a value in a unique field"));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k1fdf557f() -> Arc<String> { __nm_konst(2005412770551058459u64, "k_strata_verification_invariants_check_ten_4d769c2c_k1fdf557f", k_strata_verification_invariants_check_ten_4d769c2c_k1fdf557f__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k2c3a274a__nm_init() -> Arc<String> {
return Arc::new(String::from("Every reference points at a record that exists"));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k2c3a274a() -> Arc<String> { __nm_konst(4469583640699359928u64, "k_strata_verification_invariants_check_ten_4d769c2c_k2c3a274a", k_strata_verification_invariants_check_ten_4d769c2c_k2c3a274a__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k3b16ed9e__nm_init() -> Arc<String> {
return Arc::new(String::from("schema_consistent"));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k3b16ed9e() -> Arc<String> { __nm_konst(16021679372319240170u64, "k_strata_verification_invariants_check_ten_4d769c2c_k3b16ed9e", k_strata_verification_invariants_check_ten_4d769c2c_k3b16ed9e__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k4868ea21__nm_init() -> Arc<Vec<Tstrata_verification_invariants_InvariantResult>> {
return Arc::new(Vec::<Tstrata_verification_invariants_InvariantResult>::new());
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k4868ea21() -> Arc<Vec<Tstrata_verification_invariants_InvariantResult>> { __nm_konst(12845664515426491845u64, "k_strata_verification_invariants_check_ten_4d769c2c_k4868ea21", k_strata_verification_invariants_check_ten_4d769c2c_k4868ea21__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k4a6caa1c__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C15) };
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k4a6caa1c() -> Tstrata_types_ErrorKind { __nm_konst(17625415549739132799u64, "k_strata_verification_invariants_check_ten_4d769c2c_k4a6caa1c", k_strata_verification_invariants_check_ten_4d769c2c_k4a6caa1c__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k4c93d03e__nm_init() -> Arc<String> {
return Arc::new(String::from(" holds undefined role "));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k4c93d03e() -> Arc<String> { __nm_konst(16475024836997219521u64, "k_strata_verification_invariants_check_ten_4d769c2c_k4c93d03e", k_strata_verification_invariants_check_ten_4d769c2c_k4c93d03e__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k4d57580e__nm_init() -> Arc<String> {
return Arc::new(String::from("records_placed"));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k4d57580e() -> Arc<String> { __nm_konst(16629229730666647614u64, "k_strata_verification_invariants_check_ten_4d769c2c_k4d57580e", k_strata_verification_invariants_check_ten_4d769c2c_k4d57580e__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k4d8d7ee6__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C13) };
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k4d8d7ee6() -> Tstrata_types_ErrorKind { __nm_konst(4335704454816441522u64, "k_strata_verification_invariants_check_ten_4d769c2c_k4d8d7ee6", k_strata_verification_invariants_check_ten_4d769c2c_k4d8d7ee6__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k570d743d__nm_init() -> Arc<String> {
return Arc::new(String::from("Every record is stored under its own object type and id, below the id counter"));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k570d743d() -> Arc<String> { __nm_konst(13269200999810813322u64, "k_strata_verification_invariants_check_ten_4d769c2c_k570d743d", k_strata_verification_invariants_check_ten_4d769c2c_k570d743d__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k688448b3__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k688448b3() -> Arc<Vec<Arc<String>>> { __nm_konst(17247939079642873759u64, "k_strata_verification_invariants_check_ten_4d769c2c_k688448b3", k_strata_verification_invariants_check_ten_4d769c2c_k688448b3__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k70ee8c50__nm_init() -> Arc<String> {
return Arc::new(String::from(" record(s) of undefined object type "));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k70ee8c50() -> Arc<String> { __nm_konst(1486549699543348748u64, "k_strata_verification_invariants_check_ten_4d769c2c_k70ee8c50", k_strata_verification_invariants_check_ten_4d769c2c_k70ee8c50__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k74f69838__nm_init() -> Arc<String> {
return Arc::new(String::from("references_resolve"));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k74f69838() -> Arc<String> { __nm_konst(2188865413977475938u64, "k_strata_verification_invariants_check_ten_4d769c2c_k74f69838", k_strata_verification_invariants_check_ten_4d769c2c_k74f69838__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k775d84eb__nm_init() -> Arc<String> {
return Arc::new(String::from(" ("));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k775d84eb() -> Arc<String> { __nm_konst(15726015747658889793u64, "k_strata_verification_invariants_check_ten_4d769c2c_k775d84eb", k_strata_verification_invariants_check_ten_4d769c2c_k775d84eb__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k82394543__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k82394543() -> Arc<String> { __nm_konst(15964090537664486711u64, "k_strata_verification_invariants_check_ten_4d769c2c_k82394543", k_strata_verification_invariants_check_ten_4d769c2c_k82394543__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k8bf4b88c__nm_init() -> Arc<String> {
return Arc::new(String::from("unique_fields"));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k8bf4b88c() -> Arc<String> { __nm_konst(8334593058399190773u64, "k_strata_verification_invariants_check_ten_4d769c2c_k8bf4b88c", k_strata_verification_invariants_check_ten_4d769c2c_k8bf4b88c__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k99a95684__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow_states"));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k99a95684() -> Arc<String> { __nm_konst(8834963688085973718u64, "k_strata_verification_invariants_check_ten_4d769c2c_k99a95684", k_strata_verification_invariants_check_ten_4d769c2c_k99a95684__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_k9fefa656__nm_init() -> Arc<String> {
return Arc::new(String::from("membership"));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_k9fefa656() -> Arc<String> { __nm_konst(17958810574219625219u64, "k_strata_verification_invariants_check_ten_4d769c2c_k9fefa656", k_strata_verification_invariants_check_ten_4d769c2c_k9fefa656__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_ka4c10d35__nm_init() -> Arc<String> {
return Arc::new(String::from("The tenant has an owner and every member holds only defined roles"));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_ka4c10d35() -> Arc<String> { __nm_konst(5224850775226186061u64, "k_strata_verification_invariants_check_ten_4d769c2c_ka4c10d35", k_strata_verification_invariants_check_ten_4d769c2c_ka4c10d35__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_ka50873c3__nm_init() -> Tstd_Tuple5_53b93f5a {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = Arc::new(Vec::<Arc<String>>::new());
t_2 = Arc::new(Vec::<Arc<String>>::new());
t_3 = Arc::new(Vec::<Arc<String>>::new());
t_4 = Arc::new(Vec::<Arc<String>>::new());
return Tstd_Tuple5_53b93f5a { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4 };
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_ka50873c3() -> Tstd_Tuple5_53b93f5a { __nm_konst(11119108403903063765u64, "k_strata_verification_invariants_check_ten_4d769c2c_ka50873c3", k_strata_verification_invariants_check_ten_4d769c2c_ka50873c3__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_kb415410e__nm_init() -> Arc<String> {
return Arc::new(String::from("The schema refers only to things it defines"));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_kb415410e() -> Arc<String> { __nm_konst(15435787016273322160u64, "k_strata_verification_invariants_check_ten_4d769c2c_kb415410e", k_strata_verification_invariants_check_ten_4d769c2c_kb415410e__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_kb5098448__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_kb5098448() -> Tstd_Option_f8e46209 { __nm_konst(16469955145290121171u64, "k_strata_verification_invariants_check_ten_4d769c2c_kb5098448", k_strata_verification_invariants_check_ten_4d769c2c_kb5098448__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_kb9128a8b__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C12) };
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_kb9128a8b() -> Tstrata_types_ErrorKind { __nm_konst(4840894087810240457u64, "k_strata_verification_invariants_check_ten_4d769c2c_kb9128a8b", k_strata_verification_invariants_check_ten_4d769c2c_kb9128a8b__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_kbc08190c__nm_init() -> Arc<String> {
return Arc::new(String::from("Every workflow field holds one of its workflow's states"));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_kbc08190c() -> Arc<String> { __nm_konst(12076068333564619556u64, "k_strata_verification_invariants_check_ten_4d769c2c_kbc08190c", k_strata_verification_invariants_check_ten_4d769c2c_kbc08190c__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_kbe1ca70c__nm_init() -> Arc<String> {
return Arc::new(String::from("/"));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_kbe1ca70c() -> Arc<String> { __nm_konst(2653531530529077676u64, "k_strata_verification_invariants_check_ten_4d769c2c_kbe1ca70c", k_strata_verification_invariants_check_ten_4d769c2c_kbe1ca70c__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_kc0b10688__nm_init() -> Arc<String> {
return Arc::new(String::from("records_conform"));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_kc0b10688() -> Arc<String> { __nm_konst(17764080946279874281u64, "k_strata_verification_invariants_check_ten_4d769c2c_kc0b10688", k_strata_verification_invariants_check_ten_4d769c2c_kc0b10688__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_kd8a53eae__nm_init() -> Tstrata_types_Principal {
return Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_kd8a53eae() -> Tstrata_types_Principal { __nm_konst(17419802027261131971u64, "k_strata_verification_invariants_check_ten_4d769c2c_kd8a53eae", k_strata_verification_invariants_check_ten_4d769c2c_kd8a53eae__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_ke63f985a__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a member with no role"));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_ke63f985a() -> Arc<String> { __nm_konst(2366439547488806450u64, "k_strata_verification_invariants_check_ten_4d769c2c_ke63f985a", k_strata_verification_invariants_check_ten_4d769c2c_ke63f985a__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_ke6f7bcf1__nm_init() -> Arc<String> {
return Arc::new(String::from("Every record has only known fields, of the right type, with required fields present and every constraint satisfied"));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_ke6f7bcf1() -> Arc<String> { __nm_konst(43524945081536450u64, "k_strata_verification_invariants_check_ten_4d769c2c_ke6f7bcf1", k_strata_verification_invariants_check_ten_4d769c2c_ke6f7bcf1__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_kefb84a99__nm_init() -> Arc<String> {
return Arc::new(String::from(" is stored under the wrong key"));
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_kefb84a99() -> Arc<String> { __nm_konst(11696742000322310897u64, "k_strata_verification_invariants_check_ten_4d769c2c_kefb84a99", k_strata_verification_invariants_check_ten_4d769c2c_kefb84a99__nm_init) }

fn k_strata_verification_invariants_check_ten_4d769c2c_kff32adf3__nm_init() -> Tstrata_types_Coverage {
return Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) };
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_kff32adf3() -> Tstrata_types_Coverage { __nm_konst(10704773417631968175u64, "k_strata_verification_invariants_check_ten_4d769c2c_kff32adf3", k_strata_verification_invariants_check_ten_4d769c2c_kff32adf3__nm_init) }

pub fn k_strata_verification_invariants_check_ten_4d769c2c_l_129(mut a0: Tstd_Set_a4e5261e) -> u8 {
let mut t_130: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_131: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
t_130 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_131 = k_strata_kernel_types_owner_role_01c29659(0u8);
return k_std_set_has_4580e789_u(t_130, a0, t_131);
}

pub fn k_strata_verification_invariants_check_wor_2be0ea66(mut a0: Tstrata_kernel_world_World) -> Arc<Vec<Tstrata_verification_invariants_InvariantResult>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_cd5cfc42>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_25b0533c = Tstd_Tuple2_25b0533c::__nm_zero();
let mut t_2: Tstd_Tuple2_25b0533c = Tstd_Tuple2_25b0533c::__nm_zero();
let mut t_3: Tstd_Tuple2_cd5cfc42 = Tstd_Tuple2_cd5cfc42::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut x_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut r_18: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_19: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_22: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
let mut t_23: u64 = 0u64;
let mut t_24: u64 = 0u64;
let mut t_30: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut x_35: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_38: Arc<dyn Fn(Tstrata_verification_invariants_InvariantResult) -> u8> = (Arc::new(|_p0: Tstrata_verification_invariants_InvariantResult| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_verification_invariants_InvariantResult) -> u8>);
let mut x_39: u8 = 0u8;
let mut t_57: Arc<dyn Fn(Tstrata_verification_invariants_InvariantResult) -> Tstrata_verification_invariants_InvariantResult> = (Arc::new(|_p0: Tstrata_verification_invariants_InvariantResult| -> Tstrata_verification_invariants_InvariantResult { __nm_trap() }) as Arc<dyn Fn(Tstrata_verification_invariants_InvariantResult) -> Tstrata_verification_invariants_InvariantResult>);
let mut t_58: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_59: u64 = 0u64;
let mut t_60: u64 = 0u64;
let mut t_62: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
let mut r_63: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut x_64: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut x_65: Tstd_Tuple2_25b0533c = Tstd_Tuple2_25b0533c::__nm_zero();
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
t_0 = k_std_map_entries_304afdd2(a0.f_0);
t_1 = k_strata_verification_invariants_check_wor_2be0ea66_k17aa9804();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.verification.invariants.check_world");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
x_7 = t_3.f_0.f_0.clone();
t_8 = t_3.f_1.f_0.clone();
x_9 = t_8.f_0;
t_10 = t_3.f_1.f_0.clone();
t_11 = k_strata_types_TenantId_eq_dc38ce95_u(t_10, t_3.f_0);
t_12 = ((t_11) ^ (1u8));
if (t_12) != 0 {
t_13 = k_strata_verification_invariants_check_wor_2be0ea66_k3f302d3b();
t_14 = __nm_cat(t_13, &*{x_9});
t_15 = k_strata_verification_invariants_check_wor_2be0ea66_k4e3fbe28();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = __nm_cat(t_16, &*{x_7.clone()});
r_18 = { let mut __t = t_2.f_1; let __v = t_17; __nm_push("strata.verification.invariants.check_world", &mut __t, __v); __t };
} else {
r_18 = t_2.f_1;
}
x_19 = r_18;
t_20 = k_strata_verification_invariants_check_ten_4d769c2c(t_3.f_1);
t_21 = t_2.f_0;
t_23 = 0u64;
t_24 = (t_20.len() as u64);
'l_L_25: loop {
__nm_tick("strata.verification.invariants.check_world");
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = t_20[__nm_ix(t_23)].clone();
t_30 = { let __c0 = x_7.clone(); (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_verification_invariants_check_wor_2be0ea66_l_26(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_31 = Arc::new(Vec::<Arc<String>>::new());
t_32 = 0u64;
t_33 = (t_22.f_3.len() as u64);
'l_L_34: loop {
__nm_tick("strata.verification.invariants.check_world");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
{ let __v = (&*(t_30.clone()))(t_22.f_3[__nm_ix(t_32)].clone()); __nm_push("strata.verification.invariants.check_world", &mut t_31, __v); }
t_32 = (t_32).wrapping_add(1u64);
}
x_35 = t_31;
t_38 = { let __c0 = t_22.f_0.clone(); (Arc::new(move |_a0: Tstrata_verification_invariants_InvariantResult| -> u8 { k_strata_verification_invariants_check_wor_2be0ea66_l_36(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_verification_invariants_InvariantResult) -> u8>) };
x_39 = k_std_array_any_03769a73_u(t_38, t_21.clone());
if (x_39) != 0 {
t_57 = { let __c0 = t_22.f_0; let __c1 = t_22.f_2; let __c2 = x_35; let __c3 = t_22.f_4; (Arc::new(move |_a0: Tstrata_verification_invariants_InvariantResult| -> Tstrata_verification_invariants_InvariantResult { k_strata_verification_invariants_check_wor_2be0ea66_l_40(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_verification_invariants_InvariantResult) -> Tstrata_verification_invariants_InvariantResult>) };
t_58 = Arc::new(Vec::<Tstrata_verification_invariants_InvariantResult>::new());
t_59 = 0u64;
t_60 = (t_21.len() as u64);
'l_L_61: loop {
__nm_tick("strata.verification.invariants.check_world");
if ((((t_59) >= (t_60)) as u8)) != 0 {
break 'l_L_61;
} else {
}
{ let __v = (&*(t_57.clone()))(t_21[__nm_ix(t_59)].clone()); __nm_push("strata.verification.invariants.check_world", &mut t_58, __v); }
t_59 = (t_59).wrapping_add(1u64);
}
r_63 = t_58;
} else {
t_62 = Tstrata_verification_invariants_InvariantResult { f_0: t_22.f_0, f_1: t_22.f_1, f_2: t_22.f_2, f_3: x_35, f_4: t_22.f_4, f_5: t_22.f_5 };
r_63 = { let mut __t = t_21; let __v = t_62; __nm_push("strata.verification.invariants.check_world", &mut __t, __v); __t };
}
t_21 = r_63;
t_23 = (t_23).wrapping_add(1u64);
}
x_64 = t_21;
t_2 = Tstd_Tuple2_25b0533c { f_0: x_64, f_1: x_19 };
t_4 = (t_4).wrapping_add(1u64);
}
x_65 = t_2;
t_66 = k_strata_verification_invariants_check_wor_2be0ea66_kd4b94be5();
t_67 = k_strata_verification_invariants_check_wor_2be0ea66_ke1453cc5();
t_68 = k_strata_verification_invariants_result_b7e9dc69_u(t_66, t_67, x_65.f_1);
return { let mut __t = x_65.f_0; let __v = t_68; __nm_push("strata.verification.invariants.check_world", &mut __t, __v); __t };
}

fn k_strata_verification_invariants_check_wor_2be0ea66_k17aa9804__nm_init() -> Tstd_Tuple2_25b0533c {
let mut t_0: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_verification_invariants_InvariantResult>::new());
t_1 = Arc::new(Vec::<Arc<String>>::new());
return Tstd_Tuple2_25b0533c { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_verification_invariants_check_wor_2be0ea66_k17aa9804() -> Tstd_Tuple2_25b0533c { __nm_konst(11913455082041836434u64, "k_strata_verification_invariants_check_wor_2be0ea66_k17aa9804", k_strata_verification_invariants_check_wor_2be0ea66_k17aa9804__nm_init) }

fn k_strata_verification_invariants_check_wor_2be0ea66_k20d8bd50__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_verification_invariants_check_wor_2be0ea66_k20d8bd50() -> Arc<String> { __nm_konst(12178220441109880873u64, "k_strata_verification_invariants_check_wor_2be0ea66_k20d8bd50", k_strata_verification_invariants_check_wor_2be0ea66_k20d8bd50__nm_init) }

fn k_strata_verification_invariants_check_wor_2be0ea66_k3f302d3b__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant "));
}

pub fn k_strata_verification_invariants_check_wor_2be0ea66_k3f302d3b() -> Arc<String> { __nm_konst(17579807083621891464u64, "k_strata_verification_invariants_check_wor_2be0ea66_k3f302d3b", k_strata_verification_invariants_check_wor_2be0ea66_k3f302d3b__nm_init) }

fn k_strata_verification_invariants_check_wor_2be0ea66_k4e3fbe28__nm_init() -> Arc<String> {
return Arc::new(String::from(" is stored under "));
}

pub fn k_strata_verification_invariants_check_wor_2be0ea66_k4e3fbe28() -> Arc<String> { __nm_konst(10491706549931659304u64, "k_strata_verification_invariants_check_wor_2be0ea66_k4e3fbe28", k_strata_verification_invariants_check_wor_2be0ea66_k4e3fbe28__nm_init) }

fn k_strata_verification_invariants_check_wor_2be0ea66_kd4b94be5__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant_ownership"));
}

pub fn k_strata_verification_invariants_check_wor_2be0ea66_kd4b94be5() -> Arc<String> { __nm_konst(6314130550502143298u64, "k_strata_verification_invariants_check_wor_2be0ea66_kd4b94be5", k_strata_verification_invariants_check_wor_2be0ea66_kd4b94be5__nm_init) }

fn k_strata_verification_invariants_check_wor_2be0ea66_ke1453cc5__nm_init() -> Arc<String> {
return Arc::new(String::from("Every tenant's state is stored under that tenant's id"));
}

pub fn k_strata_verification_invariants_check_wor_2be0ea66_ke1453cc5() -> Arc<String> { __nm_konst(11527494799351131374u64, "k_strata_verification_invariants_check_wor_2be0ea66_ke1453cc5", k_strata_verification_invariants_check_wor_2be0ea66_ke1453cc5__nm_init) }

pub fn k_strata_verification_invariants_check_wor_2be0ea66_l_26(mut cp_27: Arc<String>, mut a0: Arc<String>) -> Arc<String> {
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
t_28 = k_strata_verification_invariants_check_wor_2be0ea66_k20d8bd50();
t_29 = __nm_cat(cp_27, &*{t_28});
return __nm_cat(t_29, &*{a0});
}

pub fn k_strata_verification_invariants_check_wor_2be0ea66_l_36(mut cp_37: Arc<String>, mut a0: Tstrata_verification_invariants_InvariantResult) -> u8 {
return __nm_seq(&*{a0.f_0}, &*{cp_37});
}

pub fn k_strata_verification_invariants_check_wor_2be0ea66_l_40(mut cp_41: Arc<String>, mut cp_43: u8, mut cp_45: Arc<Vec<Arc<String>>>, mut cp_54: Big, mut a0: Tstrata_verification_invariants_InvariantResult) -> Tstrata_verification_invariants_InvariantResult {
let mut t_42: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut x_46: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut t_50: u8 = 0u8;
let mut r_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_55: Big = Big::default();
let mut r_56: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
t_42 = __nm_seq(&*{a0.f_0.clone()}, &*{cp_41});
if (t_42) != 0 {
t_44 = ((a0.f_2) & (cp_43));
x_46 = k_std_array_concat_2da9cacc_u(a0.f_3, cp_45);
t_47 = Big::S(0i64);
t_48 = __nm_bofu((((x_46.len() as u64)) as u128));
t_49 = Big::S(20i64);
t_50 = __nm_blt(t_48, t_49);
if (t_50) != 0 {
r_51 = __nm_bofu((((x_46.len() as u64)) as u128));
} else {
r_51 = Big::S(20i64);
}
t_52 = __nm_bofu((((x_46.len() as u64)) as u128));
if (((__nm_blt(t_47.clone(), Big::S(0i64))) | (((__nm_blt(r_51.clone(), Big::S(0i64))) | (((__nm_blt(t_52.clone(), t_47.clone())) | (__nm_blt(__nm_bsub(t_52.clone(), t_47.clone()), r_51.clone())))))))) != 0 {
__nm_fail("strata.verification.invariants.check_world", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_53 = __nm_arr_slice("strata.verification.invariants.check_world", x_46, ((__nm_btos(t_47)) as u64), ((__nm_btos(r_51)) as u64));
t_55 = __nm_badd(a0.f_4, cp_54);
r_56 = Tstrata_verification_invariants_InvariantResult { f_0: a0.f_0, f_1: a0.f_1, f_2: t_44, f_3: t_53, f_4: t_55, f_5: a0.f_5 };
} else {
r_56 = a0;
}
return r_56;
}

pub fn k_strata_verification_invariants_result_b7e9dc69_u(mut a0: Arc<String>, mut a1: Arc<String>, mut a2: Arc<Vec<Arc<String>>>) -> Tstrata_verification_invariants_InvariantResult {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut r_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_9: Tstrata_verification_evidence_Class = Tstrata_verification_evidence_Class::__nm_zero();
x_0 = __nm_bofu((((a2.len() as u64)) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(x_0.clone(), t_1);
t_3 = Big::S(0i64);
t_4 = Big::S(20i64);
t_5 = __nm_blt(x_0.clone(), t_4);
if (t_5) != 0 {
r_6 = x_0.clone();
} else {
r_6 = Big::S(20i64);
}
t_7 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (((__nm_blt(r_6.clone(), Big::S(0i64))) | (((__nm_blt(t_7.clone(), t_3.clone())) | (__nm_blt(__nm_bsub(t_7.clone(), t_3.clone()), r_6.clone())))))))) != 0 {
__nm_fail("strata.verification.invariants.result", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_8 = __nm_arr_slice("strata.verification.invariants.result", a2, ((__nm_btos(t_3)) as u64), ((__nm_btos(r_6)) as u64));
t_9 = k_strata_verification_invariants_result_b7e9dc69_u_kb37dcd1e();
return Tstrata_verification_invariants_InvariantResult { f_0: a0, f_1: a1, f_2: t_2, f_3: t_8, f_4: x_0, f_5: t_9 };
}

fn k_strata_verification_invariants_result_b7e9dc69_u_kb37dcd1e__nm_init() -> Tstrata_verification_evidence_Class {
return Tstrata_verification_evidence_Class { v: Arc::new(__nm_Tstrata_verification_evidence_Class::C1) };
}

pub fn k_strata_verification_invariants_result_b7e9dc69_u_kb37dcd1e() -> Tstrata_verification_evidence_Class { __nm_konst(16611308363262032705u64, "k_strata_verification_invariants_result_b7e9dc69_u_kb37dcd1e", k_strata_verification_invariants_result_b7e9dc69_u_kb37dcd1e__nm_init) }

