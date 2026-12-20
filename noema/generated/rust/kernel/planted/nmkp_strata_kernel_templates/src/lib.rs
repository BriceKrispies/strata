#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc_1::*;
use nmkp_std_char_cyc_2::*;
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
use nmkp_strata_kernel_blocks::*;
use nmkp_strata_kernel_debug_cyc_1::*;
use nmkp_strata_kernel_debug_cyc_2::*;
use nmkp_strata_kernel_json::*;
use nmkp_strata_kernel_limits::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;
use nmkp_strata_types_3::*;

pub fn k_strata_kernel_templates_apply_4ca7377d_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_15: u8 = 0u8;
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_34: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_38: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_39: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_43: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_47: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_51: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_55: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_59: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_63: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_67: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_71: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_75: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_79: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_83: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_87: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_91: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_95: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_104: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_105: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_109: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_113: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_117: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_121: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_125: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_129: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_133: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_137: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_141: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_142: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_146: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_150: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_151: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Arc<str> = Arc::<str>::from("");
let mut t_154: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_155: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_159: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_160: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_164: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_168: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_169: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_173: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_177: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_178: u8 = 0u8;
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_182: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_186: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_187: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_191: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_192: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_193: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_194: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_195: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_196: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_197: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_198: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_199: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_200: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_201: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_202: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_203: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_204: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_205: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_206: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_207: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut t_208: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_209: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut r_210: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_211: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_212: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_213: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_214: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_215: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_216: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_217: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_218: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_219: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_220: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_221: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_222: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_223: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_224: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_225: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_226: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_227: u8 = 0u8;
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut r_232: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_233: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_234: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_235: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_236: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_237: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_238: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_239: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_240: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_241: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_242: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_243: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_244: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_245: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_246: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_247: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_248: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_249: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_250: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_251: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut x_252: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_253: Big = Big::default();
let mut t_254: Big = Big::default();
let mut t_255: u8 = 0u8;
let mut r_256: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut r_257: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_258: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_259: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_260: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_261: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_262: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_263: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_264: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_265: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_266: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_267: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_268: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_269: Arc<str> = Arc::<str>::from("");
let mut t_270: Arc<str> = Arc::<str>::from("");
let mut t_271: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_272: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_273: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_274: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_275: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_276: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_277: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_278: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_279: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_280: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_281: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_282: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_283: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_284: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_285: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_286: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_287: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_288: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_289: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut t_290: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_291: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut r_292: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_293: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_294: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_295: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_296: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_297: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_298: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_299: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_300: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_301: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_302: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_303: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_304: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_305: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_306: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_307: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_308: u8 = 0u8;
let mut t_309: Arc<str> = Arc::<str>::from("");
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut t_311: Arc<str> = Arc::<str>::from("");
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut r_313: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_314: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_315: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_316: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_317: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_318: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_319: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_320: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_321: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_322: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_323: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_324: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_325: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_326: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_327: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_328: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_329: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_330: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_331: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_332: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_333: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut x_334: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_335: Big = Big::default();
let mut t_336: Big = Big::default();
let mut t_337: u8 = 0u8;
let mut r_338: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut r_339: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_340: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_341: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_342: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_343: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_344: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_345: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_346: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_347: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_348: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_349: Arc<str> = Arc::<str>::from("");
let mut t_350: Arc<str> = Arc::<str>::from("");
let mut t_351: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_352: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_353: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_354: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_355: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_356: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_357: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_358: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_359: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_360: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_361: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_362: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_363: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_364: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_365: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_366: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_367: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_368: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_369: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_370: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_371: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut v_372: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
let mut r_373: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
let mut t_374: Arc<str> = Arc::<str>::from("");
let mut t_375: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
let mut t_376: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_377: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_378: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_379: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_380: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_381: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_382: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_383: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_384: Arc<str> = Arc::<str>::from("");
let mut t_385: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut v_386: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
let mut t_387: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut r_388: u8 = 0u8;
let mut t_389: Arc<str> = Arc::<str>::from("");
let mut t_390: Arc<str> = Arc::<str>::from("");
let mut r_391: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_392: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_393: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_394: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_395: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_396: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_397: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_398: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_399: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_400: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_401: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_402: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_403: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_404: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_405: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_406: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_407: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_408: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_409: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_410: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut v_411: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
let mut t_412: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut x_413: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
let mut t_414: Big = Big::default();
let mut t_415: Big = Big::default();
let mut t_416: u8 = 0u8;
let mut r_417: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut r_418: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_419: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_420: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_421: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_422: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_423: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_424: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_425: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_426: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_427: Arc<str> = Arc::<str>::from("");
let mut t_428: Arc<str> = Arc::<str>::from("");
let mut t_429: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_430: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_431: Arc<str> = Arc::<str>::from("");
let mut t_432: Arc<str> = Arc::<str>::from("");
let mut t_433: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_434: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_435: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_436: Arc<str> = Arc::<str>::from("");
let mut t_437: Arc<str> = Arc::<str>::from("");
let mut t_438: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_439: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_440: Arc<str> = Arc::<str>::from("");
let mut t_441: Arc<str> = Arc::<str>::from("");
let mut t_442: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_443: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_444: Arc<str> = Arc::<str>::from("");
let mut t_445: Arc<str> = Arc::<str>::from("");
let mut t_446: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_447: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_448: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_449: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_450: Arc<str> = Arc::<str>::from("");
let mut t_451: Arc<str> = Arc::<str>::from("");
let mut t_452: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_453: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_454: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_455: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_456: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_457: Arc<str> = Arc::<str>::from("");
let mut t_458: Arc<str> = Arc::<str>::from("");
let mut t_459: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_460: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_461: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_462: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_463: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_464: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_465: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_466: Arc<str> = Arc::<str>::from("");
let mut t_467: Arc<str> = Arc::<str>::from("");
let mut t_468: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_469: Arc<str> = Arc::<str>::from("");
let mut v_470: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_471: Arc<str> = Arc::<str>::from("");
let mut t_472: Arc<str> = Arc::<str>::from("");
let mut t_473: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_474: Arc<str> = Arc::<str>::from("");
let mut t_475: Arc<str> = Arc::<str>::from("");
let mut t_476: Arc<str> = Arc::<str>::from("");
let mut t_477: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_478: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_479: Arc<str> = Arc::<str>::from("");
let mut t_480: Arc<str> = Arc::<str>::from("");
let mut t_481: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_482: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_483: Arc<str> = Arc::<str>::from("");
let mut t_484: Arc<str> = Arc::<str>::from("");
let mut t_485: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_486: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_487: Arc<str> = Arc::<str>::from("");
let mut t_488: Arc<str> = Arc::<str>::from("");
let mut t_489: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_490: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_491: Arc<str> = Arc::<str>::from("");
let mut t_492: Arc<str> = Arc::<str>::from("");
let mut t_493: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_494: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_4 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_3)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_4, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
t_7 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_9 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_8)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_9, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
v_13 = __f3.clone();
v_14 = __f4.clone();
v_15 = __f5.clone();
t_16 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_18 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_17)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_18, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
t_21 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_23 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_22)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_23, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
t_26 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_27 = __nm_cat(&*(t_26), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_28 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_27)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_28, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
t_31 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_32 = __nm_cat(&*(t_31), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_33 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_32)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_33, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_34 = __f0.clone();
t_35 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_37 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_36)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_37, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
t_40 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_41 = __nm_cat(&*(t_40), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_42 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_41)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_42, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_43 = __f0.clone();
t_44 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_45 = __nm_cat(&*(t_44), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_46 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_45)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_46, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_47 = __f0.clone();
t_48 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_49 = __nm_cat(&*(t_48), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_49)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_50, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_51 = __f0.clone();
t_52 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_53 = __nm_cat(&*(t_52), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_54 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_53)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_54, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_55 = __f0.clone();
t_56 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_57 = __nm_cat(&*(t_56), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_58 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_57)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_58, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_59 = __f0.clone();
t_60 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_61 = __nm_cat(&*(t_60), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_62 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_61)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_62, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_63 = __f0.clone();
t_64 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_65 = __nm_cat(&*(t_64), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_66 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_65)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_66, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_67 = __f0.clone();
t_68 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_69 = __nm_cat(&*(t_68), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_70 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_69)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_70, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_71 = __f0.clone();
t_72 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_73 = __nm_cat(&*(t_72), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_74 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_73)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_74, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_75 = __f0.clone();
t_76 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_77 = __nm_cat(&*(t_76), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_78 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_77)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_78, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_79 = __f0.clone();
t_80 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_81 = __nm_cat(&*(t_80), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_82 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_81)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_82, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_83 = __f0.clone();
t_84 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_85 = __nm_cat(&*(t_84), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_86 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_85)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_86, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_87 = __f0.clone();
t_88 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_89 = __nm_cat(&*(t_88), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_90 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_89)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_90, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_91 = __f0.clone();
t_92 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_93 = __nm_cat(&*(t_92), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_94 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_93)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_94, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_95 = __f0.clone();
t_96 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_97 = __nm_cat(&*(t_96), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_98 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_97)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_98, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
t_101 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_102 = __nm_cat(&*(t_101), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_103 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_102)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_103, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_104 = __f0.clone();
v_105 = __f1.clone();
t_106 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_107 = __nm_cat(&*(t_106), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_108 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_107)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_108, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_109 = __f0.clone();
t_110 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_111 = __nm_cat(&*(t_110), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_112 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_111)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_112, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_113 = __f0.clone();
t_114 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_115 = __nm_cat(&*(t_114), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_116 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_115)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_116, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_117 = __f0.clone();
t_118 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_119 = __nm_cat(&*(t_118), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_120 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_119)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_120, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_121 = __f0.clone();
t_122 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_123 = __nm_cat(&*(t_122), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_124 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_123)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_124, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_125 = __f0.clone();
t_126 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_127 = __nm_cat(&*(t_126), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_128 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_127)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_128, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_129 = __f0.clone();
t_130 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_131 = __nm_cat(&*(t_130), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_132 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_131)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_132, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_133 = __f0.clone();
t_134 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_135 = __nm_cat(&*(t_134), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_136 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_135)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_136, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_137 = __f0.clone();
t_138 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_139 = __nm_cat(&*(t_138), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_140 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_139)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_140, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
t_143 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_144 = __nm_cat(&*(t_143), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_145 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_144)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_145, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_146 = __f0.clone();
t_147 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_148 = __nm_cat(&*(t_147), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_149 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_148)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_149, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_150 = __f0.clone();
v_151 = __f1.clone();
t_152 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_153 = __nm_cat(&*(t_152), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_154 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_153)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_154, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_155 = __f0.clone();
t_156 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_157 = __nm_cat(&*(t_156), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_158 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_157)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_158, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_159 = __f0.clone();
v_160 = __f1.clone();
t_161 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_162 = __nm_cat(&*(t_161), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_163 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_162)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_163, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_164 = __f0.clone();
t_165 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_166 = __nm_cat(&*(t_165), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_167 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_166)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_167, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_168 = __f0.clone();
v_169 = __f1.clone();
t_170 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_171 = __nm_cat(&*(t_170), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_172 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_171)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_172, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_173 = __f0.clone();
t_174 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_175 = __nm_cat(&*(t_174), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_176 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_175)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_176, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_177 = __f0.clone();
v_178 = __f1.clone();
t_179 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_180 = __nm_cat(&*(t_179), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_181 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_180)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_181, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_182 = __f0.clone();
t_183 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_184 = __nm_cat(&*(t_183), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_185 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_184)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_185, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_186 = __f0.clone();
t_187 = v_186.f_0.clone();
t_188 = t_187.f_0.clone();
t_189 = __nm_cat(&*(Arc::<str>::from("define mail template ")), &*(t_188));
t_190 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_189)) };
t_191 = a0.f_0.clone();
t_192 = a0.f_1.clone();
t_193 = a0.f_2.clone();
t_194 = a0.f_3.clone();
t_195 = a0.f_4.clone();
t_196 = a0.f_5.clone();
t_197 = a0.f_6.clone();
t_198 = a0.f_7.clone();
t_199 = a0.f_8.clone();
t_200 = a0.f_9.clone();
t_201 = a0.f_10.clone();
t_202 = a0.f_11.clone();
t_203 = a0.f_12.clone();
t_204 = a0.f_13.clone();
t_205 = a0.f_14.clone();
t_206 = a0.f_15.clone();
t_207 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
t_208 = a0.f_16.clone();
{ let __nm_s = t_208;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_210 = k_std_map_empty_35cc26e1();
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_209 = __f0.clone();
r_210 = v_209;
}
_ => {
__nm_trap();
}
}
}
t_211 = v_186.f_0.clone();
t_212 = k_std_map_insert_bce1e17f_u(t_207, r_210, t_211, v_186);
t_213 = Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C1(t_212)) };
t_214 = a0.f_17.clone();
t_215 = a0.f_18.clone();
t_216 = a0.f_19.clone();
t_217 = a0.f_20.clone();
t_218 = a0.f_21.clone();
t_219 = a0.f_22.clone();
t_220 = a0.f_23.clone();
t_221 = a0.f_24.clone();
t_222 = Tstrata_types_TenantSchema { f_0: t_191, f_1: t_192, f_2: t_193, f_3: t_194, f_4: t_195, f_5: t_196, f_6: t_197, f_7: t_198, f_8: t_199, f_9: t_200, f_10: t_201, f_11: t_202, f_12: t_203, f_13: t_204, f_14: t_205, f_15: t_206, f_16: t_213, f_17: t_214, f_18: t_215, f_19: t_216, f_20: t_217, f_21: t_218, f_22: t_219, f_23: t_220, f_24: t_221 };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_190, f_1: t_222 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_223 = __f0.clone();
t_224 = a0.f_16.clone();
{ let __nm_s = t_224;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_227 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_225 = __f0.clone();
t_226 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_227 = k_std_map_has_5bd37e71_u(t_226, v_225, v_223.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_227) != 0 {
t_228 = v_223.f_0.clone();
t_229 = __nm_cat(&*(Arc::<str>::from("remove mail template ")), &*(t_228));
r_232 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_229)) };
} else {
t_230 = v_223.f_0.clone();
t_231 = __nm_cat(&*(Arc::<str>::from("no mail template ")), &*(t_230));
r_232 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_231)) };
}
t_233 = a0.f_0.clone();
t_234 = a0.f_1.clone();
t_235 = a0.f_2.clone();
t_236 = a0.f_3.clone();
t_237 = a0.f_4.clone();
t_238 = a0.f_5.clone();
t_239 = a0.f_6.clone();
t_240 = a0.f_7.clone();
t_241 = a0.f_8.clone();
t_242 = a0.f_9.clone();
t_243 = a0.f_10.clone();
t_244 = a0.f_11.clone();
t_245 = a0.f_12.clone();
t_246 = a0.f_13.clone();
t_247 = a0.f_14.clone();
t_248 = a0.f_15.clone();
t_249 = a0.f_16.clone();
{ let __nm_s = t_249;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_257 = Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) };
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_250 = __f0.clone();
t_251 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
x_252 = k_std_map_remove_e6697e34_u(t_251, v_250, v_223);
t_253 = k_std_map_size_c3eb92cc(x_252.clone());
t_254 = Big::S(0i64);
t_255 = __nm_beq(t_253, t_254);
if (t_255) != 0 {
r_256 = Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) };
} else {
r_256 = Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C1(x_252)) };
}
r_257 = r_256;
}
_ => {
__nm_trap();
}
}
}
t_258 = a0.f_17.clone();
t_259 = a0.f_18.clone();
t_260 = a0.f_19.clone();
t_261 = a0.f_20.clone();
t_262 = a0.f_21.clone();
t_263 = a0.f_22.clone();
t_264 = a0.f_23.clone();
t_265 = a0.f_24.clone();
t_266 = Tstrata_types_TenantSchema { f_0: t_233, f_1: t_234, f_2: t_235, f_3: t_236, f_4: t_237, f_5: t_238, f_6: t_239, f_7: t_240, f_8: t_241, f_9: t_242, f_10: t_243, f_11: t_244, f_12: t_245, f_13: t_246, f_14: t_247, f_15: t_248, f_16: r_257, f_17: t_258, f_18: t_259, f_19: t_260, f_20: t_261, f_21: t_262, f_22: t_263, f_23: t_264, f_24: t_265 };
r_494 = Tstd_Tuple2_19b4253f { f_0: r_232, f_1: t_266 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_267 = __f0.clone();
t_268 = v_267.f_0.clone();
t_269 = t_268.f_0.clone();
t_270 = __nm_cat(&*(Arc::<str>::from("define notice template ")), &*(t_269));
t_271 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_270)) };
t_272 = a0.f_0.clone();
t_273 = a0.f_1.clone();
t_274 = a0.f_2.clone();
t_275 = a0.f_3.clone();
t_276 = a0.f_4.clone();
t_277 = a0.f_5.clone();
t_278 = a0.f_6.clone();
t_279 = a0.f_7.clone();
t_280 = a0.f_8.clone();
t_281 = a0.f_9.clone();
t_282 = a0.f_10.clone();
t_283 = a0.f_11.clone();
t_284 = a0.f_12.clone();
t_285 = a0.f_13.clone();
t_286 = a0.f_14.clone();
t_287 = a0.f_15.clone();
t_288 = a0.f_16.clone();
t_289 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
t_290 = a0.f_17.clone();
{ let __nm_s = t_290;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_292 = k_std_map_empty_bfe20ba6();
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_291 = __f0.clone();
r_292 = v_291;
}
_ => {
__nm_trap();
}
}
}
t_293 = v_267.f_0.clone();
t_294 = k_std_map_insert_8bfa2cff_u(t_289, r_292, t_293, v_267);
t_295 = Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C1(t_294)) };
t_296 = a0.f_18.clone();
t_297 = a0.f_19.clone();
t_298 = a0.f_20.clone();
t_299 = a0.f_21.clone();
t_300 = a0.f_22.clone();
t_301 = a0.f_23.clone();
t_302 = a0.f_24.clone();
t_303 = Tstrata_types_TenantSchema { f_0: t_272, f_1: t_273, f_2: t_274, f_3: t_275, f_4: t_276, f_5: t_277, f_6: t_278, f_7: t_279, f_8: t_280, f_9: t_281, f_10: t_282, f_11: t_283, f_12: t_284, f_13: t_285, f_14: t_286, f_15: t_287, f_16: t_288, f_17: t_295, f_18: t_296, f_19: t_297, f_20: t_298, f_21: t_299, f_22: t_300, f_23: t_301, f_24: t_302 };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_271, f_1: t_303 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_304 = __f0.clone();
t_305 = a0.f_17.clone();
{ let __nm_s = t_305;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_308 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_306 = __f0.clone();
t_307 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_308 = k_std_map_has_ed48918e_u(t_307, v_306, v_304.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_308) != 0 {
t_309 = v_304.f_0.clone();
t_310 = __nm_cat(&*(Arc::<str>::from("remove notice template ")), &*(t_309));
r_313 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_310)) };
} else {
t_311 = v_304.f_0.clone();
t_312 = __nm_cat(&*(Arc::<str>::from("no notice template ")), &*(t_311));
r_313 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_312)) };
}
t_314 = a0.f_0.clone();
t_315 = a0.f_1.clone();
t_316 = a0.f_2.clone();
t_317 = a0.f_3.clone();
t_318 = a0.f_4.clone();
t_319 = a0.f_5.clone();
t_320 = a0.f_6.clone();
t_321 = a0.f_7.clone();
t_322 = a0.f_8.clone();
t_323 = a0.f_9.clone();
t_324 = a0.f_10.clone();
t_325 = a0.f_11.clone();
t_326 = a0.f_12.clone();
t_327 = a0.f_13.clone();
t_328 = a0.f_14.clone();
t_329 = a0.f_15.clone();
t_330 = a0.f_16.clone();
t_331 = a0.f_17.clone();
{ let __nm_s = t_331;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_339 = Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) };
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_332 = __f0.clone();
t_333 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
x_334 = k_std_map_remove_97187290_u(t_333, v_332, v_304);
t_335 = k_std_map_size_acf2da74(x_334.clone());
t_336 = Big::S(0i64);
t_337 = __nm_beq(t_335, t_336);
if (t_337) != 0 {
r_338 = Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) };
} else {
r_338 = Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C1(x_334)) };
}
r_339 = r_338;
}
_ => {
__nm_trap();
}
}
}
t_340 = a0.f_18.clone();
t_341 = a0.f_19.clone();
t_342 = a0.f_20.clone();
t_343 = a0.f_21.clone();
t_344 = a0.f_22.clone();
t_345 = a0.f_23.clone();
t_346 = a0.f_24.clone();
t_347 = Tstrata_types_TenantSchema { f_0: t_314, f_1: t_315, f_2: t_316, f_3: t_317, f_4: t_318, f_5: t_319, f_6: t_320, f_7: t_321, f_8: t_322, f_9: t_323, f_10: t_324, f_11: t_325, f_12: t_326, f_13: t_327, f_14: t_328, f_15: t_329, f_16: t_330, f_17: r_339, f_18: t_340, f_19: t_341, f_20: t_342, f_21: t_343, f_22: t_344, f_23: t_345, f_24: t_346 };
r_494 = Tstd_Tuple2_19b4253f { f_0: r_313, f_1: t_347 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_348 = __f0.clone();
t_349 = v_348.f_0.clone();
t_350 = __nm_cat(&*(Arc::<str>::from("define token ")), &*(t_349));
t_351 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_350)) };
t_352 = a0.f_0.clone();
t_353 = a0.f_1.clone();
t_354 = a0.f_2.clone();
t_355 = a0.f_3.clone();
t_356 = a0.f_4.clone();
t_357 = a0.f_5.clone();
t_358 = a0.f_6.clone();
t_359 = a0.f_7.clone();
t_360 = a0.f_8.clone();
t_361 = a0.f_9.clone();
t_362 = a0.f_10.clone();
t_363 = a0.f_11.clone();
t_364 = a0.f_12.clone();
t_365 = a0.f_13.clone();
t_366 = a0.f_14.clone();
t_367 = a0.f_15.clone();
t_368 = a0.f_16.clone();
t_369 = a0.f_17.clone();
t_370 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_371 = a0.f_18.clone();
{ let __nm_s = t_371;
match &*__nm_s.v {
__nm_Tstd_Option_b7b7d024::C0 => {
r_373 = k_std_map_empty_de481d65();
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
v_372 = __f0.clone();
r_373 = v_372;
}
_ => {
__nm_trap();
}
}
}
t_374 = v_348.f_0.clone();
t_375 = k_std_map_insert_0cec6db1_u(t_370, r_373, t_374, v_348);
t_376 = Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C1(t_375)) };
t_377 = a0.f_19.clone();
t_378 = a0.f_20.clone();
t_379 = a0.f_21.clone();
t_380 = a0.f_22.clone();
t_381 = a0.f_23.clone();
t_382 = a0.f_24.clone();
t_383 = Tstrata_types_TenantSchema { f_0: t_352, f_1: t_353, f_2: t_354, f_3: t_355, f_4: t_356, f_5: t_357, f_6: t_358, f_7: t_359, f_8: t_360, f_9: t_361, f_10: t_362, f_11: t_363, f_12: t_364, f_13: t_365, f_14: t_366, f_15: t_367, f_16: t_368, f_17: t_369, f_18: t_376, f_19: t_377, f_20: t_378, f_21: t_379, f_22: t_380, f_23: t_381, f_24: t_382 };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_351, f_1: t_383 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_384 = __f0.clone();
t_385 = a0.f_18.clone();
{ let __nm_s = t_385;
match &*__nm_s.v {
__nm_Tstd_Option_b7b7d024::C0 => {
r_388 = 0u8;
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
v_386 = __f0.clone();
t_387 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_388 = k_std_map_has_e04d1dcc_u(t_387, v_386, v_384.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_388) != 0 {
t_389 = __nm_cat(&*(Arc::<str>::from("remove token ")), &*(v_384.clone()));
r_391 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_389)) };
} else {
t_390 = __nm_cat(&*(Arc::<str>::from("no token ")), &*(v_384.clone()));
r_391 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_390)) };
}
t_392 = a0.f_0.clone();
t_393 = a0.f_1.clone();
t_394 = a0.f_2.clone();
t_395 = a0.f_3.clone();
t_396 = a0.f_4.clone();
t_397 = a0.f_5.clone();
t_398 = a0.f_6.clone();
t_399 = a0.f_7.clone();
t_400 = a0.f_8.clone();
t_401 = a0.f_9.clone();
t_402 = a0.f_10.clone();
t_403 = a0.f_11.clone();
t_404 = a0.f_12.clone();
t_405 = a0.f_13.clone();
t_406 = a0.f_14.clone();
t_407 = a0.f_15.clone();
t_408 = a0.f_16.clone();
t_409 = a0.f_17.clone();
t_410 = a0.f_18.clone();
{ let __nm_s = t_410;
match &*__nm_s.v {
__nm_Tstd_Option_b7b7d024::C0 => {
r_418 = Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) };
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
v_411 = __f0.clone();
t_412 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
x_413 = k_std_map_remove_9e7d5083_u(t_412, v_411, v_384);
t_414 = k_std_map_size_3a1e7d04(x_413.clone());
t_415 = Big::S(0i64);
t_416 = __nm_beq(t_414, t_415);
if (t_416) != 0 {
r_417 = Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) };
} else {
r_417 = Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C1(x_413)) };
}
r_418 = r_417;
}
_ => {
__nm_trap();
}
}
}
t_419 = a0.f_19.clone();
t_420 = a0.f_20.clone();
t_421 = a0.f_21.clone();
t_422 = a0.f_22.clone();
t_423 = a0.f_23.clone();
t_424 = a0.f_24.clone();
t_425 = Tstrata_types_TenantSchema { f_0: t_392, f_1: t_393, f_2: t_394, f_3: t_395, f_4: t_396, f_5: t_397, f_6: t_398, f_7: t_399, f_8: t_400, f_9: t_401, f_10: t_402, f_11: t_403, f_12: t_404, f_13: t_405, f_14: t_406, f_15: t_407, f_16: t_408, f_17: t_409, f_18: r_418, f_19: t_419, f_20: t_420, f_21: t_421, f_22: t_422, f_23: t_423, f_24: t_424 };
r_494 = Tstd_Tuple2_19b4253f { f_0: r_391, f_1: t_425 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_426 = __f0.clone();
t_427 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_428 = __nm_cat(&*(t_427), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_429 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_428)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_429, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_430 = __f0.clone();
t_431 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_432 = __nm_cat(&*(t_431), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_433 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_432)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_433, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_434 = __f0.clone();
v_435 = __f1.clone();
t_436 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_437 = __nm_cat(&*(t_436), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_438 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_437)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_438, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_439 = __f0.clone();
t_440 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_441 = __nm_cat(&*(t_440), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_442 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_441)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_442, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_443 = __f0.clone();
t_444 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_445 = __nm_cat(&*(t_444), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_446 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_445)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_446, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_447 = __f0.clone();
v_448 = __f1.clone();
v_449 = __f2.clone();
t_450 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_451 = __nm_cat(&*(t_450), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_452 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_451)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_452, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_453 = __f0.clone();
v_454 = __f1.clone();
v_455 = __f2.clone();
v_456 = __f3.clone();
t_457 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_458 = __nm_cat(&*(t_457), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_459 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_458)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_459, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_460 = __f0.clone();
v_461 = __f1.clone();
v_462 = __f2.clone();
v_463 = __f3.clone();
v_464 = __f4.clone();
v_465 = __f5.clone();
t_466 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_467 = __nm_cat(&*(t_466), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_468 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_467)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_468, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_469 = __f0.clone();
v_470 = __f1.clone();
t_471 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_472 = __nm_cat(&*(t_471), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_473 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_472)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_473, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_474 = __f0.clone();
t_475 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_476 = __nm_cat(&*(t_475), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_477 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_476)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_477, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_478 = __f0.clone();
t_479 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_480 = __nm_cat(&*(t_479), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_481 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_480)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_481, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_482 = __f0.clone();
t_483 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_484 = __nm_cat(&*(t_483), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_485 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_484)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_485, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_486 = __f0.clone();
t_487 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_488 = __nm_cat(&*(t_487), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_489 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_488)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_489, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_490 = __f0.clone();
t_491 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_492 = __nm_cat(&*(t_491), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_493 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_492)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_493, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_494;
}

pub fn k_strata_kernel_templates_is_name_127d28c7(mut a0: Arc<str>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: u32 = 0u32;
let mut t_8: u8 = 0u8;
let mut t_16: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
t_0 = Big::S(64i64);
t_1 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_2 = __nm_blt(t_0, t_1);
if (t_2) != 0 {
r_19 = 0u8;
} else {
t_3 = k_std_str_char_len_96e96389(a0.clone());
t_4 = Big::S(1i64);
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
r_18 = 0u8;
} else {
t_6 = Big::S(0i64);
t_7 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_6);
t_8 = k_std_char_is_ascii_lower_bf9a6c9e(t_7);
if (t_8) != 0 {
t_16 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_templates_is_name_127d28c7_l_9(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_17 = k_std_str_all_chars_2cab6ee1_u(a0, t_16);
} else {
r_17 = 0u8;
}
r_18 = r_17;
}
r_19 = r_18;
}
return r_19;
}

pub fn k_strata_kernel_templates_is_name_127d28c7_l_9(mut a0: u32) -> u8 {
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut r_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
t_10 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_10) != 0 {
r_15 = 1u8;
} else {
t_11 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_11) != 0 {
r_14 = 1u8;
} else {
t_12 = k_std_char_code_b1b749bb(a0);
t_13 = Big::S(95i64);
r_14 = __nm_beq(t_12, t_13);
}
r_15 = r_14;
}
return r_15;
}

pub fn k_strata_kernel_templates_line_problem_416253c7(mut a0: Arc<str>) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_7: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut r_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_std_str_trim_f3b21b62(a0.clone());
t_1 = __nm_bofu(((__nm_sblen(&*(t_0))) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("is empty"))) };
} else {
t_7 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_templates_line_problem_416253c7_l_4(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_8 = k_std_str_any_chars_0109a723_u(a0.clone(), t_7);
if (t_8) != 0 {
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("has a line break"))) };
} else {
t_9 = Big::S(998i64);
t_10 = __nm_bofu(((__nm_sblen(&*(a0))) as u128));
t_11 = __nm_blt(t_9, t_10);
if (t_11) != 0 {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("is longer than 998 bytes"))) };
} else {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_13 = r_12;
}
r_14 = r_13;
}
return r_14;
}

pub fn k_strata_kernel_templates_line_problem_416253c7_l_4(mut a0: u32) -> u8 {
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
t_5 = (((a0) == (13u32)) as u8);
t_6 = (((a0) == (10u32)) as u8);
return ((t_5) | (t_6));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_1: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut r_2: Arc<Vec<Tstrata_types_AutomationDef>> = Arc::new(Vec::new());
let mut t_3: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut v_4: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
let mut r_5: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
let mut t_6: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_7: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut r_8: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
let mut t_9: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_10: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut r_11: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Tstd_Tuple2_e0dbabe7 = Tstd_Tuple2_e0dbabe7::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_17: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_18: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_19: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_22: Tstrata_types_StructuredBlocks = Tstrata_types_StructuredBlocks::__nm_zero();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut x_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_25: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_26: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_27: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut t_28: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_29: u8 = 0u8;
let mut t_30: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut r_34: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_36: Tstd_Tuple2_07461b06 = Tstd_Tuple2_07461b06::__nm_zero();
let mut t_37: u64 = 0u64;
let mut t_38: u64 = 0u64;
let mut t_40: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_41: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_42: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_45: Tstrata_types_StructuredBlocks = Tstrata_types_StructuredBlocks::__nm_zero();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_48: Tstd_Tuple2_f132b38e = Tstd_Tuple2_f132b38e::__nm_zero();
let mut t_49: u64 = 0u64;
let mut t_50: u64 = 0u64;
let mut t_52: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_53: Big = Big::default();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Big = Big::default();
let mut t_56: u8 = 0u8;
let mut t_57: Tstrata_types_Expression = Tstrata_types_Expression::__nm_zero();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: u8 = 0u8;
let mut t_63: u8 = 0u8;
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: u8 = 0u8;
let mut t_67: u8 = 0u8;
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut r_73: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: u8 = 0u8;
let mut t_80: u8 = 0u8;
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut r_86: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_87: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: u8 = 0u8;
let mut t_91: u8 = 0u8;
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: u8 = 0u8;
let mut t_95: u8 = 0u8;
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut r_101: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: u8 = 0u8;
let mut t_108: u8 = 0u8;
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut r_114: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_115: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut r_120: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Big = Big::default();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Tstrata_types_Expression = Tstrata_types_Expression::__nm_zero();
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_131: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: u8 = 0u8;
let mut t_134: u8 = 0u8;
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: u8 = 0u8;
let mut t_138: u8 = 0u8;
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut r_144: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: u8 = 0u8;
let mut t_151: u8 = 0u8;
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Arc<str> = Arc::<str>::from("");
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut r_157: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_158: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: u8 = 0u8;
let mut t_162: u8 = 0u8;
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: u8 = 0u8;
let mut t_166: u8 = 0u8;
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut r_172: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut t_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: u8 = 0u8;
let mut t_179: u8 = 0u8;
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut r_185: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_186: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Arc<str> = Arc::<str>::from("");
let mut r_191: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_192: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_193: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_194: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_195: u64 = 0u64;
let mut t_196: u64 = 0u64;
let mut t_198: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_199: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut t_200: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_201: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut t_202: u64 = 0u64;
let mut t_203: u64 = 0u64;
let mut t_205: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_206: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_207: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_208: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_209: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_210: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_211: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_212: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_213: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_214: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_215: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_216: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_217: Arc<str> = Arc::<str>::from("");
let mut v_218: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_219: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_220: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_221: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_222: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_223: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_224: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_225: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_226: u8 = 0u8;
let mut t_227: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_228: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_229: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_230: u8 = 0u8;
let mut t_231: u8 = 0u8;
let mut t_232: u8 = 0u8;
let mut t_233: u8 = 0u8;
let mut t_234: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_235: Arc<str> = Arc::<str>::from("");
let mut t_236: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_237: Arc<str> = Arc::<str>::from("");
let mut t_238: Arc<str> = Arc::<str>::from("");
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Arc<str> = Arc::<str>::from("");
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut t_245: u8 = 0u8;
let mut t_246: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_247: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_248: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_249: u8 = 0u8;
let mut t_250: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_251: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_252: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_253: u8 = 0u8;
let mut t_254: u8 = 0u8;
let mut t_255: u8 = 0u8;
let mut t_256: u8 = 0u8;
let mut t_257: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_258: Arc<str> = Arc::<str>::from("");
let mut t_259: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_260: Arc<str> = Arc::<str>::from("");
let mut t_261: Arc<str> = Arc::<str>::from("");
let mut t_262: Arc<str> = Arc::<str>::from("");
let mut t_263: Arc<str> = Arc::<str>::from("");
let mut t_264: Arc<str> = Arc::<str>::from("");
let mut t_265: Arc<str> = Arc::<str>::from("");
let mut t_266: Arc<str> = Arc::<str>::from("");
let mut r_267: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_268: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_269: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_270: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_271: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_272: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_273: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_274: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_275: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_276: u8 = 0u8;
let mut t_277: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_278: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_279: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_280: u8 = 0u8;
let mut t_281: u8 = 0u8;
let mut t_282: u8 = 0u8;
let mut t_283: u8 = 0u8;
let mut t_284: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_285: Arc<str> = Arc::<str>::from("");
let mut t_286: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_287: Arc<str> = Arc::<str>::from("");
let mut t_288: Arc<str> = Arc::<str>::from("");
let mut t_289: Arc<str> = Arc::<str>::from("");
let mut t_290: Arc<str> = Arc::<str>::from("");
let mut t_291: Arc<str> = Arc::<str>::from("");
let mut t_292: Arc<str> = Arc::<str>::from("");
let mut t_293: Arc<str> = Arc::<str>::from("");
let mut t_294: Arc<str> = Arc::<str>::from("");
let mut t_295: u8 = 0u8;
let mut t_296: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_297: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_298: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_299: u8 = 0u8;
let mut t_300: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_301: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_302: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_303: u8 = 0u8;
let mut t_304: u8 = 0u8;
let mut t_305: u8 = 0u8;
let mut t_306: u8 = 0u8;
let mut t_307: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_308: Arc<str> = Arc::<str>::from("");
let mut t_309: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut t_311: Arc<str> = Arc::<str>::from("");
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut t_314: Arc<str> = Arc::<str>::from("");
let mut t_315: Arc<str> = Arc::<str>::from("");
let mut t_316: Arc<str> = Arc::<str>::from("");
let mut r_317: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_318: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_319: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_320: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_321: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_322: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_323: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_324: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_325: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_326: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_327: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_328: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_329: u8 = 0u8;
let mut t_330: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_331: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_332: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_333: u8 = 0u8;
let mut t_334: u8 = 0u8;
let mut t_335: u8 = 0u8;
let mut t_336: u8 = 0u8;
let mut t_337: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_338: Arc<str> = Arc::<str>::from("");
let mut t_339: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_340: Arc<str> = Arc::<str>::from("");
let mut t_341: Arc<str> = Arc::<str>::from("");
let mut t_342: Arc<str> = Arc::<str>::from("");
let mut t_343: Arc<str> = Arc::<str>::from("");
let mut t_344: Arc<str> = Arc::<str>::from("");
let mut t_345: Arc<str> = Arc::<str>::from("");
let mut t_346: Arc<str> = Arc::<str>::from("");
let mut t_347: Arc<str> = Arc::<str>::from("");
let mut t_348: u8 = 0u8;
let mut t_349: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_350: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_351: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_352: u8 = 0u8;
let mut t_353: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_354: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_355: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_356: u8 = 0u8;
let mut t_357: u8 = 0u8;
let mut t_358: u8 = 0u8;
let mut t_359: u8 = 0u8;
let mut t_360: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_361: Arc<str> = Arc::<str>::from("");
let mut t_362: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_363: Arc<str> = Arc::<str>::from("");
let mut t_364: Arc<str> = Arc::<str>::from("");
let mut t_365: Arc<str> = Arc::<str>::from("");
let mut t_366: Arc<str> = Arc::<str>::from("");
let mut t_367: Arc<str> = Arc::<str>::from("");
let mut t_368: Arc<str> = Arc::<str>::from("");
let mut t_369: Arc<str> = Arc::<str>::from("");
let mut r_370: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_371: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_372: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_373: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_374: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_375: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_376: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_377: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_378: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_379: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_380: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_381: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_382: u32 = 0u32;
let mut v_383: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_384: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_385: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_386: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_387: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_388: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_389: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_390: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_11.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_AutomationDef>::new());
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_std_map_values_e7ba4442(v_1);
}
_ => {
__nm_trap();
}
}
}
t_3 = a0.f_18.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_b7b7d024::C0 => {
r_5 = Arc::new(Vec::<Tstd_Tuple2_f132b38e>::new());
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
v_4 = __f0.clone();
r_5 = k_std_map_entries_b3d51411(v_4);
}
_ => {
__nm_trap();
}
}
}
t_6 = a0.f_17.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_8 = Arc::new(Vec::<Tstd_Tuple2_07461b06>::new());
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_7 = __f0.clone();
r_8 = k_std_map_entries_c50de35e(v_7);
}
_ => {
__nm_trap();
}
}
}
t_9 = a0.f_16.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_11 = Arc::new(Vec::<Tstd_Tuple2_e0dbabe7>::new());
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_10 = __f0.clone();
r_11 = k_std_map_entries_7e9dbede(v_10);
}
_ => {
__nm_trap();
}
}
}
t_12 = a1;
t_14 = 0u64;
t_15 = (r_11.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.templates.problems");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = r_11[__nm_ix(t_14)].clone();
t_17 = t_13.f_1.clone();
t_18 = t_13.f_0.clone();
t_19 = t_17.f_0.clone();
t_20 = t_17.f_1.clone();
t_21 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from("subject"), f_1: t_20 };
t_22 = t_17.f_2.clone();
t_23 = t_22.f_0.clone();
x_24 = k_strata_kernel_templates_template_problem_e0a49b13_u(a0.clone(), Arc::<str>::from("mail"), t_18, t_19, t_21, t_23, t_12);
t_25 = a0.f_17.clone();
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_29 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_26 = __f0.clone();
t_27 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
t_28 = t_13.f_0.clone();
r_29 = k_std_map_has_ed48918e_u(t_27, v_26, t_28);
}
_ => {
__nm_trap();
}
}
}
if (r_29) != 0 {
t_30 = t_13.f_0.clone();
t_31 = t_30.f_0.clone();
t_32 = __nm_cat(&*(t_31), &*(Arc::<str>::from(": is both a mail template and a notice template")));
t_33 = __nm_cat(&*(Arc::<str>::from("template ")), &*(t_32));
r_34 = { let mut __t = x_24; let __v = t_33; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_34 = x_24;
}
t_12 = r_34;
t_14 = (t_14).wrapping_add(1u64);
}
t_35 = t_12;
t_37 = 0u64;
t_38 = (r_8.len() as u64);
'l_L_39: loop {
__nm_tick("strata.kernel.templates.problems");
if ((((t_37) >= (t_38)) as u8)) != 0 {
break 'l_L_39;
} else {
}
t_36 = r_8[__nm_ix(t_37)].clone();
t_40 = t_36.f_1.clone();
t_41 = t_36.f_0.clone();
t_42 = t_40.f_0.clone();
t_43 = t_40.f_1.clone();
t_44 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from("title"), f_1: t_43 };
t_45 = t_40.f_2.clone();
t_46 = t_45.f_0.clone();
t_35 = k_strata_kernel_templates_template_problem_e0a49b13_u(a0.clone(), Arc::<str>::from("notice"), t_41, t_42, t_44, t_46, t_35);
t_37 = (t_37).wrapping_add(1u64);
}
t_47 = t_35;
t_49 = 0u64;
t_50 = (r_5.len() as u64);
'l_L_51: loop {
__nm_tick("strata.kernel.templates.problems");
if ((((t_49) >= (t_50)) as u8)) != 0 {
break 'l_L_51;
} else {
}
t_48 = r_5[__nm_ix(t_49)].clone();
t_52 = t_48.f_1.clone();
t_53 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_54 = t_52.f_2.clone();
t_55 = __nm_bofu(((__nm_sblen(&*(t_54))) as u128));
t_56 = __nm_blt(t_53, t_55);
if (t_56) != 0 {
t_57 = t_52.f_1.clone();
t_58 = t_57.f_0.clone();
t_59 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(t_58);
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_60 = __f0.clone();
t_61 = t_52.f_0.clone();
t_62 = k_strata_kernel_templates_is_name_127d28c7(t_61);
t_63 = ((t_62) ^ (1u8));
if (t_63) != 0 {
t_64 = t_48.f_0.clone();
t_65 = t_52.f_0.clone();
t_66 = __nm_seq(&*(t_64), &*(t_65));
t_67 = ((t_66) ^ (1u8));
if (t_67) != 0 {
t_68 = t_48.f_0.clone();
t_69 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_68));
t_70 = t_52.f_0.clone();
t_71 = __nm_cat(&*(Arc::<str>::from(": is stored under another name, ")), &*(t_70));
t_72 = __nm_cat(&*(t_69), &*(t_71));
r_73 = { let mut __t = t_47; let __v = t_72; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_73 = t_47;
}
t_74 = t_48.f_0.clone();
t_75 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_74));
t_76 = __nm_cat(&*(t_75), &*(Arc::<str>::from(": the name is lower-case letters, digits and underscores, beginning with a letter")));
r_87 = { let mut __t = r_73; let __v = t_76; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
t_77 = t_48.f_0.clone();
t_78 = t_52.f_0.clone();
t_79 = __nm_seq(&*(t_77), &*(t_78));
t_80 = ((t_79) ^ (1u8));
if (t_80) != 0 {
t_81 = t_48.f_0.clone();
t_82 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_81));
t_83 = t_52.f_0.clone();
t_84 = __nm_cat(&*(Arc::<str>::from(": is stored under another name, ")), &*(t_83));
t_85 = __nm_cat(&*(t_82), &*(t_84));
r_86 = { let mut __t = t_47; let __v = t_85; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_86 = t_47;
}
r_87 = r_86;
}
r_120 = r_87;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_88 = __f0.clone();
t_89 = t_52.f_0.clone();
t_90 = k_strata_kernel_templates_is_name_127d28c7(t_89);
t_91 = ((t_90) ^ (1u8));
if (t_91) != 0 {
t_92 = t_48.f_0.clone();
t_93 = t_52.f_0.clone();
t_94 = __nm_seq(&*(t_92), &*(t_93));
t_95 = ((t_94) ^ (1u8));
if (t_95) != 0 {
t_96 = t_48.f_0.clone();
t_97 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_96));
t_98 = t_52.f_0.clone();
t_99 = __nm_cat(&*(Arc::<str>::from(": is stored under another name, ")), &*(t_98));
t_100 = __nm_cat(&*(t_97), &*(t_99));
r_101 = { let mut __t = t_47; let __v = t_100; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_101 = t_47;
}
t_102 = t_48.f_0.clone();
t_103 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_102));
t_104 = __nm_cat(&*(t_103), &*(Arc::<str>::from(": the name is lower-case letters, digits and underscores, beginning with a letter")));
r_115 = { let mut __t = r_101; let __v = t_104; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
t_105 = t_48.f_0.clone();
t_106 = t_52.f_0.clone();
t_107 = __nm_seq(&*(t_105), &*(t_106));
t_108 = ((t_107) ^ (1u8));
if (t_108) != 0 {
t_109 = t_48.f_0.clone();
t_110 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_109));
t_111 = t_52.f_0.clone();
t_112 = __nm_cat(&*(Arc::<str>::from(": is stored under another name, ")), &*(t_111));
t_113 = __nm_cat(&*(t_110), &*(t_112));
r_114 = { let mut __t = t_47; let __v = t_113; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_114 = t_47;
}
r_115 = r_114;
}
t_116 = t_48.f_0.clone();
t_117 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_116));
t_118 = __nm_cat(&*(Arc::<str>::from(": expression: ")), &*(v_88));
t_119 = __nm_cat(&*(t_117), &*(t_118));
r_120 = { let mut __t = r_115; let __v = t_119; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_121 = t_48.f_0.clone();
t_122 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_121));
t_123 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_124 = __nm_bdec(t_123);
t_125 = __nm_cat(&*(t_124), &*(Arc::<str>::from(" bytes")));
t_126 = __nm_cat(&*(Arc::<str>::from(": the fallback is longer than ")), &*(t_125));
t_127 = __nm_cat(&*(t_122), &*(t_126));
r_192 = { let mut __t = r_120; let __v = t_127; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
t_128 = t_52.f_1.clone();
t_129 = t_128.f_0.clone();
t_130 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(t_129);
{ let __nm_s = t_130;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_131 = __f0.clone();
t_132 = t_52.f_0.clone();
t_133 = k_strata_kernel_templates_is_name_127d28c7(t_132);
t_134 = ((t_133) ^ (1u8));
if (t_134) != 0 {
t_135 = t_48.f_0.clone();
t_136 = t_52.f_0.clone();
t_137 = __nm_seq(&*(t_135), &*(t_136));
t_138 = ((t_137) ^ (1u8));
if (t_138) != 0 {
t_139 = t_48.f_0.clone();
t_140 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_139));
t_141 = t_52.f_0.clone();
t_142 = __nm_cat(&*(Arc::<str>::from(": is stored under another name, ")), &*(t_141));
t_143 = __nm_cat(&*(t_140), &*(t_142));
r_144 = { let mut __t = t_47; let __v = t_143; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_144 = t_47;
}
t_145 = t_48.f_0.clone();
t_146 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_145));
t_147 = __nm_cat(&*(t_146), &*(Arc::<str>::from(": the name is lower-case letters, digits and underscores, beginning with a letter")));
r_158 = { let mut __t = r_144; let __v = t_147; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
t_148 = t_48.f_0.clone();
t_149 = t_52.f_0.clone();
t_150 = __nm_seq(&*(t_148), &*(t_149));
t_151 = ((t_150) ^ (1u8));
if (t_151) != 0 {
t_152 = t_48.f_0.clone();
t_153 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_152));
t_154 = t_52.f_0.clone();
t_155 = __nm_cat(&*(Arc::<str>::from(": is stored under another name, ")), &*(t_154));
t_156 = __nm_cat(&*(t_153), &*(t_155));
r_157 = { let mut __t = t_47; let __v = t_156; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_157 = t_47;
}
r_158 = r_157;
}
r_191 = r_158;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_159 = __f0.clone();
t_160 = t_52.f_0.clone();
t_161 = k_strata_kernel_templates_is_name_127d28c7(t_160);
t_162 = ((t_161) ^ (1u8));
if (t_162) != 0 {
t_163 = t_48.f_0.clone();
t_164 = t_52.f_0.clone();
t_165 = __nm_seq(&*(t_163), &*(t_164));
t_166 = ((t_165) ^ (1u8));
if (t_166) != 0 {
t_167 = t_48.f_0.clone();
t_168 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_167));
t_169 = t_52.f_0.clone();
t_170 = __nm_cat(&*(Arc::<str>::from(": is stored under another name, ")), &*(t_169));
t_171 = __nm_cat(&*(t_168), &*(t_170));
r_172 = { let mut __t = t_47; let __v = t_171; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_172 = t_47;
}
t_173 = t_48.f_0.clone();
t_174 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_173));
t_175 = __nm_cat(&*(t_174), &*(Arc::<str>::from(": the name is lower-case letters, digits and underscores, beginning with a letter")));
r_186 = { let mut __t = r_172; let __v = t_175; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
t_176 = t_48.f_0.clone();
t_177 = t_52.f_0.clone();
t_178 = __nm_seq(&*(t_176), &*(t_177));
t_179 = ((t_178) ^ (1u8));
if (t_179) != 0 {
t_180 = t_48.f_0.clone();
t_181 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_180));
t_182 = t_52.f_0.clone();
t_183 = __nm_cat(&*(Arc::<str>::from(": is stored under another name, ")), &*(t_182));
t_184 = __nm_cat(&*(t_181), &*(t_183));
r_185 = { let mut __t = t_47; let __v = t_184; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_185 = t_47;
}
r_186 = r_185;
}
t_187 = t_48.f_0.clone();
t_188 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_187));
t_189 = __nm_cat(&*(Arc::<str>::from(": expression: ")), &*(v_159));
t_190 = __nm_cat(&*(t_188), &*(t_189));
r_191 = { let mut __t = r_186; let __v = t_190; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_192 = r_191;
}
t_47 = r_192;
t_49 = (t_49).wrapping_add(1u64);
}
t_193 = t_47;
t_195 = 0u64;
t_196 = (r_2.len() as u64);
'l_L_197: loop {
__nm_tick("strata.kernel.templates.problems");
if ((((t_195) >= (t_196)) as u8)) != 0 {
break 'l_L_197;
} else {
}
t_194 = r_2[__nm_ix(t_195)].clone();
t_198 = t_194.f_5.clone();
t_199 = k_std_map_entries_34121954(t_198);
t_200 = t_193;
t_202 = 0u64;
t_203 = (t_199.len() as u64);
'l_L_204: loop {
__nm_tick("strata.kernel.templates.problems");
if ((((t_202) >= (t_203)) as u8)) != 0 {
break 'l_L_204;
} else {
}
t_201 = t_199[__nm_ix(t_202)].clone();
t_205 = t_201.f_1.clone();
t_206 = t_205.f_0.clone();
{ let __nm_s = t_206;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_207 = __f0.clone();
v_208 = __f1.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_209 = __f0.clone();
v_210 = __f1.clone();
v_211 = __f2.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_212 = __f0.clone();
v_213 = __f1.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_214 = __f0.clone();
v_215 = __f1.clone();
v_216 = __f2.clone();
v_217 = __f3.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_218 = __f0.clone();
v_219 = __f1.clone();
v_220 = __f2.clone();
v_221 = __f3.clone();
v_222 = __f4.clone();
t_223 = a0.f_17.clone();
{ let __nm_s = t_223;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_226 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_224 = __f0.clone();
t_225 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_226 = k_std_map_has_ed48918e_u(t_225, v_224, v_218.clone());
}
_ => {
__nm_trap();
}
}
}
t_227 = a0.f_16.clone();
{ let __nm_s = t_227;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_230 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_228 = __f0.clone();
t_229 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_230 = k_std_map_has_5bd37e71_u(t_229, v_228, v_218.clone());
}
_ => {
__nm_trap();
}
}
}
t_231 = ((r_230) ^ (1u8));
t_232 = ((r_226) & (t_231));
t_233 = ((1u8) & (t_232));
if (t_233) != 0 {
t_234 = t_194.f_0.clone();
t_235 = t_234.f_0.clone();
t_236 = t_201.f_0.clone();
t_237 = t_236.f_0.clone();
t_238 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_237));
t_239 = __nm_cat(&*(t_235), &*(t_238));
t_240 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_239));
t_241 = v_218.f_0.clone();
t_242 = __nm_cat(&*(t_241), &*(Arc::<str>::from(" as mail")));
t_243 = __nm_cat(&*(Arc::<str>::from(": sends the notice template ")), &*(t_242));
t_244 = __nm_cat(&*(t_240), &*(t_243));
r_268 = { let mut __t = t_200; let __v = t_244; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
t_245 = ((1u8) ^ (1u8));
t_246 = a0.f_16.clone();
{ let __nm_s = t_246;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_249 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_247 = __f0.clone();
t_248 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_249 = k_std_map_has_5bd37e71_u(t_248, v_247, v_218.clone());
}
_ => {
__nm_trap();
}
}
}
t_250 = a0.f_17.clone();
{ let __nm_s = t_250;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_253 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_251 = __f0.clone();
t_252 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_253 = k_std_map_has_ed48918e_u(t_252, v_251, v_218.clone());
}
_ => {
__nm_trap();
}
}
}
t_254 = ((r_253) ^ (1u8));
t_255 = ((r_249) & (t_254));
t_256 = ((t_245) & (t_255));
if (t_256) != 0 {
t_257 = t_194.f_0.clone();
t_258 = t_257.f_0.clone();
t_259 = t_201.f_0.clone();
t_260 = t_259.f_0.clone();
t_261 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_260));
t_262 = __nm_cat(&*(t_258), &*(t_261));
t_263 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_262));
t_264 = v_218.f_0.clone();
t_265 = __nm_cat(&*(Arc::<str>::from(": creates a notice from the mail template ")), &*(t_264));
t_266 = __nm_cat(&*(t_263), &*(t_265));
r_267 = { let mut __t = t_200; let __v = t_266; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_267 = t_200;
}
r_268 = r_267;
}
r_390 = r_268;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_269 = __f0.clone();
v_270 = __f1.clone();
v_271 = __f2.clone();
v_272 = __f3.clone();
t_273 = a0.f_17.clone();
{ let __nm_s = t_273;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_276 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_274 = __f0.clone();
t_275 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_276 = k_std_map_has_ed48918e_u(t_275, v_274, v_269.clone());
}
_ => {
__nm_trap();
}
}
}
t_277 = a0.f_16.clone();
{ let __nm_s = t_277;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_280 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_278 = __f0.clone();
t_279 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_280 = k_std_map_has_5bd37e71_u(t_279, v_278, v_269.clone());
}
_ => {
__nm_trap();
}
}
}
t_281 = ((r_280) ^ (1u8));
t_282 = ((r_276) & (t_281));
t_283 = ((0u8) & (t_282));
if (t_283) != 0 {
t_284 = t_194.f_0.clone();
t_285 = t_284.f_0.clone();
t_286 = t_201.f_0.clone();
t_287 = t_286.f_0.clone();
t_288 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_287));
t_289 = __nm_cat(&*(t_285), &*(t_288));
t_290 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_289));
t_291 = v_269.f_0.clone();
t_292 = __nm_cat(&*(t_291), &*(Arc::<str>::from(" as mail")));
t_293 = __nm_cat(&*(Arc::<str>::from(": sends the notice template ")), &*(t_292));
t_294 = __nm_cat(&*(t_290), &*(t_293));
r_318 = { let mut __t = t_200; let __v = t_294; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
t_295 = ((0u8) ^ (1u8));
t_296 = a0.f_16.clone();
{ let __nm_s = t_296;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_299 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_297 = __f0.clone();
t_298 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_299 = k_std_map_has_5bd37e71_u(t_298, v_297, v_269.clone());
}
_ => {
__nm_trap();
}
}
}
t_300 = a0.f_17.clone();
{ let __nm_s = t_300;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_303 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_301 = __f0.clone();
t_302 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_303 = k_std_map_has_ed48918e_u(t_302, v_301, v_269.clone());
}
_ => {
__nm_trap();
}
}
}
t_304 = ((r_303) ^ (1u8));
t_305 = ((r_299) & (t_304));
t_306 = ((t_295) & (t_305));
if (t_306) != 0 {
t_307 = t_194.f_0.clone();
t_308 = t_307.f_0.clone();
t_309 = t_201.f_0.clone();
t_310 = t_309.f_0.clone();
t_311 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_310));
t_312 = __nm_cat(&*(t_308), &*(t_311));
t_313 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_312));
t_314 = v_269.f_0.clone();
t_315 = __nm_cat(&*(Arc::<str>::from(": creates a notice from the mail template ")), &*(t_314));
t_316 = __nm_cat(&*(t_313), &*(t_315));
r_317 = { let mut __t = t_200; let __v = t_316; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_317 = t_200;
}
r_318 = r_317;
}
r_390 = r_318;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_319 = __f0.clone();
v_320 = __f1.clone();
v_321 = __f2.clone();
v_322 = __f3.clone();
v_323 = __f4.clone();
v_324 = __f5.clone();
v_325 = __f6.clone();
t_326 = a0.f_17.clone();
{ let __nm_s = t_326;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_329 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_327 = __f0.clone();
t_328 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_329 = k_std_map_has_ed48918e_u(t_328, v_327, v_320.clone());
}
_ => {
__nm_trap();
}
}
}
t_330 = a0.f_16.clone();
{ let __nm_s = t_330;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_333 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_331 = __f0.clone();
t_332 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_333 = k_std_map_has_5bd37e71_u(t_332, v_331, v_320.clone());
}
_ => {
__nm_trap();
}
}
}
t_334 = ((r_333) ^ (1u8));
t_335 = ((r_329) & (t_334));
t_336 = ((1u8) & (t_335));
if (t_336) != 0 {
t_337 = t_194.f_0.clone();
t_338 = t_337.f_0.clone();
t_339 = t_201.f_0.clone();
t_340 = t_339.f_0.clone();
t_341 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_340));
t_342 = __nm_cat(&*(t_338), &*(t_341));
t_343 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_342));
t_344 = v_320.f_0.clone();
t_345 = __nm_cat(&*(t_344), &*(Arc::<str>::from(" as mail")));
t_346 = __nm_cat(&*(Arc::<str>::from(": sends the notice template ")), &*(t_345));
t_347 = __nm_cat(&*(t_343), &*(t_346));
r_371 = { let mut __t = t_200; let __v = t_347; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
t_348 = ((1u8) ^ (1u8));
t_349 = a0.f_16.clone();
{ let __nm_s = t_349;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_352 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_350 = __f0.clone();
t_351 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_352 = k_std_map_has_5bd37e71_u(t_351, v_350, v_320.clone());
}
_ => {
__nm_trap();
}
}
}
t_353 = a0.f_17.clone();
{ let __nm_s = t_353;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_356 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_354 = __f0.clone();
t_355 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_356 = k_std_map_has_ed48918e_u(t_355, v_354, v_320.clone());
}
_ => {
__nm_trap();
}
}
}
t_357 = ((r_356) ^ (1u8));
t_358 = ((r_352) & (t_357));
t_359 = ((t_348) & (t_358));
if (t_359) != 0 {
t_360 = t_194.f_0.clone();
t_361 = t_360.f_0.clone();
t_362 = t_201.f_0.clone();
t_363 = t_362.f_0.clone();
t_364 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_363));
t_365 = __nm_cat(&*(t_361), &*(t_364));
t_366 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_365));
t_367 = v_320.f_0.clone();
t_368 = __nm_cat(&*(Arc::<str>::from(": creates a notice from the mail template ")), &*(t_367));
t_369 = __nm_cat(&*(t_366), &*(t_368));
r_370 = { let mut __t = t_200; let __v = t_369; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_370 = t_200;
}
r_371 = r_370;
}
r_390 = r_371;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_372 = __f0.clone();
v_373 = __f1.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_374 = __f0.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_375 = __f0.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_376 = __f0.clone();
v_377 = __f1.clone();
v_378 = __f2.clone();
v_379 = __f3.clone();
v_380 = __f4.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_381 = __f0.clone();
v_382 = __f1.clone();
v_383 = __f2.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_384 = __f0.clone();
v_385 = __f1.clone();
v_386 = __f2.clone();
v_387 = __f3.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_388 = __f0.clone();
v_389 = __f1.clone();
r_390 = t_200;
}
_ => {
__nm_trap();
}
}
}
t_200 = r_390;
t_202 = (t_202).wrapping_add(1u64);
}
t_193 = t_200;
t_195 = (t_195).wrapping_add(1u64);
}
return t_193;
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>, mut a2: Tstrata_types_TemplateId, mut a3: Tstrata_types_TemplateId, mut a4: Tstd_Tuple2_c93ae201, mut a5: Arc<str>, mut a6: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut x_0: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_1: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut r_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut r_30: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut r_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: u8 = 0u8;
let mut t_50: u8 = 0u8;
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut r_57: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_58: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut r_67: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_68: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: u64 = 0u64;
let mut t_81: u64 = 0u64;
let mut t_83: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut v_84: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
let mut t_85: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut r_86: u8 = 0u8;
let mut t_87: u8 = 0u8;
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut r_94: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
x_0 = k_strata_kernel_blocks_analyse_7967b7b1(a5);
t_1 = x_0.f_1.clone();
t_2 = k_std_set_elements_d9bfcab4(t_1);
t_3 = x_0.f_0.clone();
t_4 = a4.f_1.clone();
t_5 = k_strata_kernel_templates_line_problem_416253c7(t_4);
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_6 = a3.f_0.clone();
t_7 = k_strata_kernel_templates_is_name_127d28c7(t_6);
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
t_9 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_10 = ((t_9) ^ (1u8));
if (t_10) != 0 {
t_11 = a2.f_0.clone();
t_12 = __nm_cat(&*(Arc::<str>::from(" template ")), &*(t_11));
t_13 = __nm_cat(&*(a1.clone()), &*(t_12));
t_14 = a3.f_0.clone();
t_15 = __nm_cat(&*(Arc::<str>::from(": is stored under another id, ")), &*(t_14));
t_16 = __nm_cat(&*(t_13), &*(t_15));
r_17 = { let mut __t = a6; let __v = t_16; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_17 = a6;
}
t_18 = a2.f_0.clone();
t_19 = __nm_cat(&*(Arc::<str>::from(" template ")), &*(t_18));
t_20 = __nm_cat(&*(a1.clone()), &*(t_19));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(": the id is lower-case letters, digits and underscores, beginning with a letter")));
r_31 = { let mut __t = r_17; let __v = t_21; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
t_22 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_23 = ((t_22) ^ (1u8));
if (t_23) != 0 {
t_24 = a2.f_0.clone();
t_25 = __nm_cat(&*(Arc::<str>::from(" template ")), &*(t_24));
t_26 = __nm_cat(&*(a1.clone()), &*(t_25));
t_27 = a3.f_0.clone();
t_28 = __nm_cat(&*(Arc::<str>::from(": is stored under another id, ")), &*(t_27));
t_29 = __nm_cat(&*(t_26), &*(t_28));
r_30 = { let mut __t = a6; let __v = t_29; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_30 = a6;
}
r_31 = r_30;
}
r_67 = r_31;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_32 = __f0.clone();
t_33 = a3.f_0.clone();
t_34 = k_strata_kernel_templates_is_name_127d28c7(t_33);
t_35 = ((t_34) ^ (1u8));
if (t_35) != 0 {
t_36 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_37 = ((t_36) ^ (1u8));
if (t_37) != 0 {
t_38 = a2.f_0.clone();
t_39 = __nm_cat(&*(Arc::<str>::from(" template ")), &*(t_38));
t_40 = __nm_cat(&*(a1.clone()), &*(t_39));
t_41 = a3.f_0.clone();
t_42 = __nm_cat(&*(Arc::<str>::from(": is stored under another id, ")), &*(t_41));
t_43 = __nm_cat(&*(t_40), &*(t_42));
r_44 = { let mut __t = a6; let __v = t_43; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_44 = a6;
}
t_45 = a2.f_0.clone();
t_46 = __nm_cat(&*(Arc::<str>::from(" template ")), &*(t_45));
t_47 = __nm_cat(&*(a1.clone()), &*(t_46));
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(": the id is lower-case letters, digits and underscores, beginning with a letter")));
r_58 = { let mut __t = r_44; let __v = t_48; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
t_49 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_50 = ((t_49) ^ (1u8));
if (t_50) != 0 {
t_51 = a2.f_0.clone();
t_52 = __nm_cat(&*(Arc::<str>::from(" template ")), &*(t_51));
t_53 = __nm_cat(&*(a1.clone()), &*(t_52));
t_54 = a3.f_0.clone();
t_55 = __nm_cat(&*(Arc::<str>::from(": is stored under another id, ")), &*(t_54));
t_56 = __nm_cat(&*(t_53), &*(t_55));
r_57 = { let mut __t = a6; let __v = t_56; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_57 = a6;
}
r_58 = r_57;
}
t_59 = a2.f_0.clone();
t_60 = __nm_cat(&*(Arc::<str>::from(" template ")), &*(t_59));
t_61 = __nm_cat(&*(a1.clone()), &*(t_60));
t_62 = a4.f_0.clone();
t_63 = __nm_cat(&*(Arc::<str>::from(" ")), &*(v_32));
t_64 = __nm_cat(&*(t_62), &*(t_63));
t_65 = __nm_cat(&*(Arc::<str>::from(": the ")), &*(t_64));
t_66 = __nm_cat(&*(t_61), &*(t_65));
r_67 = { let mut __t = r_58; let __v = t_66; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_68 = r_67;
t_70 = 0u64;
t_71 = (t_3.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.templates.template_problems");
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = t_3[__nm_ix(t_70)].clone();
t_73 = a2.f_0.clone();
t_74 = __nm_cat(&*(Arc::<str>::from(" template ")), &*(t_73));
t_75 = __nm_cat(&*(a1.clone()), &*(t_74));
t_76 = __nm_cat(&*(Arc::<str>::from(": the body ")), &*(t_69));
t_77 = __nm_cat(&*(t_75), &*(t_76));
{ let __v = t_77; __nm_push("strata.kernel.templates.template_problems", &mut t_68, __v); }
t_70 = (t_70).wrapping_add(1u64);
}
t_78 = t_68;
t_80 = 0u64;
t_81 = (t_2.len() as u64);
'l_L_82: loop {
__nm_tick("strata.kernel.templates.template_problems");
if ((((t_80) >= (t_81)) as u8)) != 0 {
break 'l_L_82;
} else {
}
t_79 = t_2[__nm_ix(t_80)].clone();
t_83 = a0.f_18.clone();
{ let __nm_s = t_83;
match &*__nm_s.v {
__nm_Tstd_Option_b7b7d024::C0 => {
r_86 = 0u8;
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
v_84 = __f0.clone();
t_85 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_86 = k_std_map_has_e04d1dcc_u(t_85, v_84, t_79.clone());
}
_ => {
__nm_trap();
}
}
}
t_87 = ((r_86) ^ (1u8));
if (t_87) != 0 {
t_88 = a2.f_0.clone();
t_89 = __nm_cat(&*(Arc::<str>::from(" template ")), &*(t_88));
t_90 = __nm_cat(&*(a1.clone()), &*(t_89));
t_91 = __nm_cat(&*(t_79), &*(Arc::<str>::from(", which the tenant does not define")));
t_92 = __nm_cat(&*(Arc::<str>::from(": the body places the token ")), &*(t_91));
t_93 = __nm_cat(&*(t_90), &*(t_92));
r_94 = { let mut __t = t_78; let __v = t_93; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_94 = t_78;
}
t_78 = r_94;
t_80 = (t_80).wrapping_add(1u64);
}
return t_78;
}

