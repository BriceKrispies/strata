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
use nmv_std_char_cyc_5::*;
use nmv_std_char_cyc_6::*;
use nmv_std_char_cyc_7::*;
use nmv_std_char_cyc_8::*;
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
use nmv_strata_kernel_aggregates::*;
use nmv_strata_kernel_append_only::*;
use nmv_strata_kernel_approvals::*;
use nmv_strata_kernel_automation::*;
use nmv_strata_kernel_blocks::*;
use nmv_strata_kernel_canon::*;
use nmv_strata_kernel_capabilities::*;
use nmv_strata_kernel_debug_cyc_1::*;
use nmv_strata_kernel_debug_cyc_2::*;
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
pub f_1: Arc<Vec<Arc<str>>>,
}

impl Tstd_Tuple2_25b0533c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_25b0533c { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_verification_invariants_InvariantResult {
pub f_0: Arc<str>,
pub f_1: Arc<str>,
pub f_2: u8,
pub f_3: Arc<Vec<Arc<str>>>,
pub f_4: Big,
pub f_5: Tstrata_verification_evidence_Class,
}

impl Tstrata_verification_invariants_InvariantResult {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_verification_invariants_InvariantResult { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from(""), f_2: 0u8, f_3: Arc::new(Vec::new()), f_4: Big::default(), f_5: Tstrata_verification_evidence_Class { v: Arc::new(__nm_Tstrata_verification_evidence_Class::C0) } } }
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
let mut t_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_3: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_4: Arc<Vec<Tstd_Tuple2_f2b70a2f>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut t_11: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut t_12: Tstd_Tuple2_f2b70a2f = Tstd_Tuple2_f2b70a2f::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_17: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_19: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_20: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_21: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_22: Big = Big::default();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_29: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_30: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_31: Arc<Vec<Tstd_Tuple2_6f32a235>> = Arc::new(Vec::new());
let mut t_32: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut t_33: Tstd_Tuple2_6f32a235 = Tstd_Tuple2_6f32a235::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut t_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_40: u64 = 0u64;
let mut t_41: Big = Big::default();
let mut x_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut x_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_46: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_47: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_48: u8 = 0u8;
let mut t_49: u8 = 0u8;
let mut t_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut t_55: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_56: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_57: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_58: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_62: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_64: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_65: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_66: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_67: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut x_68: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut t_69: u64 = 0u64;
let mut t_70: u8 = 0u8;
let mut t_71: u8 = 0u8;
let mut t_72: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_73: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_74: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_75: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_76: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: u64 = 0u64;
let mut t_79: Big = Big::default();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_84: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_85: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_86: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_87: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_88: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_89: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut x_90: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut t_91: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_92: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_93: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_94: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_95: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_96: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_97: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_98: Arc<Vec<Tstrata_kernel_rules_Failure>> = Arc::new(Vec::new());
let mut t_99: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut t_100: Tstrata_kernel_rules_Failure = Tstrata_kernel_rules_Failure::__nm_zero();
let mut t_101: u64 = 0u64;
let mut t_102: u64 = 0u64;
let mut t_104: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_105: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_106: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_107: u8 = 0u8;
let mut t_108: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_109: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_118: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_119: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_120: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_121: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_122: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_123: u8 = 0u8;
let mut t_124: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_125: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_126: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_135: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_136: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_137: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_138: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_139: u8 = 0u8;
let mut t_140: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_141: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_142: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_143: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_152: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_153: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_162: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_163: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_164: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_165: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_166: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut r_167: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut r_168: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut v_169: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_170: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut t_174: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_175: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut r_176: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut x_177: Tstd_Tuple5_53b93f5a = Tstd_Tuple5_53b93f5a::__nm_zero();
let mut t_181: Arc<dyn Fn(Tstd_Set_a4e5261e) -> u8> = (Arc::new(|_p0: Tstd_Set_a4e5261e| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_a4e5261e) -> u8>);
let mut t_182: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_183: Arc<Vec<Tstd_Set_a4e5261e>> = Arc::new(Vec::new());
let mut t_184: u8 = 0u8;
let mut t_185: u8 = 0u8;
let mut t_186: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_187: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_188: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_189: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_190: Arc<Vec<Tstd_Tuple2_2e9cfd43>> = Arc::new(Vec::new());
let mut t_191: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_192: Tstd_Tuple2_2e9cfd43 = Tstd_Tuple2_2e9cfd43::__nm_zero();
let mut t_193: u64 = 0u64;
let mut t_194: u64 = 0u64;
let mut t_196: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_199: Big = Big::default();
let mut t_200: Big = Big::default();
let mut t_201: u8 = 0u8;
let mut t_202: Arc<str> = Arc::<str>::from("");
let mut r_203: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_204: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_205: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_206: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_207: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_208: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_209: u64 = 0u64;
let mut t_210: u64 = 0u64;
let mut t_212: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_213: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_214: u8 = 0u8;
let mut t_215: u8 = 0u8;
let mut t_216: Arc<str> = Arc::<str>::from("");
let mut t_217: Arc<str> = Arc::<str>::from("");
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut r_219: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_220: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_221: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_222: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_223: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_224: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
let mut t_225: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_226: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_227: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
let mut t_228: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_229: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_230: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
let mut t_231: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_232: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_233: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
let mut t_234: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_235: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_236: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
let mut t_237: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_238: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_239: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
let mut t_240: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_241: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
t_0 = Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) };
x_1 = Tstrata_kernel_rules_Lookup { f_0: a0.clone(), f_1: t_0 };
t_2 = a0.f_5.clone();
t_3 = a0.f_7.clone();
t_4 = k_std_map_entries_0156a372(t_3);
t_5 = Arc::new(Vec::<Arc<str>>::new());
t_6 = Arc::new(Vec::<Arc<str>>::new());
t_7 = Arc::new(Vec::<Arc<str>>::new());
t_8 = Arc::new(Vec::<Arc<str>>::new());
t_9 = Arc::new(Vec::<Arc<str>>::new());
t_10 = Tstd_Tuple5_53b93f5a { f_0: t_5, f_1: t_6, f_2: t_7, f_3: t_8, f_4: t_9 };
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_4.len() as u64);
'l_L_15: loop {
__nm_tick("strata.verification.invariants.check_tenant");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_4[__nm_ix(t_13)].clone();
t_16 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_17 = t_2.f_1.clone();
t_18 = t_12.f_0.clone();
t_19 = k_std_map_get_72d7be2b_u(t_16, t_17, t_18);
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_20 = t_11.f_4.clone();
t_21 = t_12.f_1.clone();
t_22 = k_std_map_size_83c467e1(t_21);
t_23 = __nm_bdec(t_22);
t_24 = __nm_cat(&*(t_23), &*(Arc::<str>::from(" record(s) of undefined object type ")));
t_25 = t_12.f_0.clone();
t_26 = t_25.f_0.clone();
t_27 = __nm_cat(&*(t_24), &*(t_26));
t_28 = { let mut __t = t_20; let __v = t_27; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_176 = Tstd_Tuple5_53b93f5a { f_4: t_28, ..t_11 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_29 = __f0.clone();
t_30 = t_12.f_1.clone();
t_31 = k_std_map_entries_3e431efe(t_30);
t_32 = t_11;
t_34 = 0u64;
t_35 = (t_31.len() as u64);
'l_L_36: loop {
__nm_tick("strata.verification.invariants.check_tenant");
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_31[__nm_ix(t_34)].clone();
t_37 = t_12.f_0.clone();
x_38 = t_37.f_0.clone();
t_39 = t_33.f_0.clone();
x_40 = t_39.f_0.clone();
t_41 = __nm_bofu(((x_40) as u128));
x_42 = __nm_bdec(t_41);
t_43 = __nm_cat(&*(x_38), &*(Arc::<str>::from("/")));
x_44 = __nm_cat(&*(t_43), &*(x_42));
t_45 = t_33.f_1.clone();
t_46 = t_45.f_0.clone();
t_47 = t_33.f_0.clone();
t_48 = k_strata_types_RecordId_eq_5262f089_u(t_46, t_47);
t_49 = ((t_48) ^ (1u8));
t_50 = t_45.f_1.clone();
t_51 = t_12.f_0.clone();
t_52 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_50, t_51);
t_53 = ((t_52) ^ (1u8));
t_54 = ((t_49) | (t_53));
if (t_54) != 0 {
t_55 = t_32.f_0.clone();
t_56 = t_32.f_1.clone();
t_57 = t_32.f_2.clone();
t_58 = t_32.f_3.clone();
t_59 = t_32.f_4.clone();
t_60 = __nm_cat(&*(x_44.clone()), &*(Arc::<str>::from(" is stored under the wrong key")));
t_61 = { let mut __t = t_59; let __v = t_60; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_67 = Tstd_Tuple5_53b93f5a { f_0: t_55, f_1: t_56, f_2: t_57, f_3: t_58, f_4: t_61 };
} else {
t_62 = t_32.f_0.clone();
t_63 = t_32.f_1.clone();
t_64 = t_32.f_2.clone();
t_65 = t_32.f_3.clone();
t_66 = t_32.f_4.clone();
r_67 = Tstd_Tuple5_53b93f5a { f_0: t_62, f_1: t_63, f_2: t_64, f_3: t_65, f_4: t_66 };
}
x_68 = r_67;
t_69 = a0.f_3.clone();
t_70 = (((x_40) < (t_69)) as u8);
t_71 = ((t_70) ^ (1u8));
if (t_71) != 0 {
t_72 = x_68.f_0.clone();
t_73 = x_68.f_1.clone();
t_74 = x_68.f_2.clone();
t_75 = x_68.f_3.clone();
t_76 = x_68.f_4.clone();
t_77 = __nm_cat(&*(x_44.clone()), &*(Arc::<str>::from(" has an id the counter has not reached (")));
t_78 = a0.f_3.clone();
t_79 = __nm_bofu(((t_78) as u128));
t_80 = __nm_bdec(t_79);
t_81 = __nm_cat(&*(t_77), &*(t_80));
t_82 = __nm_cat(&*(t_81), &*(Arc::<str>::from(")")));
t_83 = { let mut __t = t_76; let __v = t_82; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_89 = Tstd_Tuple5_53b93f5a { f_0: t_72, f_1: t_73, f_2: t_74, f_3: t_75, f_4: t_83 };
} else {
t_84 = x_68.f_0.clone();
t_85 = x_68.f_1.clone();
t_86 = x_68.f_2.clone();
t_87 = x_68.f_3.clone();
t_88 = x_68.f_4.clone();
r_89 = Tstd_Tuple5_53b93f5a { f_0: t_84, f_1: t_85, f_2: t_86, f_3: t_87, f_4: t_88 };
}
x_90 = r_89;
t_91 = a0.f_5.clone();
t_92 = t_33.f_1.clone();
t_93 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_94 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
t_95 = t_45.f_5.clone();
x_96 = k_strata_kernel_rules_validate_record_0aafab07_u(x_1.clone(), t_91, v_29.clone(), t_92, t_93, t_94, t_95);
{ let __nm_s = x_96;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_97 = __f0.clone();
t_98 = v_97.f_1.clone();
t_99 = x_90;
t_101 = 0u64;
t_102 = (t_98.len() as u64);
'l_L_103: loop {
__nm_tick("strata.verification.invariants.check_tenant");
if ((((t_101) >= (t_102)) as u8)) != 0 {
break 'l_L_103;
} else {
}
t_100 = t_98[__nm_ix(t_101)].clone();
t_104 = t_100.f_0.clone();
t_105 = t_100.f_1.clone();
t_106 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C12) };
t_107 = k_strata_types_ErrorKind_eq_2f326402_u(t_105, t_106);
if (t_107) != 0 {
t_108 = t_99.f_0.clone();
t_109 = t_99.f_1.clone();
t_110 = __nm_cat(&*(x_44.clone()), &*(Arc::<str>::from(": ")));
t_111 = t_104.f_0.clone();
t_112 = __nm_cat(&*(t_110), &*(t_111));
t_113 = __nm_cat(&*(t_112), &*(Arc::<str>::from(" (")));
t_114 = t_104.f_2.clone();
t_115 = __nm_cat(&*(t_113), &*(t_114));
t_116 = __nm_cat(&*(t_115), &*(Arc::<str>::from(")")));
t_117 = { let mut __t = t_109; let __v = t_116; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_118 = t_99.f_2.clone();
t_119 = t_99.f_3.clone();
t_120 = t_99.f_4.clone();
r_168 = Tstd_Tuple5_53b93f5a { f_0: t_108, f_1: t_117, f_2: t_118, f_3: t_119, f_4: t_120 };
} else {
t_121 = t_100.f_1.clone();
t_122 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C13) };
t_123 = k_strata_types_ErrorKind_eq_2f326402_u(t_121, t_122);
if (t_123) != 0 {
t_124 = t_99.f_0.clone();
t_125 = t_99.f_1.clone();
t_126 = t_99.f_2.clone();
t_127 = __nm_cat(&*(x_44.clone()), &*(Arc::<str>::from(": ")));
t_128 = t_104.f_0.clone();
t_129 = __nm_cat(&*(t_127), &*(t_128));
t_130 = __nm_cat(&*(t_129), &*(Arc::<str>::from(" (")));
t_131 = t_104.f_2.clone();
t_132 = __nm_cat(&*(t_130), &*(t_131));
t_133 = __nm_cat(&*(t_132), &*(Arc::<str>::from(")")));
t_134 = { let mut __t = t_126; let __v = t_133; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_135 = t_99.f_3.clone();
t_136 = t_99.f_4.clone();
r_167 = Tstd_Tuple5_53b93f5a { f_0: t_124, f_1: t_125, f_2: t_134, f_3: t_135, f_4: t_136 };
} else {
t_137 = t_100.f_1.clone();
t_138 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C15) };
t_139 = k_strata_types_ErrorKind_eq_2f326402_u(t_137, t_138);
if (t_139) != 0 {
t_140 = t_99.f_0.clone();
t_141 = t_99.f_1.clone();
t_142 = t_99.f_2.clone();
t_143 = t_99.f_3.clone();
t_144 = __nm_cat(&*(x_44.clone()), &*(Arc::<str>::from(": ")));
t_145 = t_104.f_0.clone();
t_146 = __nm_cat(&*(t_144), &*(t_145));
t_147 = __nm_cat(&*(t_146), &*(Arc::<str>::from(" (")));
t_148 = t_104.f_2.clone();
t_149 = __nm_cat(&*(t_147), &*(t_148));
t_150 = __nm_cat(&*(t_149), &*(Arc::<str>::from(")")));
t_151 = { let mut __t = t_143; let __v = t_150; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_152 = t_99.f_4.clone();
r_166 = Tstd_Tuple5_53b93f5a { f_0: t_140, f_1: t_141, f_2: t_142, f_3: t_151, f_4: t_152 };
} else {
t_153 = t_99.f_0.clone();
t_154 = __nm_cat(&*(x_44.clone()), &*(Arc::<str>::from(": ")));
t_155 = t_104.f_0.clone();
t_156 = __nm_cat(&*(t_154), &*(t_155));
t_157 = __nm_cat(&*(t_156), &*(Arc::<str>::from(" (")));
t_158 = t_104.f_2.clone();
t_159 = __nm_cat(&*(t_157), &*(t_158));
t_160 = __nm_cat(&*(t_159), &*(Arc::<str>::from(")")));
t_161 = { let mut __t = t_153; let __v = t_160; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_162 = t_99.f_1.clone();
t_163 = t_99.f_2.clone();
t_164 = t_99.f_3.clone();
t_165 = t_99.f_4.clone();
r_166 = Tstd_Tuple5_53b93f5a { f_0: t_161, f_1: t_162, f_2: t_163, f_3: t_164, f_4: t_165 };
}
r_167 = r_166;
}
r_168 = r_167;
}
t_99 = r_168;
t_101 = (t_101).wrapping_add(1u64);
}
r_175 = t_99;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_169 = __f0.clone();
t_170 = x_90.f_0.clone();
t_171 = __nm_cat(&*(x_44), &*(Arc::<str>::from(": ")));
t_172 = k_strata_kernel_intent_DomainError_describ_6f64c79e(v_169);
t_173 = __nm_cat(&*(t_171), &*(t_172));
t_174 = { let mut __t = t_170; let __v = t_173; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
r_175 = Tstd_Tuple5_53b93f5a { f_0: t_174, ..x_90 };
}
_ => {
__nm_trap();
}
}
}
t_32 = r_175;
t_34 = (t_34).wrapping_add(1u64);
}
r_176 = t_32;
}
_ => {
__nm_trap();
}
}
}
t_11 = r_176;
t_13 = (t_13).wrapping_add(1u64);
}
x_177 = t_11;
t_181 = { (Arc::new(move |_a0: Tstd_Set_a4e5261e| -> u8 { k_strata_verification_invariants_check_ten_4d769c2c_l_178(_a0) }) as Arc<dyn Fn(Tstd_Set_a4e5261e) -> u8>) };
t_182 = a0.f_6.clone();
t_183 = k_std_map_values_87b83d1c(t_182);
t_184 = k_std_array_any_bc66c06f_u(t_181, t_183);
t_185 = ((t_184) ^ (1u8));
if (t_185) != 0 {
t_186 = Arc::new(Vec::<Arc<str>>::new());
r_187 = { let mut __t = t_186; let __v = Arc::<str>::from("the tenant has no owner"); __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
} else {
r_187 = Arc::new(Vec::<Arc<str>>::new());
}
x_188 = r_187;
t_189 = a0.f_6.clone();
t_190 = k_std_map_entries_120b7e2e(t_189);
t_191 = x_188;
t_193 = 0u64;
t_194 = (t_190.len() as u64);
'l_L_195: loop {
__nm_tick("strata.verification.invariants.check_tenant");
if ((((t_193) >= (t_194)) as u8)) != 0 {
break 'l_L_195;
} else {
}
t_192 = t_190[__nm_ix(t_193)].clone();
t_196 = t_192.f_0.clone();
x_197 = t_196.f_0.clone();
t_198 = t_192.f_1.clone();
t_199 = k_std_set_size_906a4d9b(t_198);
t_200 = Big::S(0i64);
t_201 = __nm_beq(t_199, t_200);
if (t_201) != 0 {
t_202 = __nm_cat(&*(x_197.clone()), &*(Arc::<str>::from(" is a member with no role")));
r_203 = { let mut __t = t_191; let __v = t_202; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
} else {
r_203 = t_191;
}
x_204 = r_203;
t_205 = t_192.f_1.clone();
t_206 = k_std_set_elements_7ed4fff1(t_205);
t_207 = x_204;
t_209 = 0u64;
t_210 = (t_206.len() as u64);
'l_L_211: loop {
__nm_tick("strata.verification.invariants.check_tenant");
if ((((t_209) >= (t_210)) as u8)) != 0 {
break 'l_L_211;
} else {
}
t_208 = t_206[__nm_ix(t_209)].clone();
t_212 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_213 = t_2.f_2.clone();
t_214 = k_std_map_has_17017063_u(t_212, t_213, t_208.clone());
t_215 = ((t_214) ^ (1u8));
if (t_215) != 0 {
t_216 = __nm_cat(&*(x_197.clone()), &*(Arc::<str>::from(" holds undefined role ")));
t_217 = t_208.f_0.clone();
t_218 = __nm_cat(&*(t_216), &*(t_217));
r_219 = { let mut __t = t_207; let __v = t_218; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
} else {
r_219 = t_207;
}
t_207 = r_219;
t_209 = (t_209).wrapping_add(1u64);
}
t_191 = t_207;
t_193 = (t_193).wrapping_add(1u64);
}
x_220 = t_191;
t_221 = Arc::new(Vec::<Tstrata_verification_invariants_InvariantResult>::new());
t_222 = a0.f_5.clone();
t_223 = k_strata_kernel_schema_TenantSchema_proble_9329b14f(t_222);
t_224 = k_strata_verification_invariants_result_b7e9dc69_u(Arc::<str>::from("schema_consistent"), Arc::<str>::from("The schema refers only to things it defines"), t_223);
t_225 = { let mut __t = t_221; let __v = t_224; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_226 = x_177.f_0.clone();
t_227 = k_strata_verification_invariants_result_b7e9dc69_u(Arc::<str>::from("records_conform"), Arc::<str>::from("Every record has only known fields, of the right type, with required fields present and every constraint satisfied"), t_226);
t_228 = { let mut __t = t_225; let __v = t_227; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_229 = x_177.f_1.clone();
t_230 = k_strata_verification_invariants_result_b7e9dc69_u(Arc::<str>::from("unique_fields"), Arc::<str>::from("No two records share a value in a unique field"), t_229);
t_231 = { let mut __t = t_228; let __v = t_230; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_232 = x_177.f_2.clone();
t_233 = k_strata_verification_invariants_result_b7e9dc69_u(Arc::<str>::from("references_resolve"), Arc::<str>::from("Every reference points at a record that exists"), t_232);
t_234 = { let mut __t = t_231; let __v = t_233; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_235 = x_177.f_3.clone();
t_236 = k_strata_verification_invariants_result_b7e9dc69_u(Arc::<str>::from("workflow_states"), Arc::<str>::from("Every workflow field holds one of its workflow's states"), t_235);
t_237 = { let mut __t = t_234; let __v = t_236; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_238 = x_177.f_4.clone();
t_239 = k_strata_verification_invariants_result_b7e9dc69_u(Arc::<str>::from("records_placed"), Arc::<str>::from("Every record is stored under its own object type and id, below the id counter"), t_238);
t_240 = { let mut __t = t_237; let __v = t_239; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
t_241 = k_strata_verification_invariants_result_b7e9dc69_u(Arc::<str>::from("membership"), Arc::<str>::from("The tenant has an owner and every member holds only defined roles"), x_220);
return { let mut __t = t_240; let __v = t_241; __nm_push("strata.verification.invariants.check_tenant", &mut __t, __v); __t };
}

pub fn k_strata_verification_invariants_check_ten_4d769c2c_l_178(mut a0: Tstd_Set_a4e5261e) -> u8 {
let mut t_179: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_180: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
t_179 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_180 = k_strata_kernel_types_owner_role_01c29659(0u8);
return k_std_set_has_4580e789_u(t_179, a0, t_180);
}

pub fn k_strata_verification_invariants_check_wor_2be0ea66(mut a0: Tstrata_kernel_world_World) -> Arc<Vec<Tstrata_verification_invariants_InvariantResult>> {
let mut t_0: Tstd_Map_5d3037b4 = Tstd_Map_5d3037b4::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_cd5cfc42>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Tstd_Tuple2_25b0533c = Tstd_Tuple2_25b0533c::__nm_zero();
let mut t_5: Tstd_Tuple2_25b0533c = Tstd_Tuple2_25b0533c::__nm_zero();
let mut t_6: Tstd_Tuple2_cd5cfc42 = Tstd_Tuple2_cd5cfc42::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_11: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut x_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut x_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_16: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut r_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_25: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_29: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_33: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_37: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut x_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_46: Arc<dyn Fn(Tstrata_verification_invariants_InvariantResult) -> u8> = (Arc::new(|_p0: Tstrata_verification_invariants_InvariantResult| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_verification_invariants_InvariantResult) -> u8>);
let mut x_47: u8 = 0u8;
let mut t_72: Arc<dyn Fn(Tstrata_verification_invariants_InvariantResult) -> Tstrata_verification_invariants_InvariantResult> = (Arc::new(|_p0: Tstrata_verification_invariants_InvariantResult| -> Tstrata_verification_invariants_InvariantResult { __nm_trap() }) as Arc<dyn Fn(Tstrata_verification_invariants_InvariantResult) -> Tstrata_verification_invariants_InvariantResult>);
let mut t_73: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_74: u64 = 0u64;
let mut t_75: u64 = 0u64;
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: u8 = 0u8;
let mut t_80: Big = Big::default();
let mut t_81: Tstrata_verification_evidence_Class = Tstrata_verification_evidence_Class::__nm_zero();
let mut t_82: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
let mut r_83: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut x_84: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut x_85: Tstd_Tuple2_25b0533c = Tstd_Tuple2_25b0533c::__nm_zero();
let mut t_86: Arc<Vec<Tstrata_verification_invariants_InvariantResult>> = Arc::new(Vec::new());
let mut t_87: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_88: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = k_std_map_entries_304afdd2(t_0);
t_2 = Arc::new(Vec::<Tstrata_verification_invariants_InvariantResult>::new());
t_3 = Arc::new(Vec::<Arc<str>>::new());
t_4 = Tstd_Tuple2_25b0533c { f_0: t_2, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_1.len() as u64);
'l_L_9: loop {
__nm_tick("strata.verification.invariants.check_world");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_1[__nm_ix(t_7)].clone();
t_10 = t_6.f_1.clone();
t_11 = t_6.f_0.clone();
x_12 = t_11.f_0.clone();
t_13 = t_10.f_0.clone();
x_14 = t_13.f_0.clone();
t_15 = t_10.f_0.clone();
t_16 = t_6.f_0.clone();
t_17 = k_strata_types_TenantId_eq_dc38ce95_u(t_15, t_16);
t_18 = ((t_17) ^ (1u8));
if (t_18) != 0 {
t_19 = t_5.f_1.clone();
t_20 = __nm_cat(&*(Arc::<str>::from("tenant ")), &*(x_14));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(" is stored under ")));
t_22 = __nm_cat(&*(t_21), &*(x_12.clone()));
r_23 = { let mut __t = t_19; let __v = t_22; __nm_push("strata.verification.invariants.check_world", &mut __t, __v); __t };
} else {
r_23 = t_5.f_1.clone();
}
x_24 = r_23;
t_25 = t_6.f_1.clone();
t_26 = k_strata_verification_invariants_check_ten_4d769c2c(t_25);
t_27 = t_5.f_0.clone();
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.verification.invariants.check_world");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_26[__nm_ix(t_30)].clone();
t_33 = t_29.f_3.clone();
t_37 = { let __c0 = x_12.clone(); (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_verification_invariants_check_wor_2be0ea66_l_34(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_38 = Arc::new(Vec::<Arc<str>>::new());
t_39 = 0u64;
t_40 = (t_33.len() as u64);
'l_L_41: loop {
__nm_tick("strata.verification.invariants.check_world");
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
{ let __v = (&*(t_37.clone()))(t_33[__nm_ix(t_39)].clone()); __nm_push("strata.verification.invariants.check_world", &mut t_38, __v); }
t_39 = (t_39).wrapping_add(1u64);
}
x_42 = t_38;
t_46 = { let __c0 = t_29.f_0.clone(); (Arc::new(move |_a0: Tstrata_verification_invariants_InvariantResult| -> u8 { k_strata_verification_invariants_check_wor_2be0ea66_l_43(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_verification_invariants_InvariantResult) -> u8>) };
x_47 = k_std_array_any_03769a73_u(t_46, t_28.clone());
if (x_47) != 0 {
t_72 = { let __c0 = t_29.f_0.clone(); let __c1 = t_29.f_2.clone(); let __c2 = x_42; let __c3 = t_29.f_4.clone(); (Arc::new(move |_a0: Tstrata_verification_invariants_InvariantResult| -> Tstrata_verification_invariants_InvariantResult { k_strata_verification_invariants_check_wor_2be0ea66_l_48(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_verification_invariants_InvariantResult) -> Tstrata_verification_invariants_InvariantResult>) };
t_73 = Arc::new(Vec::<Tstrata_verification_invariants_InvariantResult>::new());
t_74 = 0u64;
t_75 = (t_28.len() as u64);
'l_L_76: loop {
__nm_tick("strata.verification.invariants.check_world");
if ((((t_74) >= (t_75)) as u8)) != 0 {
break 'l_L_76;
} else {
}
{ let __v = (&*(t_72.clone()))(t_28[__nm_ix(t_74)].clone()); __nm_push("strata.verification.invariants.check_world", &mut t_73, __v); }
t_74 = (t_74).wrapping_add(1u64);
}
r_83 = t_73;
} else {
t_77 = t_29.f_0.clone();
t_78 = t_29.f_1.clone();
t_79 = t_29.f_2.clone();
t_80 = t_29.f_4.clone();
t_81 = t_29.f_5.clone();
t_82 = Tstrata_verification_invariants_InvariantResult { f_0: t_77, f_1: t_78, f_2: t_79, f_3: x_42, f_4: t_80, f_5: t_81 };
r_83 = { let mut __t = t_28; let __v = t_82; __nm_push("strata.verification.invariants.check_world", &mut __t, __v); __t };
}
t_28 = r_83;
t_30 = (t_30).wrapping_add(1u64);
}
x_84 = t_28;
t_5 = Tstd_Tuple2_25b0533c { f_0: x_84, f_1: x_24 };
t_7 = (t_7).wrapping_add(1u64);
}
x_85 = t_5;
t_86 = x_85.f_0.clone();
t_87 = x_85.f_1.clone();
t_88 = k_strata_verification_invariants_result_b7e9dc69_u(Arc::<str>::from("tenant_ownership"), Arc::<str>::from("Every tenant's state is stored under that tenant's id"), t_87);
return { let mut __t = t_86; let __v = t_88; __nm_push("strata.verification.invariants.check_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_invariants_check_wor_2be0ea66_l_34(mut cp_35: Arc<str>, mut a0: Arc<str>) -> Arc<str> {
let mut t_36: Arc<str> = Arc::<str>::from("");
t_36 = __nm_cat(&*(cp_35), &*(Arc::<str>::from(": ")));
return __nm_cat(&*(t_36), &*(a0));
}

pub fn k_strata_verification_invariants_check_wor_2be0ea66_l_43(mut cp_45: Arc<str>, mut a0: Tstrata_verification_invariants_InvariantResult) -> u8 {
let mut t_44: Arc<str> = Arc::<str>::from("");
t_44 = a0.f_0.clone();
return __nm_seq(&*(t_44), &*(cp_45));
}

pub fn k_strata_verification_invariants_check_wor_2be0ea66_l_48(mut cp_50: Arc<str>, mut cp_55: u8, mut cp_58: Arc<Vec<Arc<str>>>, mut cp_68: Big, mut a0: Tstrata_verification_invariants_InvariantResult) -> Tstrata_verification_invariants_InvariantResult {
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_51: u8 = 0u8;
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: u8 = 0u8;
let mut t_56: u8 = 0u8;
let mut t_57: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_59: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: u8 = 0u8;
let mut r_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_67: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: Tstrata_verification_evidence_Class = Tstrata_verification_evidence_Class::__nm_zero();
let mut r_71: Tstrata_verification_invariants_InvariantResult = Tstrata_verification_invariants_InvariantResult::__nm_zero();
t_49 = a0.f_0.clone();
t_51 = __nm_seq(&*(t_49), &*(cp_50));
if (t_51) != 0 {
t_52 = a0.f_0.clone();
t_53 = a0.f_1.clone();
t_54 = a0.f_2.clone();
t_56 = ((t_54) & (cp_55));
t_57 = a0.f_3.clone();
x_59 = k_std_array_concat_2da9cacc_u(t_57, cp_58);
t_60 = Big::S(0i64);
t_61 = __nm_bofu((((x_59.len() as u64)) as u128));
t_62 = Big::S(20i64);
t_63 = __nm_blt(t_61, t_62);
if (t_63) != 0 {
r_64 = __nm_bofu((((x_59.len() as u64)) as u128));
} else {
r_64 = Big::S(20i64);
}
t_65 = __nm_bofu((((x_59.len() as u64)) as u128));
if (((__nm_blt(t_60.clone(), Big::S(0i64))) | (((__nm_blt(r_64.clone(), Big::S(0i64))) | (((__nm_blt(t_65.clone(), t_60.clone())) | (__nm_blt(__nm_bsub(t_65.clone(), t_60.clone()), r_64.clone())))))))) != 0 {
__nm_fail("strata.verification.invariants.check_world", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_66 = __nm_arr_slice("strata.verification.invariants.check_world", x_59, ((__nm_btos(t_60)) as u64), ((__nm_btos(r_64)) as u64));
t_67 = a0.f_4.clone();
t_69 = __nm_badd(t_67, cp_68);
t_70 = a0.f_5.clone();
r_71 = Tstrata_verification_invariants_InvariantResult { f_0: t_52, f_1: t_53, f_2: t_56, f_3: t_66, f_4: t_69, f_5: t_70 };
} else {
r_71 = a0;
}
return r_71;
}

pub fn k_strata_verification_invariants_result_b7e9dc69_u(mut a0: Arc<str>, mut a1: Arc<str>, mut a2: Arc<Vec<Arc<str>>>) -> Tstrata_verification_invariants_InvariantResult {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut r_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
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
__nm_fail("strata.verification.invariants.result", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_8 = __nm_arr_slice("strata.verification.invariants.result", a2, ((__nm_btos(t_3)) as u64), ((__nm_btos(r_6)) as u64));
t_9 = Tstrata_verification_evidence_Class { v: Arc::new(__nm_Tstrata_verification_evidence_Class::C1) };
return Tstrata_verification_invariants_InvariantResult { f_0: a0, f_1: a1, f_2: t_2, f_3: t_8, f_4: x_0, f_5: t_9 };
}

