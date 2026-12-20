#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_char_cyc_2::*;
use nmk_std_char_cyc_3::*;
use nmk_std_char_cyc_4::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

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

pub fn k_strata_kernel_templates_is_template_chan_9a9c6a4f(mut a0: Tstrata_types_SchemaChange) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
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
let mut v_65: Arc<str> = Arc::<str>::from("");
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
let mut v_85: Arc<str> = Arc::<str>::from("");
let mut v_86: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_87: Arc<str> = Arc::<str>::from("");
let mut v_88: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_89: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_90: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_91: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_92: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
v_7 = __f3.clone();
v_8 = __f4.clone();
v_9 = __f5.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_16 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_19 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_20 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_21 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_22 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_23 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_24 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_25 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_26 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_27 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_28 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_29 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_30 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_31 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_32 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_37 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_38 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_39 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_40 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_41 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_42 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_43 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_44 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_47 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_50 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_53 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_56 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_59 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_60 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_61 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_62 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_63 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_64 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_65 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_66 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_67 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_70 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_71 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
v_74 = __f2.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
v_77 = __f2.clone();
v_78 = __f3.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
v_81 = __f2.clone();
v_82 = __f3.clone();
v_83 = __f4.clone();
v_84 = __f5.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_87 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_88 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_89 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_90 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_91 = __f0.clone();
r_92 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_92;
}

