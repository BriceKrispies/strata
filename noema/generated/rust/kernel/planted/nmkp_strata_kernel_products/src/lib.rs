#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_debug_cyc_1::*;
use nmkp_strata_kernel_debug_cyc_2::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_kernel_ui::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;
use nmkp_strata_types_3::*;

pub fn k_strata_kernel_products_BUNDLE_INSTALL_83de7545(mut a0: u8) -> Arc<String> {
return k_strata_kernel_products_BUNDLE_INSTALL_83de7545_kd51613bf();
}

fn k_strata_kernel_products_BUNDLE_INSTALL_83de7545_kd51613bf__nm_init() -> Arc<String> {
return Arc::new(String::from("bundle-install"));
}

pub fn k_strata_kernel_products_BUNDLE_INSTALL_83de7545_kd51613bf() -> Arc<String> { __nm_konst(2184738167330157802u64, "k_strata_kernel_products_BUNDLE_INSTALL_83de7545_kd51613bf", k_strata_kernel_products_BUNDLE_INSTALL_83de7545_kd51613bf__nm_init) }

pub fn k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307(mut a0: u8) -> Arc<String> {
return k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307_ke4df9c17();
}

fn k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307_ke4df9c17__nm_init() -> Arc<String> {
return Arc::new(String::from("__staging"));
}

pub fn k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307_ke4df9c17() -> Arc<String> { __nm_konst(1580754678275034233u64, "k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307_ke4df9c17", k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307_ke4df9c17__nm_init) }

pub fn k_strata_kernel_products_apply_ae07703d_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_14: Arc<String> = Arc::new(String::new());
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_17: u8 = 0u8;
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_23: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_40: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_45: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_46: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_51: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_56: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_61: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_66: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_71: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_76: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_81: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_86: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_91: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_96: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_101: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_106: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_111: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_116: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_121: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_122: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_127: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_128: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_133: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_138: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_143: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_148: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_153: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_158: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_163: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_168: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_169: Arc<String> = Arc::new(String::new());
let mut t_170: Arc<String> = Arc::new(String::new());
let mut t_171: Arc<String> = Arc::new(String::new());
let mut t_172: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_173: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_174: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_175: Arc<String> = Arc::new(String::new());
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_179: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_180: Arc<String> = Arc::new(String::new());
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_184: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_185: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_186: Arc<String> = Arc::new(String::new());
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut t_189: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_190: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_191: Arc<String> = Arc::new(String::new());
let mut t_192: Arc<String> = Arc::new(String::new());
let mut t_193: Arc<String> = Arc::new(String::new());
let mut t_194: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_195: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_196: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Arc<String> = Arc::new(String::new());
let mut t_200: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_201: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_202: Arc<String> = Arc::new(String::new());
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_206: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_207: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_208: Arc<String> = Arc::new(String::new());
let mut t_209: Arc<String> = Arc::new(String::new());
let mut t_210: Arc<String> = Arc::new(String::new());
let mut t_211: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_212: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_213: Arc<String> = Arc::new(String::new());
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: Arc<String> = Arc::new(String::new());
let mut t_216: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_217: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_218: u8 = 0u8;
let mut t_219: Arc<String> = Arc::new(String::new());
let mut t_220: Arc<String> = Arc::new(String::new());
let mut t_221: Arc<String> = Arc::new(String::new());
let mut t_222: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_223: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_224: Arc<String> = Arc::new(String::new());
let mut t_225: Arc<String> = Arc::new(String::new());
let mut t_226: Arc<String> = Arc::new(String::new());
let mut t_227: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_228: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_229: Arc<String> = Arc::new(String::new());
let mut t_230: Arc<String> = Arc::new(String::new());
let mut t_231: Arc<String> = Arc::new(String::new());
let mut t_232: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_233: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_234: Arc<String> = Arc::new(String::new());
let mut t_235: Arc<String> = Arc::new(String::new());
let mut t_236: Arc<String> = Arc::new(String::new());
let mut t_237: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_238: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Arc<String> = Arc::new(String::new());
let mut t_241: Arc<String> = Arc::new(String::new());
let mut t_242: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_243: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_244: Arc<String> = Arc::new(String::new());
let mut t_245: Arc<String> = Arc::new(String::new());
let mut t_246: Arc<String> = Arc::new(String::new());
let mut t_247: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_248: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Arc<String> = Arc::new(String::new());
let mut t_251: Arc<String> = Arc::new(String::new());
let mut t_252: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_253: Arc<String> = Arc::new(String::new());
let mut t_254: Arc<String> = Arc::new(String::new());
let mut t_255: Arc<String> = Arc::new(String::new());
let mut t_256: Arc<String> = Arc::new(String::new());
let mut t_257: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_258: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_259: Arc<String> = Arc::new(String::new());
let mut t_260: Arc<String> = Arc::new(String::new());
let mut t_261: Arc<String> = Arc::new(String::new());
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Arc<String> = Arc::new(String::new());
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_266: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut t_267: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut t_268: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut v_269: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut t_270: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut t_271: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut r_272: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_273: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_274: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_275: Arc<String> = Arc::new(String::new());
let mut t_276: Arc<String> = Arc::new(String::new());
let mut t_277: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_278: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut t_279: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut t_280: Tstd_Option_a250239d = Tstd_Option_a250239d::__nm_zero();
let mut t_281: Arc<String> = Arc::new(String::new());
let mut t_282: Arc<String> = Arc::new(String::new());
let mut t_283: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_284: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_285: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut x_286: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut t_287: Arc<String> = Arc::new(String::new());
let mut t_288: Arc<String> = Arc::new(String::new());
let mut t_289: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_290: Big = Big::default();
let mut t_291: Big = Big::default();
let mut t_292: u8 = 0u8;
let mut r_293: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_294: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_295: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_296: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_297: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_298: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_299: Arc<String> = Arc::new(String::new());
let mut t_300: Arc<String> = Arc::new(String::new());
let mut t_301: Arc<String> = Arc::new(String::new());
let mut t_302: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_303: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_304: Arc<String> = Arc::new(String::new());
let mut t_305: Arc<String> = Arc::new(String::new());
let mut t_306: Arc<String> = Arc::new(String::new());
let mut t_307: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_308: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_309: Arc<String> = Arc::new(String::new());
let mut t_310: Arc<String> = Arc::new(String::new());
let mut t_311: Arc<String> = Arc::new(String::new());
let mut t_312: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_313: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_314: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_315: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_316: Arc<String> = Arc::new(String::new());
let mut t_317: Arc<String> = Arc::new(String::new());
let mut t_318: Arc<String> = Arc::new(String::new());
let mut t_319: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_320: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_321: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_322: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_323: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_324: Arc<String> = Arc::new(String::new());
let mut t_325: Arc<String> = Arc::new(String::new());
let mut t_326: Arc<String> = Arc::new(String::new());
let mut t_327: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_328: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_329: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_330: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_331: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_332: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_333: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_334: Arc<String> = Arc::new(String::new());
let mut t_335: Arc<String> = Arc::new(String::new());
let mut t_336: Arc<String> = Arc::new(String::new());
let mut t_337: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_338: Arc<String> = Arc::new(String::new());
let mut v_339: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_340: Arc<String> = Arc::new(String::new());
let mut t_341: Arc<String> = Arc::new(String::new());
let mut t_342: Arc<String> = Arc::new(String::new());
let mut t_343: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_344: Arc<String> = Arc::new(String::new());
let mut t_345: Arc<String> = Arc::new(String::new());
let mut t_346: Arc<String> = Arc::new(String::new());
let mut t_347: Arc<String> = Arc::new(String::new());
let mut t_348: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_349: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_350: Arc<String> = Arc::new(String::new());
let mut t_351: Arc<String> = Arc::new(String::new());
let mut t_352: Arc<String> = Arc::new(String::new());
let mut t_353: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_354: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_355: Arc<String> = Arc::new(String::new());
let mut t_356: Arc<String> = Arc::new(String::new());
let mut t_357: Arc<String> = Arc::new(String::new());
let mut t_358: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_359: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_360: Arc<String> = Arc::new(String::new());
let mut t_361: Arc<String> = Arc::new(String::new());
let mut t_362: Arc<String> = Arc::new(String::new());
let mut t_363: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_364: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_365: Arc<String> = Arc::new(String::new());
let mut t_366: Arc<String> = Arc::new(String::new());
let mut t_367: Arc<String> = Arc::new(String::new());
let mut t_368: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_369: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_3 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_4)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_5, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
t_8 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_9 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_10)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_11, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
v_14 = __f2.clone();
v_15 = __f3.clone();
v_16 = __f4.clone();
v_17 = __f5.clone();
t_18 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_19 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_20)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_21, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
t_24 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_25 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_26)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_27, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
t_30 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_31 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_32 = __nm_cat(t_30, &*{t_31});
t_33 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_32)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_33, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
t_36 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_37 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_38)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_39, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_40 = __f0.clone();
t_41 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_42 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_43 = __nm_cat(t_41, &*{t_42});
t_44 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_43)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_44, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
t_47 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_48 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_49 = __nm_cat(t_47, &*{t_48});
t_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_49)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_50, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_51 = __f0.clone();
t_52 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_53 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_54 = __nm_cat(t_52, &*{t_53});
t_55 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_54)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_55, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_56 = __f0.clone();
t_57 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_58 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_59)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_60, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_61 = __f0.clone();
t_62 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_63 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_64)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_65, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_66 = __f0.clone();
t_67 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_68 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_69 = __nm_cat(t_67, &*{t_68});
t_70 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_69)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_70, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_71 = __f0.clone();
t_72 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_73 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_74)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_75, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_76 = __f0.clone();
t_77 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_78 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_79 = __nm_cat(t_77, &*{t_78});
t_80 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_79)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_80, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_81 = __f0.clone();
t_82 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_83 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_84 = __nm_cat(t_82, &*{t_83});
t_85 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_84)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_85, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_86 = __f0.clone();
t_87 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_88 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_89)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_90, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_91 = __f0.clone();
t_92 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_93 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_94 = __nm_cat(t_92, &*{t_93});
t_95 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_94)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_95, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_96 = __f0.clone();
t_97 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_98 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_99)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_100, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_101 = __f0.clone();
t_102 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_103 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_104 = __nm_cat(t_102, &*{t_103});
t_105 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_104)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_105, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_106 = __f0.clone();
t_107 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_108 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_109 = __nm_cat(t_107, &*{t_108});
t_110 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_109)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_110, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_111 = __f0.clone();
t_112 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_113 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_114 = __nm_cat(t_112, &*{t_113});
t_115 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_114)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_115, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_116 = __f0.clone();
t_117 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_118 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_119)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_120, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_121 = __f0.clone();
v_122 = __f1.clone();
t_123 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_124 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_125 = __nm_cat(t_123, &*{t_124});
t_126 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_125)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_126, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_127 = __f0.clone();
v_128 = __f1.clone();
t_129 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_130 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_131 = __nm_cat(t_129, &*{t_130});
t_132 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_131)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_132, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_133 = __f0.clone();
t_134 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_135 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_136 = __nm_cat(t_134, &*{t_135});
t_137 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_136)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_137, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_138 = __f0.clone();
t_139 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_140 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_141 = __nm_cat(t_139, &*{t_140});
t_142 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_141)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_142, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_143 = __f0.clone();
t_144 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_145 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_146 = __nm_cat(t_144, &*{t_145});
t_147 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_146)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_147, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_148 = __f0.clone();
t_149 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_150 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_151 = __nm_cat(t_149, &*{t_150});
t_152 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_151)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_152, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_153 = __f0.clone();
t_154 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_155 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_156 = __nm_cat(t_154, &*{t_155});
t_157 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_156)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_157, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_158 = __f0.clone();
t_159 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_160 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_161 = __nm_cat(t_159, &*{t_160});
t_162 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_161)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_162, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_163 = __f0.clone();
t_164 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_165 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_166 = __nm_cat(t_164, &*{t_165});
t_167 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_166)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_167, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_168 = __f0.clone();
t_169 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_170 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_171 = __nm_cat(t_169, &*{t_170});
t_172 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_171)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_172, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_173 = __f0.clone();
v_174 = __f1.clone();
t_175 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_176 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_177 = __nm_cat(t_175, &*{t_176});
t_178 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_177)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_178, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_179 = __f0.clone();
t_180 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_181 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_182 = __nm_cat(t_180, &*{t_181});
t_183 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_182)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_183, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_184 = __f0.clone();
v_185 = __f1.clone();
t_186 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_187 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_188 = __nm_cat(t_186, &*{t_187});
t_189 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_188)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_189, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_190 = __f0.clone();
t_191 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_192 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_193 = __nm_cat(t_191, &*{t_192});
t_194 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_193)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_194, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_195 = __f0.clone();
v_196 = __f1.clone();
t_197 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_198 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_199 = __nm_cat(t_197, &*{t_198});
t_200 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_199)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_200, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_201 = __f0.clone();
t_202 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_203 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_204 = __nm_cat(t_202, &*{t_203});
t_205 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_204)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_205, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_206 = __f0.clone();
v_207 = __f1.clone();
t_208 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_209 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_210 = __nm_cat(t_208, &*{t_209});
t_211 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_210)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_211, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_212 = __f0.clone();
t_213 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_214 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_215 = __nm_cat(t_213, &*{t_214});
t_216 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_215)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_216, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_217 = __f0.clone();
v_218 = __f1.clone();
t_219 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_220 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_221 = __nm_cat(t_219, &*{t_220});
t_222 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_221)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_222, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_223 = __f0.clone();
t_224 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_225 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_226 = __nm_cat(t_224, &*{t_225});
t_227 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_226)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_227, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_228 = __f0.clone();
t_229 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_230 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_231 = __nm_cat(t_229, &*{t_230});
t_232 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_231)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_232, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_233 = __f0.clone();
t_234 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_235 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_236 = __nm_cat(t_234, &*{t_235});
t_237 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_236)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_237, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_238 = __f0.clone();
t_239 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_240 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_241 = __nm_cat(t_239, &*{t_240});
t_242 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_241)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_242, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_243 = __f0.clone();
t_244 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_245 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_246 = __nm_cat(t_244, &*{t_245});
t_247 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_246)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_247, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_248 = __f0.clone();
t_249 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_250 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_251 = __nm_cat(t_249, &*{t_250});
t_252 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_251)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_252, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_253 = __f0.clone();
t_254 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_255 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_256 = __nm_cat(t_254, &*{t_255});
t_257 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_256)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_257, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_258 = __f0.clone();
t_259 = k_strata_kernel_products_apply_ae07703d_u_k31802192();
t_260 = v_258.f_0.f_0.clone();
t_261 = __nm_cat(t_259, &*{t_260});
t_262 = k_strata_kernel_products_apply_ae07703d_u_kaa808e72();
t_263 = __nm_cat(t_261, &*{t_262});
t_264 = __nm_cat(t_263, &*{v_258.f_1.clone()});
t_265 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_264)) };
{ let __nm_s = a0.f_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7acb0ed7::C0 => {
t_266 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
t_267 = k_std_map_empty_f80e6202();
t_268 = k_std_map_insert_282c3bd8_u(t_266, t_267, v_258.f_0.clone(), v_258.clone());
r_272 = Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C1(t_268)) };
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
v_269 = __f0;
t_270 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
t_271 = k_std_map_insert_282c3bd8_u(t_270, v_269, v_258.f_0.clone(), v_258.clone());
r_272 = Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C1(t_271)) };
}
_ => {
__nm_trap();
}
}
}
t_273 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: r_272, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_265, f_1: t_273 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_274 = __f0.clone();
{ let __nm_s = a0.f_19.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7acb0ed7::C0 => {
t_275 = k_strata_kernel_products_apply_ae07703d_u_ke5827157();
t_276 = __nm_cat(t_275, &*{v_274.f_0});
t_277 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_276)) };
r_296 = Tstd_Tuple2_19b4253f { f_0: t_277, f_1: a0 };
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
v_278 = __f0.clone();
t_279 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
t_280 = k_std_map_get_a13c5efa_u(t_279, v_278.clone(), v_274.clone());
{ let __nm_s = t_280;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a250239d::C0 => {
t_281 = k_strata_kernel_products_apply_ae07703d_u_ke5827157();
t_282 = __nm_cat(t_281, &*{v_274.f_0});
t_283 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_282)) };
r_295 = Tstd_Tuple2_19b4253f { f_0: t_283, f_1: a0 };
}
__nm_Tstd_Option_a250239d::C1(__f0) => {
v_284 = __f0;
t_285 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
x_286 = k_std_map_remove_19f6969d_u(t_285, v_278, v_274.clone());
t_287 = k_strata_kernel_products_apply_ae07703d_u_k1168f2ad();
t_288 = __nm_cat(t_287, &*{v_274.f_0});
t_289 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_288)) };
t_290 = k_std_map_size_aff80e60(x_286.clone());
t_291 = Big::S(0i64);
t_292 = __nm_beq(t_290, t_291);
if (t_292) != 0 {
r_293 = k_strata_kernel_products_apply_ae07703d_u_ke2c59e81();
} else {
r_293 = Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C1(x_286)) };
}
t_294 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: r_293, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_295 = Tstd_Tuple2_19b4253f { f_0: t_289, f_1: t_294 };
}
_ => {
__nm_trap();
}
}
}
r_296 = r_295;
}
_ => {
__nm_trap();
}
}
}
r_369 = r_296;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_297 = __f0.clone();
v_298 = __f1.clone();
t_299 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_300 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_301 = __nm_cat(t_299, &*{t_300});
t_302 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_301)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_302, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_303 = __f0.clone();
t_304 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_305 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_306 = __nm_cat(t_304, &*{t_305});
t_307 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_306)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_307, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_308 = __f0.clone();
t_309 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_310 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_311 = __nm_cat(t_309, &*{t_310});
t_312 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_311)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_312, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_313 = __f0.clone();
v_314 = __f1.clone();
v_315 = __f2.clone();
t_316 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_317 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_318 = __nm_cat(t_316, &*{t_317});
t_319 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_318)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_319, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_320 = __f0.clone();
v_321 = __f1.clone();
v_322 = __f2.clone();
v_323 = __f3.clone();
t_324 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_325 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_326 = __nm_cat(t_324, &*{t_325});
t_327 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_326)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_327, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_328 = __f0.clone();
v_329 = __f1.clone();
v_330 = __f2.clone();
v_331 = __f3.clone();
v_332 = __f4.clone();
v_333 = __f5.clone();
t_334 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_335 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_336 = __nm_cat(t_334, &*{t_335});
t_337 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_336)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_337, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_338 = __f0.clone();
v_339 = __f1.clone();
t_340 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_341 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_342 = __nm_cat(t_340, &*{t_341});
t_343 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_342)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_343, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_344 = __f0.clone();
t_345 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_346 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_347 = __nm_cat(t_345, &*{t_346});
t_348 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_347)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_348, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_349 = __f0.clone();
t_350 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_351 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_352 = __nm_cat(t_350, &*{t_351});
t_353 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_352)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_353, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_354 = __f0.clone();
t_355 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_356 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_357 = __nm_cat(t_355, &*{t_356});
t_358 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_357)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_358, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_359 = __f0.clone();
t_360 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_361 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_362 = __nm_cat(t_360, &*{t_361});
t_363 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_362)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_363, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_364 = __f0.clone();
t_365 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_366 = k_strata_kernel_products_apply_ae07703d_u_k8634d717();
t_367 = __nm_cat(t_365, &*{t_366});
t_368 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_367)) };
r_369 = Tstd_Tuple2_19b4253f { f_0: t_368, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_369;
}

fn k_strata_kernel_products_apply_ae07703d_u_k1168f2ad__nm_init() -> Arc<String> {
return Arc::new(String::from("remove product "));
}

pub fn k_strata_kernel_products_apply_ae07703d_u_k1168f2ad() -> Arc<String> { __nm_konst(14727589676473639152u64, "k_strata_kernel_products_apply_ae07703d_u_k1168f2ad", k_strata_kernel_products_apply_ae07703d_u_k1168f2ad__nm_init) }

fn k_strata_kernel_products_apply_ae07703d_u_k31802192__nm_init() -> Arc<String> {
return Arc::new(String::from("record product "));
}

pub fn k_strata_kernel_products_apply_ae07703d_u_k31802192() -> Arc<String> { __nm_konst(4423299597037850900u64, "k_strata_kernel_products_apply_ae07703d_u_k31802192", k_strata_kernel_products_apply_ae07703d_u_k31802192__nm_init) }

fn k_strata_kernel_products_apply_ae07703d_u_k8634d717__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a change of a product record"));
}

pub fn k_strata_kernel_products_apply_ae07703d_u_k8634d717() -> Arc<String> { __nm_konst(2134158002028479462u64, "k_strata_kernel_products_apply_ae07703d_u_k8634d717", k_strata_kernel_products_apply_ae07703d_u_k8634d717__nm_init) }

fn k_strata_kernel_products_apply_ae07703d_u_kaa808e72__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_products_apply_ae07703d_u_kaa808e72() -> Arc<String> { __nm_konst(11037385998053157023u64, "k_strata_kernel_products_apply_ae07703d_u_kaa808e72", k_strata_kernel_products_apply_ae07703d_u_kaa808e72__nm_init) }

fn k_strata_kernel_products_apply_ae07703d_u_ke2c59e81__nm_init() -> Tstd_Option_7acb0ed7 {
return Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) };
}

pub fn k_strata_kernel_products_apply_ae07703d_u_ke2c59e81() -> Tstd_Option_7acb0ed7 { __nm_konst(5831412872191041758u64, "k_strata_kernel_products_apply_ae07703d_u_ke2c59e81", k_strata_kernel_products_apply_ae07703d_u_ke2c59e81__nm_init) }

fn k_strata_kernel_products_apply_ae07703d_u_ke5827157__nm_init() -> Arc<String> {
return Arc::new(String::from("no product "));
}

pub fn k_strata_kernel_products_apply_ae07703d_u_ke5827157() -> Arc<String> { __nm_konst(14349808093564780976u64, "k_strata_kernel_products_apply_ae07703d_u_ke5827157", k_strata_kernel_products_apply_ae07703d_u_ke5827157__nm_init) }

pub fn k_strata_kernel_products_entity_14ddafbe_u(mut a0: Tstrata_types_EntityKind, mut a1: Arc<String>) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_0: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
t_0 = k_strata_kernel_products_entity_14ddafbe_u_kb0e91e1e();
t_1 = Tstrata_types_EntityRef { f_0: a0, f_1: a1 };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.products.entity", &mut __t, __v); __t };
}

fn k_strata_kernel_products_entity_14ddafbe_u_kb0e91e1e__nm_init() -> Arc<Vec<Tstrata_types_EntityRef>> {
return Arc::new(Vec::<Tstrata_types_EntityRef>::new());
}

pub fn k_strata_kernel_products_entity_14ddafbe_u_kb0e91e1e() -> Arc<Vec<Tstrata_types_EntityRef>> { __nm_konst(823602151703609993u64, "k_strata_kernel_products_entity_14ddafbe_u_kb0e91e1e", k_strata_kernel_products_entity_14ddafbe_u_kb0e91e1e__nm_init) }

pub fn k_strata_kernel_products_exists_61b212e0_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_EntityRef) -> Tstd_Option_eb5e3c8e {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_4: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_5: u8 = 0u8;
let mut v_6: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut r_9: u8 = 0u8;
let mut t_10: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_11: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_17: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_20: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_21: u8 = 0u8;
let mut v_22: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_23: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_24: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_25: u8 = 0u8;
let mut v_26: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_27: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_28: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut r_29: u8 = 0u8;
let mut v_30: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_31: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_32: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_33: u8 = 0u8;
let mut t_34: Tstd_Option_1b021e91 = Tstd_Option_1b021e91::__nm_zero();
let mut v_35: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_36: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_37: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut v_38: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_39: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_40: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut v_41: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_42: Arc<String> = Arc::new(String::new());
let mut x_43: Arc<String> = Arc::new(String::new());
let mut x_54: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut v_55: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut r_56: u8 = 0u8;
let mut v_57: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_58: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut r_59: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut r_60: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_61: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_62: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut t_63: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_64: u8 = 0u8;
let mut v_65: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_66: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut t_67: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_68: u8 = 0u8;
let mut v_69: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
let mut t_70: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut r_71: u8 = 0u8;
let mut v_72: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_73: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut t_74: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut r_75: u8 = 0u8;
let mut v_76: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_77: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_78: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_79: u8 = 0u8;
let mut v_80: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_81: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_82: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut r_83: u8 = 0u8;
let mut t_84: Tstd_Option_1fb2d2eb = Tstd_Option_1fb2d2eb::__nm_zero();
let mut v_85: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut r_86: u8 = 0u8;
let mut v_87: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_88: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>);
let mut t_89: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut r_90: u8 = 0u8;
let mut v_91: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut t_92: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>);
let mut t_93: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_94: u8 = 0u8;
let mut r_95: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
{ let __nm_s = a1.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EntityKind::C0 => {
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = Tstrata_types_ObjectTypeId { f_0: a1.f_1 };
t_2 = k_std_map_has_603daa88_u(t_0, a0.f_1, t_1);
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(t_2)) };
}
__nm_Tstrata_types_EntityKind::C1 => {
t_3 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_4 = Tstrata_types_RoleId { f_0: a1.f_1 };
t_5 = k_std_map_has_17017063_u(t_3, a0.f_2, t_4);
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(t_5)) };
}
__nm_Tstrata_types_EntityKind::C2 => {
{ let __nm_s = a0.f_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_036c948e::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
v_6 = __f0;
t_7 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { k_strata_types_CapabilityName_cmp_66e8d360(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>) };
t_8 = Tstrata_types_CapabilityName { f_0: a1.f_1 };
r_9 = k_std_map_has_0c120a9d_u(t_7, v_6, t_8);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_9)) };
}
__nm_Tstrata_types_EntityKind::C3 => {
t_10 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_11 = Tstrata_types_PolicyId { f_0: a1.f_1 };
t_12 = k_std_map_has_de378564_u(t_10, a0.f_6, t_11);
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(t_12)) };
}
__nm_Tstrata_types_EntityKind::C4 => {
t_13 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_14 = Tstrata_types_WorkflowId { f_0: a1.f_1 };
t_15 = k_std_map_has_7cb01060_u(t_13, a0.f_7, t_14);
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(t_15)) };
}
__nm_Tstrata_types_EntityKind::C5 => {
t_16 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_17 = Tstrata_types_QueryId { f_0: a1.f_1 };
t_18 = k_std_map_has_68c960c3_u(t_16, a0.f_8, t_17);
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(t_18)) };
}
__nm_Tstrata_types_EntityKind::C6 => {
t_19 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_20 = Tstrata_types_ViewId { f_0: a1.f_1 };
t_21 = k_std_map_has_eacd6021_u(t_19, a0.f_9, t_20);
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(t_21)) };
}
__nm_Tstrata_types_EntityKind::C7 => {
r_95 = k_strata_kernel_products_exists_61b212e0_u_k1d0d0bae();
}
__nm_Tstrata_types_EntityKind::C8 => {
{ let __nm_s = a0.f_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d569fa66::C0 => {
r_25 = 0u8;
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
v_22 = __f0;
t_23 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_24 = Tstrata_types_SettingId { f_0: a1.f_1 };
r_25 = k_std_map_has_cfe66c13_u(t_23, v_22, t_24);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_25)) };
}
__nm_Tstrata_types_EntityKind::C9 => {
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_29 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_26 = __f0;
t_27 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_28 = Tstrata_types_LedgerUnit { f_0: a1.f_1 };
r_29 = k_std_map_has_cccebae6_u(t_27, v_26.f_0, t_28);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_29)) };
}
__nm_Tstrata_types_EntityKind::C10 => {
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_33 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_30 = __f0;
t_31 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_32 = Tstrata_types_LedgerPoolName { f_0: a1.f_1 };
r_33 = k_std_map_has_b0354769_u(t_31, v_30.f_1, t_32);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_33)) };
}
__nm_Tstrata_types_EntityKind::C11 => {
t_34 = k_strata_kernel_products_ledger_limit_ref_2f7296c7(a1.f_1);
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1b021e91::C0 => {
r_60 = k_strata_kernel_products_exists_61b212e0_u_ke22b0d0b();
}
__nm_Tstd_Option_1b021e91::C1(__f0) => {
v_35 = __f0;
{ let __nm_s = v_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerDefinitionRef::C0(__f0) => {
v_36 = __f0;
r_59 = k_strata_kernel_products_exists_61b212e0_u_ke22b0d0b();
}
__nm_Tstrata_types_LedgerDefinitionRef::C1(__f0) => {
v_37 = __f0;
r_59 = k_strata_kernel_products_exists_61b212e0_u_ke22b0d0b();
}
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
v_38 = __f0;
v_39 = __f1;
v_40 = __f2;
{ let __nm_s = v_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
{ let __nm_s = v_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19a690c6::C0 => {
r_42 = k_strata_kernel_products_exists_61b212e0_u_k28b16d3d();
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_41 = __f0;
r_42 = v_41.f_0;
}
_ => {
__nm_trap();
}
}
}
x_43 = r_42;
x_54 = { let __c0 = v_38; let __c1 = x_43; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_products_exists_61b212e0_u_l_44(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_56 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_55 = __f0;
r_56 = k_std_array_any_b535d3c4_u(x_54, v_55.f_2);
}
_ => {
__nm_trap();
}
}
}
r_58 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_56)) };
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_57 = __f0;
r_58 = k_strata_kernel_products_exists_61b212e0_u_k1d0d0bae();
}
_ => {
__nm_trap();
}
}
}
r_59 = r_58;
}
_ => {
__nm_trap();
}
}
}
r_60 = r_59;
}
_ => {
__nm_trap();
}
}
}
r_95 = r_60;
}
__nm_Tstrata_types_EntityKind::C12 => {
{ let __nm_s = a0.f_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4aadd276::C0 => {
r_64 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_61 = __f0;
t_62 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
t_63 = Tstrata_types_TemplateId { f_0: a1.f_1 };
r_64 = k_std_map_has_5bd37e71_u(t_62, v_61, t_63);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_64)) };
}
__nm_Tstrata_types_EntityKind::C13 => {
{ let __nm_s = a0.f_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08182db2::C0 => {
r_68 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_65 = __f0;
t_66 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
t_67 = Tstrata_types_TemplateId { f_0: a1.f_1 };
r_68 = k_std_map_has_ed48918e_u(t_66, v_65, t_67);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_68)) };
}
__nm_Tstrata_types_EntityKind::C14 => {
{ let __nm_s = a0.f_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7b7d024::C0 => {
r_71 = 0u8;
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
v_69 = __f0;
t_70 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_71 = k_std_map_has_e04d1dcc_u(t_70, v_69, a1.f_1);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_71)) };
}
__nm_Tstrata_types_EntityKind::C15 => {
{ let __nm_s = a0.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_75 = 0u8;
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_72 = __f0;
t_73 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
t_74 = Tstrata_types_TriggerId { f_0: a1.f_1 };
r_75 = k_std_map_has_652e82ba_u(t_73, v_72, t_74);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_75)) };
}
__nm_Tstrata_types_EntityKind::C16 => {
{ let __nm_s = a0.f_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
r_79 = 0u8;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_76 = __f0;
t_77 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_78 = Tstrata_types_WorkflowId { f_0: a1.f_1 };
r_79 = k_std_map_has_c4ce051a_u(t_77, v_76, t_78);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_79)) };
}
__nm_Tstrata_types_EntityKind::C17 => {
{ let __nm_s = a0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_83 = 0u8;
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_80 = __f0;
t_81 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_82 = Tstrata_types_TenantOperationId { f_0: a1.f_1 };
r_83 = k_std_map_has_62d58222_u(t_81, v_80, t_82);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_83)) };
}
__nm_Tstrata_types_EntityKind::C18 => {
t_84 = k_strata_kernel_ui_element_745b5b04_u(a0, a1.f_1);
{ let __nm_s = t_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1fb2d2eb::C0 => {
r_86 = 0u8;
}
__nm_Tstd_Option_1fb2d2eb::C1(__f0) => {
v_85 = __f0;
r_86 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_86)) };
}
__nm_Tstrata_types_EntityKind::C19 => {
{ let __nm_s = a0.f_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ad3387a8::C0 => {
r_90 = 0u8;
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
v_87 = __f0;
t_88 = { (Arc::new(move |_a0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { k_strata_types_HoldRuleId_cmp_8eca5ded(_a0) }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>) };
t_89 = Tstrata_types_HoldRuleId { f_0: a1.f_1 };
r_90 = k_std_map_has_549458a0_u(t_88, v_87, t_89);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_90)) };
}
__nm_Tstrata_types_EntityKind::C20 => {
{ let __nm_s = a0.f_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a89b1db4::C0 => {
r_94 = 0u8;
}
__nm_Tstd_Option_a89b1db4::C1(__f0) => {
v_91 = __f0;
t_92 = { (Arc::new(move |_a0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { k_strata_types_SeparationId_cmp_674b3f4b(_a0) }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>) };
t_93 = Tstrata_types_SeparationId { f_0: a1.f_1 };
r_94 = k_std_map_has_9bc28bfd_u(t_92, v_91, t_93);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_94)) };
}
_ => {
__nm_trap();
}
}
}
return r_95;
}

fn k_strata_kernel_products_exists_61b212e0_u_k1d0d0bae__nm_init() -> Tstd_Option_eb5e3c8e {
return Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
}

pub fn k_strata_kernel_products_exists_61b212e0_u_k1d0d0bae() -> Tstd_Option_eb5e3c8e { __nm_konst(13295622850038654262u64, "k_strata_kernel_products_exists_61b212e0_u_k1d0d0bae", k_strata_kernel_products_exists_61b212e0_u_k1d0d0bae__nm_init) }

fn k_strata_kernel_products_exists_61b212e0_u_k28b16d3d__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_products_exists_61b212e0_u_k28b16d3d() -> Arc<String> { __nm_konst(6166002676112699814u64, "k_strata_kernel_products_exists_61b212e0_u_k28b16d3d", k_strata_kernel_products_exists_61b212e0_u_k28b16d3d__nm_init) }

fn k_strata_kernel_products_exists_61b212e0_u_ke22b0d0b__nm_init() -> Tstd_Option_eb5e3c8e {
return Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(0u8)) };
}

pub fn k_strata_kernel_products_exists_61b212e0_u_ke22b0d0b() -> Tstd_Option_eb5e3c8e { __nm_konst(13154517656692396385u64, "k_strata_kernel_products_exists_61b212e0_u_ke22b0d0b", k_strata_kernel_products_exists_61b212e0_u_ke22b0d0b__nm_init) }

pub fn k_strata_kernel_products_exists_61b212e0_u_l_44(mut cp_45: Tstrata_types_LedgerUnit, mut cp_51: Arc<String>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_46: u8 = 0u8;
let mut v_47: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_48: u8 = 0u8;
let mut v_49: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_50: Arc<String> = Arc::new(String::new());
let mut t_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
t_46 = k_strata_types_LedgerUnit_eq_f08e7539_u(a0.f_0, cp_45);
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_48 = 1u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_47 = __f0;
r_48 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19a690c6::C0 => {
r_50 = k_strata_kernel_products_exists_61b212e0_u_k28b16d3d();
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_49 = __f0;
r_50 = v_49.f_0;
}
_ => {
__nm_trap();
}
}
}
t_52 = __nm_seq(&*{r_50}, &*{cp_51});
t_53 = ((r_48) & (t_52));
return ((t_46) & (t_53));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Option_ac72a09a {
let mut t_0: Tstd_Tuple2_978c4f4b = Tstd_Tuple2_978c4f4b::__nm_zero();
let mut t_1: Tstd_Tuple2_978c4f4b = Tstd_Tuple2_978c4f4b::__nm_zero();
let mut t_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_14: Arc<String> = Arc::new(String::new());
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_17: u8 = 0u8;
let mut t_18: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_21: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_23: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_27: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_28: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_29: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_30: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_31: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_32: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_33: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_34: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_35: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_36: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_37: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_38: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_39: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_40: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_41: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_42: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_43: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_44: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_45: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_46: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_47: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_48: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_49: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_50: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_51: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_52: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_53: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_54: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_55: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_56: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_57: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_58: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_59: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_60: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_63: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_64: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_65: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_66: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_67: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_68: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_69: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_70: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_71: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_72: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_73: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_74: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_75: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_76: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_77: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_78: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_79: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_80: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_81: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_82: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_85: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_87: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_90: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_92: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_94: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_95: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_97: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_98: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_99: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_100: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_102: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_104: u8 = 0u8;
let mut t_105: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_106: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_107: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_108: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_109: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_110: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_111: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_112: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_113: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_114: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_115: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_116: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_117: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_118: Arc<String> = Arc::new(String::new());
let mut t_119: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_120: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_121: Tstd_Option_a250239d = Tstd_Option_a250239d::__nm_zero();
let mut t_122: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_123: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_124: u8 = 0u8;
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_134: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_135: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut t_136: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut r_137: Tstd_Tuple2_978c4f4b = Tstd_Tuple2_978c4f4b::__nm_zero();
let mut r_138: Tstd_Tuple2_978c4f4b = Tstd_Tuple2_978c4f4b::__nm_zero();
let mut v_139: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_140: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_141: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut t_142: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_144: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_145: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_146: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_147: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_148: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_149: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_150: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_151: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_152: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_153: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_154: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_155: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_156: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_157: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_158: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_159: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_160: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_161: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_162: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_163: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_164: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_165: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_166: Arc<String> = Arc::new(String::new());
let mut v_167: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_168: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_169: Arc<String> = Arc::new(String::new());
let mut t_170: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_171: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_172: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_173: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_174: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_175: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_176: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_177: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_178: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_179: Tstd_Tuple2_978c4f4b = Tstd_Tuple2_978c4f4b::__nm_zero();
let mut v_180: Arc<String> = Arc::new(String::new());
let mut r_181: Tstd_Tuple2_978c4f4b = Tstd_Tuple2_978c4f4b::__nm_zero();
let mut t_182: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_183: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_184: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_185: u64 = 0u64;
let mut t_186: u64 = 0u64;
let mut t_188: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut t_189: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_190: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_191: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_192: u64 = 0u64;
let mut t_193: u64 = 0u64;
let mut t_195: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut v_196: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_197: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut t_198: u8 = 0u8;
let mut t_199: Arc<String> = Arc::new(String::new());
let mut r_200: Arc<String> = Arc::new(String::new());
let mut t_201: Arc<String> = Arc::new(String::new());
let mut t_202: Arc<String> = Arc::new(String::new());
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut t_206: Arc<String> = Arc::new(String::new());
let mut t_207: Arc<String> = Arc::new(String::new());
let mut t_208: Arc<String> = Arc::new(String::new());
let mut t_209: Arc<String> = Arc::new(String::new());
let mut r_210: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_211: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_212: Arc<String> = Arc::new(String::new());
let mut r_213: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_214: Arc<String> = Arc::new(String::new());
let mut r_215: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_216: Arc<String> = Arc::new(String::new());
let mut r_217: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_strata_kernel_products_foreign_change_01e81e35_u_kc64c445f();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.products.foreign_change");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_6 = __f0;
v_7 = __f1;
t_8 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_8, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_9 = __f0;
v_10 = __f1;
t_11 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_11, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_12 = __f0;
v_13 = __f1;
v_14 = __f2;
v_15 = __f3;
v_16 = __f4;
v_17 = __f5;
t_18 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_18, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
t_21 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_21, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_22 = __f0;
v_23 = __f1;
t_24 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_24, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_25 = __f0;
v_26 = __f1;
t_27 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_27, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_28 = __f0;
t_29 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_29, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_30 = __f0;
v_31 = __f1;
t_32 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_32, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_33 = __f0;
t_34 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_34, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_35 = __f0;
t_36 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_36, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_37 = __f0;
t_38 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_38, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_39 = __f0;
t_40 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_40, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_41 = __f0;
t_42 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_42, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_43 = __f0;
t_44 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_44, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_45 = __f0;
t_46 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_46, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_47 = __f0;
t_48 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_48, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_49 = __f0;
t_50 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_50, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_51 = __f0;
t_52 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_52, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_53 = __f0;
t_54 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_54, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_55 = __f0;
t_56 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_56, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_57 = __f0;
t_58 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_58, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_59 = __f0;
t_60 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_60, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_61 = __f0;
v_62 = __f1;
t_63 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_63, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_64 = __f0;
v_65 = __f1;
t_66 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_66, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_67 = __f0;
t_68 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_68, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_69 = __f0;
t_70 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_70, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_71 = __f0;
t_72 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_72, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_73 = __f0;
t_74 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_74, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_75 = __f0;
t_76 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_76, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_77 = __f0;
t_78 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_78, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_79 = __f0;
t_80 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_80, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_81 = __f0;
t_82 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_82, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_83 = __f0;
v_84 = __f1;
t_85 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_85, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_86 = __f0;
t_87 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_87, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_88 = __f0;
v_89 = __f1;
t_90 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_90, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_91 = __f0;
t_92 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_92, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_93 = __f0;
v_94 = __f1;
t_95 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_95, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_96 = __f0;
t_97 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_97, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_98 = __f0;
v_99 = __f1;
t_100 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_100, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_101 = __f0;
t_102 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_102, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_103 = __f0;
v_104 = __f1;
t_105 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_105, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_106 = __f0;
t_107 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_107, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_108 = __f0;
t_109 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_109, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_110 = __f0;
t_111 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_111, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_112 = __f0;
t_113 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_113, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_114 = __f0;
t_115 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_115, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_116 = __f0;
t_117 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_117, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_118 = __f0;
t_119 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_119, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_120 = __f0;
t_121 = k_strata_kernel_products_get_a404526c_u(a0.clone(), v_120.f_0.clone());
{ let __nm_s = t_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a250239d::C0 => {
t_122 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_138 = Tstd_Tuple2_978c4f4b { f_0: t_122, f_1: t_1.f_1 };
}
__nm_Tstd_Option_a250239d::C1(__f0) => {
v_123 = __f0;
t_124 = __nm_seq(&*{v_123.f_1}, &*{v_120.f_1.clone()});
if (t_124) != 0 {
t_125 = k_strata_kernel_products_foreign_change_01e81e35_u_k62d47f19();
t_126 = v_120.f_0.f_0;
t_127 = __nm_cat(t_125, &*{t_126});
t_128 = k_strata_kernel_products_foreign_change_01e81e35_u_k6a3f19da();
t_129 = __nm_cat(t_127, &*{t_128});
t_130 = __nm_cat(t_129, &*{v_120.f_1});
t_131 = k_strata_kernel_products_foreign_change_01e81e35_u_ke9b8580f();
t_132 = __nm_cat(t_130, &*{t_131});
t_133 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_132)) };
r_137 = Tstd_Tuple2_978c4f4b { f_0: t_133, f_1: t_1.f_1 };
} else {
t_134 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
t_135 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
t_136 = k_std_set_insert_69d37aac_u(t_135, t_1.f_1, v_120.f_0);
r_137 = Tstd_Tuple2_978c4f4b { f_0: t_134, f_1: t_136 };
}
r_138 = r_137;
}
_ => {
__nm_trap();
}
}
}
r_179 = r_138;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_139 = __f0;
t_140 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
t_141 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
t_142 = k_std_set_insert_69d37aac_u(t_141, t_1.f_1, v_139);
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_140, f_1: t_142 };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_143 = __f0;
v_144 = __f1;
t_145 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_145, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_146 = __f0;
t_147 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_147, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_148 = __f0;
t_149 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_149, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_150 = __f0;
v_151 = __f1;
v_152 = __f2;
t_153 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_153, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_154 = __f0;
v_155 = __f1;
v_156 = __f2;
v_157 = __f3;
t_158 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_158, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_159 = __f0;
v_160 = __f1;
v_161 = __f2;
v_162 = __f3;
v_163 = __f4;
v_164 = __f5;
t_165 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_165, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_166 = __f0;
v_167 = __f1;
t_168 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_168, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_169 = __f0;
t_170 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_170, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_171 = __f0;
t_172 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_172, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_173 = __f0;
t_174 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_174, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_175 = __f0;
t_176 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_176, f_1: t_1.f_1 };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_177 = __f0;
t_178 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
r_179 = Tstd_Tuple2_978c4f4b { f_0: t_178, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_181 = r_179;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_180 = __f0.clone();
r_181 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_181;
t_3 = (t_3).wrapping_add(1u64);
}
{ let __nm_s = t_1.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_182 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
t_183 = t_182;
t_185 = 0u64;
t_186 = (a1.len() as u64);
'l_L_187: loop {
__nm_tick("strata.kernel.products.foreign_change");
if ((((t_185) >= (t_186)) as u8)) != 0 {
break 'l_L_187;
} else {
}
t_184 = a1[__nm_ix(t_185)].clone();
{ let __nm_s = t_183.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_188 = k_strata_kernel_products_touched_d4ac2451(t_184);
t_189 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
t_190 = t_189;
t_192 = 0u64;
t_193 = (t_188.len() as u64);
'l_L_194: loop {
__nm_tick("strata.kernel.products.foreign_change");
if ((((t_192) >= (t_193)) as u8)) != 0 {
break 'l_L_194;
} else {
}
t_191 = t_188[__nm_ix(t_192)].clone();
{ let __nm_s = t_190.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_195 = k_strata_kernel_products_owner_of_3c88b598_u(a0.clone(), t_191.f_0.clone(), t_191.f_1.clone());
{ let __nm_s = t_195;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3c059af0::C0 => {
r_211 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
}
__nm_Tstd_Option_3c059af0::C1(__f0) => {
v_196 = __f0;
t_197 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
t_198 = k_std_set_has_ad8573f0_u(t_197, t_1.f_1.clone(), v_196.clone());
if (t_198) != 0 {
r_210 = k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155();
} else {
t_199 = k_strata_kernel_products_foreign_change_01e81e35_u_k96367e6b();
{ let __nm_s = t_191.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EntityKind::C0 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_k4e471d12();
}
__nm_Tstrata_types_EntityKind::C1 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_ka6c76124();
}
__nm_Tstrata_types_EntityKind::C2 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_k569eacc2();
}
__nm_Tstrata_types_EntityKind::C3 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_kedab11af();
}
__nm_Tstrata_types_EntityKind::C4 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_k58b2be8c();
}
__nm_Tstrata_types_EntityKind::C5 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_ke535a86a();
}
__nm_Tstrata_types_EntityKind::C6 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_k126cde87();
}
__nm_Tstrata_types_EntityKind::C7 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_k8dc42278();
}
__nm_Tstrata_types_EntityKind::C8 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_k008d1dc6();
}
__nm_Tstrata_types_EntityKind::C9 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_k5af1683f();
}
__nm_Tstrata_types_EntityKind::C10 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_k455a749a();
}
__nm_Tstrata_types_EntityKind::C11 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_k9c15d405();
}
__nm_Tstrata_types_EntityKind::C12 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_kf6e0edbc();
}
__nm_Tstrata_types_EntityKind::C13 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_k1f3e16dd();
}
__nm_Tstrata_types_EntityKind::C14 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_ke55e82ee();
}
__nm_Tstrata_types_EntityKind::C15 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_k3697e16c();
}
__nm_Tstrata_types_EntityKind::C16 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_k9d1ee266();
}
__nm_Tstrata_types_EntityKind::C17 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_k560e9e26();
}
__nm_Tstrata_types_EntityKind::C18 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_kbdba4b35();
}
__nm_Tstrata_types_EntityKind::C19 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_k74eed6ce();
}
__nm_Tstrata_types_EntityKind::C20 => {
r_200 = k_strata_kernel_products_foreign_change_01e81e35_u_k2ec6e18b();
}
_ => {
__nm_trap();
}
}
}
t_201 = __nm_cat(t_199, &*{r_200});
t_202 = k_strata_kernel_products_foreign_change_01e81e35_u_kf96c5334();
t_203 = __nm_cat(t_201, &*{t_202});
t_204 = __nm_cat(t_203, &*{t_191.f_1});
t_205 = k_strata_kernel_products_foreign_change_01e81e35_u_k57f0b601();
t_206 = __nm_cat(t_204, &*{t_205});
t_207 = __nm_cat(t_206, &*{v_196.f_0});
t_208 = k_strata_kernel_products_foreign_change_01e81e35_u_k42920c4b();
t_209 = __nm_cat(t_207, &*{t_208});
r_210 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_209)) };
}
r_211 = r_210;
}
_ => {
__nm_trap();
}
}
}
r_213 = r_211;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_212 = __f0.clone();
r_213 = t_190;
}
_ => {
__nm_trap();
}
}
}
t_190 = r_213;
t_192 = (t_192).wrapping_add(1u64);
}
r_215 = t_190;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_214 = __f0.clone();
r_215 = t_183;
}
_ => {
__nm_trap();
}
}
}
t_183 = r_215;
t_185 = (t_185).wrapping_add(1u64);
}
r_217 = t_183;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_216 = __f0.clone();
r_217 = t_1.f_0;
}
_ => {
__nm_trap();
}
}
}
return r_217;
}

fn k_strata_kernel_products_foreign_change_01e81e35_u_k008d1dc6__nm_init() -> Arc<String> {
return Arc::new(String::from("setting"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k008d1dc6() -> Arc<String> { __nm_konst(16346971440472076898u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k008d1dc6", k_strata_kernel_products_foreign_change_01e81e35_u_k008d1dc6__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_k126cde87__nm_init() -> Arc<String> {
return Arc::new(String::from("view"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k126cde87() -> Arc<String> { __nm_konst(15017101859108611169u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k126cde87", k_strata_kernel_products_foreign_change_01e81e35_u_k126cde87__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_k1f3e16dd__nm_init() -> Arc<String> {
return Arc::new(String::from("notice-template"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k1f3e16dd() -> Arc<String> { __nm_konst(4252483899451447367u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k1f3e16dd", k_strata_kernel_products_foreign_change_01e81e35_u_k1f3e16dd__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_k2ec6e18b__nm_init() -> Arc<String> {
return Arc::new(String::from("separation"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k2ec6e18b() -> Arc<String> { __nm_konst(13493533503463141326u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k2ec6e18b", k_strata_kernel_products_foreign_change_01e81e35_u_k2ec6e18b__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_k3697e16c__nm_init() -> Arc<String> {
return Arc::new(String::from("trigger"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k3697e16c() -> Arc<String> { __nm_konst(1340691823629324643u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k3697e16c", k_strata_kernel_products_foreign_change_01e81e35_u_k3697e16c__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_k42920c4b__nm_init() -> Arc<String> {
return Arc::new(String::from("; it changes only through that product's upgrade or removal"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k42920c4b() -> Arc<String> { __nm_konst(12936633328696716758u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k42920c4b", k_strata_kernel_products_foreign_change_01e81e35_u_k42920c4b__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_k455a749a__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-pool"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k455a749a() -> Arc<String> { __nm_konst(7245553783704800775u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k455a749a", k_strata_kernel_products_foreign_change_01e81e35_u_k455a749a__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_k4e471d12__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k4e471d12() -> Arc<String> { __nm_konst(8978889524875421705u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k4e471d12", k_strata_kernel_products_foreign_change_01e81e35_u_k4e471d12__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_k560e9e26__nm_init() -> Arc<String> {
return Arc::new(String::from("operation"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k560e9e26() -> Arc<String> { __nm_konst(14951122610440843986u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k560e9e26", k_strata_kernel_products_foreign_change_01e81e35_u_k560e9e26__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_k569eacc2__nm_init() -> Arc<String> {
return Arc::new(String::from("capability"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k569eacc2() -> Arc<String> { __nm_konst(10541951338799788709u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k569eacc2", k_strata_kernel_products_foreign_change_01e81e35_u_k569eacc2__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_k57f0b601__nm_init() -> Arc<String> {
return Arc::new(String::from(" is owned by the product "));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k57f0b601() -> Arc<String> { __nm_konst(8740816425580068323u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k57f0b601", k_strata_kernel_products_foreign_change_01e81e35_u_k57f0b601__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_k58b2be8c__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k58b2be8c() -> Arc<String> { __nm_konst(18223153034791075445u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k58b2be8c", k_strata_kernel_products_foreign_change_01e81e35_u_k58b2be8c__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_k5af1683f__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-unit"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k5af1683f() -> Arc<String> { __nm_konst(7639072047432309965u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k5af1683f", k_strata_kernel_products_foreign_change_01e81e35_u_k5af1683f__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_k62d47f19__nm_init() -> Arc<String> {
return Arc::new(String::from("the record of the product "));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k62d47f19() -> Arc<String> { __nm_konst(18319688273254412677u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k62d47f19", k_strata_kernel_products_foreign_change_01e81e35_u_k62d47f19__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_k6a3f19da__nm_init() -> Arc<String> {
return Arc::new(String::from(" at version "));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k6a3f19da() -> Arc<String> { __nm_konst(12001605401911703422u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k6a3f19da", k_strata_kernel_products_foreign_change_01e81e35_u_k6a3f19da__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_k74eed6ce__nm_init() -> Arc<String> {
return Arc::new(String::from("hold-rule"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k74eed6ce() -> Arc<String> { __nm_konst(2192503018130806055u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k74eed6ce", k_strata_kernel_products_foreign_change_01e81e35_u_k74eed6ce__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_k8dc42278__nm_init() -> Arc<String> {
return Arc::new(String::from("segment"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k8dc42278() -> Arc<String> { __nm_konst(553723319111985486u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k8dc42278", k_strata_kernel_products_foreign_change_01e81e35_u_k8dc42278__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_k96367e6b__nm_init() -> Arc<String> {
return Arc::new(String::from("the "));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k96367e6b() -> Arc<String> { __nm_konst(12193880787527391191u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k96367e6b", k_strata_kernel_products_foreign_change_01e81e35_u_k96367e6b__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_k9c15d405__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-limit"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k9c15d405() -> Arc<String> { __nm_konst(16176683436167976330u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k9c15d405", k_strata_kernel_products_foreign_change_01e81e35_u_k9c15d405__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_k9d1ee266__nm_init() -> Arc<String> {
return Arc::new(String::from("automation"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_k9d1ee266() -> Arc<String> { __nm_konst(1471299289324073348u64, "k_strata_kernel_products_foreign_change_01e81e35_u_k9d1ee266", k_strata_kernel_products_foreign_change_01e81e35_u_k9d1ee266__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_ka6c76124__nm_init() -> Arc<String> {
return Arc::new(String::from("role"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_ka6c76124() -> Arc<String> { __nm_konst(3070026873585886988u64, "k_strata_kernel_products_foreign_change_01e81e35_u_ka6c76124", k_strata_kernel_products_foreign_change_01e81e35_u_ka6c76124__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_kbdba4b35__nm_init() -> Arc<String> {
return Arc::new(String::from("ui-element"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_kbdba4b35() -> Arc<String> { __nm_konst(6967917000323891281u64, "k_strata_kernel_products_foreign_change_01e81e35_u_kbdba4b35", k_strata_kernel_products_foreign_change_01e81e35_u_kbdba4b35__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_kc64c445f__nm_init() -> Tstd_Tuple2_978c4f4b {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_1 = k_std_set_empty_c03e4919();
return Tstd_Tuple2_978c4f4b { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_kc64c445f() -> Tstd_Tuple2_978c4f4b { __nm_konst(10779143120044406623u64, "k_strata_kernel_products_foreign_change_01e81e35_u_kc64c445f", k_strata_kernel_products_foreign_change_01e81e35_u_kc64c445f__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155() -> Tstd_Option_ac72a09a { __nm_konst(13396834559052135103u64, "k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155", k_strata_kernel_products_foreign_change_01e81e35_u_kcb0ac155__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_ke535a86a__nm_init() -> Arc<String> {
return Arc::new(String::from("query"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_ke535a86a() -> Arc<String> { __nm_konst(13187780057405359196u64, "k_strata_kernel_products_foreign_change_01e81e35_u_ke535a86a", k_strata_kernel_products_foreign_change_01e81e35_u_ke535a86a__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_ke55e82ee__nm_init() -> Arc<String> {
return Arc::new(String::from("token"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_ke55e82ee() -> Arc<String> { __nm_konst(17563354838271065409u64, "k_strata_kernel_products_foreign_change_01e81e35_u_ke55e82ee", k_strata_kernel_products_foreign_change_01e81e35_u_ke55e82ee__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_ke9b8580f__nm_init() -> Arc<String> {
return Arc::new(String::from(" is already installed; only an upgrade to another version replaces it"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_ke9b8580f() -> Arc<String> { __nm_konst(1467809633569874170u64, "k_strata_kernel_products_foreign_change_01e81e35_u_ke9b8580f", k_strata_kernel_products_foreign_change_01e81e35_u_ke9b8580f__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_kedab11af__nm_init() -> Arc<String> {
return Arc::new(String::from("policy"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_kedab11af() -> Arc<String> { __nm_konst(7408377780798260616u64, "k_strata_kernel_products_foreign_change_01e81e35_u_kedab11af", k_strata_kernel_products_foreign_change_01e81e35_u_kedab11af__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_kf6e0edbc__nm_init() -> Arc<String> {
return Arc::new(String::from("mail-template"));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_kf6e0edbc() -> Arc<String> { __nm_konst(6612018062632883598u64, "k_strata_kernel_products_foreign_change_01e81e35_u_kf6e0edbc", k_strata_kernel_products_foreign_change_01e81e35_u_kf6e0edbc__nm_init) }

fn k_strata_kernel_products_foreign_change_01e81e35_u_kf96c5334__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u_kf96c5334() -> Arc<String> { __nm_konst(17743773668347779853u64, "k_strata_kernel_products_foreign_change_01e81e35_u_kf96c5334", k_strata_kernel_products_foreign_change_01e81e35_u_kf96c5334__nm_init) }

pub fn k_strata_kernel_products_get_a404526c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ProductId) -> Tstd_Option_a250239d {
let mut v_0: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut r_2: Tstd_Option_a250239d = Tstd_Option_a250239d::__nm_zero();
{ let __nm_s = a0.f_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7acb0ed7::C0 => {
r_2 = k_strata_kernel_products_get_a404526c_u_kfb69b474();
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
r_2 = k_std_map_get_a13c5efa_u(t_1, v_0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

fn k_strata_kernel_products_get_a404526c_u_kfb69b474__nm_init() -> Tstd_Option_a250239d {
return Tstd_Option_a250239d { v: Arc::new(__nm_Tstd_Option_a250239d::C0) };
}

pub fn k_strata_kernel_products_get_a404526c_u_kfb69b474() -> Tstd_Option_a250239d { __nm_konst(4232776768312652931u64, "k_strata_kernel_products_get_a404526c_u_kfb69b474", k_strata_kernel_products_get_a404526c_u_kfb69b474__nm_init) }

pub fn k_strata_kernel_products_is_product_change_25453d2b(mut a0: Tstrata_types_SchemaChange) -> u8 {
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
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_67 = __f0;
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_68 = __f0;
v_69 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_70 = __f0;
r_92 = 0u8;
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

pub fn k_strata_kernel_products_is_staging_role_7ec0bfc5(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307(0u8);
return k_std_str_ends_with_8b272ed6_u(a0, t_0);
}

pub fn k_strata_kernel_products_ledger_limit_id_935b7f60_u(mut a0: Tstrata_types_LedgerUnit, mut a1: Tstd_Option_fa0a2375, mut a2: Tstd_Option_19a690c6) -> Arc<String> {
let mut v_0: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
let mut r_6: Arc<String> = Arc::new(String::new());
let mut x_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_9: Arc<String> = Arc::new(String::new());
let mut x_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_6 = k_strata_kernel_products_ledger_limit_id_935b7f60_u_k9f55f19e();
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_0 = __f0;
{ let __nm_s = v_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_products_ledger_limit_id_935b7f60_u_k727b5b26();
r_5 = __nm_cat(t_2, &*{v_1.f_0});
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_products_ledger_limit_id_935b7f60_u_kf0dffef3();
r_5 = __nm_cat(t_4, &*{v_3.f_0});
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19a690c6::C0 => {
r_9 = k_strata_kernel_products_ledger_limit_id_935b7f60_u_k9f55f19e();
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_8 = __f0;
r_9 = v_8.f_0;
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = k_strata_kernel_products_ledger_limit_id_935b7f60_u_kdc1c6548();
t_12 = __nm_cat(a0.f_0, &*{t_11});
t_13 = __nm_cat(t_12, &*{x_7});
t_14 = k_strata_kernel_products_ledger_limit_id_935b7f60_u_kdc1c6548();
t_15 = __nm_cat(t_13, &*{t_14});
return __nm_cat(t_15, &*{x_10});
}

fn k_strata_kernel_products_ledger_limit_id_935b7f60_u_k727b5b26__nm_init() -> Arc<String> {
return Arc::new(String::from("principal:"));
}

pub fn k_strata_kernel_products_ledger_limit_id_935b7f60_u_k727b5b26() -> Arc<String> { __nm_konst(2128555973222982792u64, "k_strata_kernel_products_ledger_limit_id_935b7f60_u_k727b5b26", k_strata_kernel_products_ledger_limit_id_935b7f60_u_k727b5b26__nm_init) }

fn k_strata_kernel_products_ledger_limit_id_935b7f60_u_k9f55f19e__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_products_ledger_limit_id_935b7f60_u_k9f55f19e() -> Arc<String> { __nm_konst(13926339840005340688u64, "k_strata_kernel_products_ledger_limit_id_935b7f60_u_k9f55f19e", k_strata_kernel_products_ledger_limit_id_935b7f60_u_k9f55f19e__nm_init) }

fn k_strata_kernel_products_ledger_limit_id_935b7f60_u_kdc1c6548__nm_init() -> Arc<String> {
return Arc::new(String::from("#"));
}

pub fn k_strata_kernel_products_ledger_limit_id_935b7f60_u_kdc1c6548() -> Arc<String> { __nm_konst(4369504359704178859u64, "k_strata_kernel_products_ledger_limit_id_935b7f60_u_kdc1c6548", k_strata_kernel_products_ledger_limit_id_935b7f60_u_kdc1c6548__nm_init) }

fn k_strata_kernel_products_ledger_limit_id_935b7f60_u_kf0dffef3__nm_init() -> Arc<String> {
return Arc::new(String::from("pool:"));
}

pub fn k_strata_kernel_products_ledger_limit_id_935b7f60_u_kf0dffef3() -> Arc<String> { __nm_konst(17000850405823207549u64, "k_strata_kernel_products_ledger_limit_id_935b7f60_u_kf0dffef3", k_strata_kernel_products_ledger_limit_id_935b7f60_u_kf0dffef3__nm_init) }

pub fn k_strata_kernel_products_ledger_limit_ref_2f7296c7(mut a0: Arc<String>) -> Tstd_Option_1b021e91 {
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
let mut t_17: Arc<String> = Arc::new(String::new());
let mut x_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: u64 = 0u64;
let mut x_24: Arc<String> = Arc::new(String::new());
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u64 = 0u64;
let mut x_33: Arc<String> = Arc::new(String::new());
let mut t_34: Tstrata_types_Result_46ef12a2 = Tstrata_types_Result_46ef12a2::__nm_zero();
let mut v_35: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: u8 = 0u8;
let mut t_38: Arc<String> = Arc::new(String::new());
let mut x_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: u8 = 0u8;
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: u64 = 0u64;
let mut x_45: Arc<String> = Arc::new(String::new());
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: u64 = 0u64;
let mut x_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: u8 = 0u8;
let mut t_57: Tstrata_types_Result_a974e693 = Tstrata_types_Result_a974e693::__nm_zero();
let mut v_58: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_59: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_60: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_61: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_62: Tstd_Option_f24e2c45 = Tstd_Option_f24e2c45::__nm_zero();
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: u8 = 0u8;
let mut t_65: Tstrata_types_Result_6fd7a52f = Tstrata_types_Result_6fd7a52f::__nm_zero();
let mut v_66: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_67: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_68: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_69: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_70: Tstd_Option_f24e2c45 = Tstd_Option_f24e2c45::__nm_zero();
let mut r_71: Tstd_Option_f24e2c45 = Tstd_Option_f24e2c45::__nm_zero();
let mut r_72: Tstd_Option_f24e2c45 = Tstd_Option_f24e2c45::__nm_zero();
let mut r_73: Tstd_Option_f24e2c45 = Tstd_Option_f24e2c45::__nm_zero();
let mut r_74: Tstd_Option_f24e2c45 = Tstd_Option_f24e2c45::__nm_zero();
let mut v_75: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: u8 = 0u8;
let mut t_78: Tstrata_types_Result_58c12546 = Tstrata_types_Result_58c12546::__nm_zero();
let mut v_79: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_80: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut v_81: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_82: Tstd_Option_4e85f490 = Tstd_Option_4e85f490::__nm_zero();
let mut r_83: Tstd_Option_4e85f490 = Tstd_Option_4e85f490::__nm_zero();
let mut v_84: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_85: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut r_86: Tstd_Option_1b021e91 = Tstd_Option_1b021e91::__nm_zero();
let mut r_87: Tstd_Option_1b021e91 = Tstd_Option_1b021e91::__nm_zero();
let mut v_88: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_89: Tstd_Option_1b021e91 = Tstd_Option_1b021e91::__nm_zero();
let mut r_90: Tstd_Option_1b021e91 = Tstd_Option_1b021e91::__nm_zero();
let mut r_91: Tstd_Option_1b021e91 = Tstd_Option_1b021e91::__nm_zero();
t_0 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_k9daa7613();
x_1 = k_std_str_find_f01bda8b_u(a0.clone(), t_0);
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_1.clone(), t_2);
if (t_3) != 0 {
r_91 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_k469bfdf6();
} else {
t_4 = Big::S(0i64);
t_5 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(x_1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_5.clone(), t_4.clone()), x_1.clone())))))))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_6 = (((__nm_btos(t_4.clone())) as u64)).wrapping_add(((__nm_btos(x_1.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_4.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_6)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_7 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_4)) as u64), ((__nm_btos(x_1.clone())) as u64));
t_8 = Big::S(1i64);
t_9 = __nm_badd(x_1.clone(), t_8);
t_10 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_1, t_11);
t_13 = __nm_bsub(t_10, t_12);
t_14 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), t_9.clone())) | (__nm_blt(__nm_bsub(t_14.clone(), t_9.clone()), t_13.clone())))))))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_15 = (((__nm_btos(t_9.clone())) as u64)).wrapping_add(((__nm_btos(t_13.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_9.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_15)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_16 = __nm_sslice(&*{a0}, ((__nm_btos(t_9)) as u64), ((__nm_btos(t_13)) as u64));
t_17 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_k9daa7613();
x_18 = k_std_str_find_f01bda8b_u(x_16.clone(), t_17);
t_19 = Big::S(0i64);
t_20 = __nm_blt(x_18.clone(), t_19);
if (t_20) != 0 {
r_90 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_k469bfdf6();
} else {
t_21 = Big::S(0i64);
t_22 = __nm_bofu(((__nm_sblen(&*{x_16.clone()})) as u128));
if (((__nm_blt(t_21.clone(), Big::S(0i64))) | (((__nm_blt(x_18.clone(), Big::S(0i64))) | (((__nm_blt(t_22.clone(), t_21.clone())) | (__nm_blt(__nm_bsub(t_22.clone(), t_21.clone()), x_18.clone())))))))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_23 = (((__nm_btos(t_21.clone())) as u64)).wrapping_add(((__nm_btos(x_18.clone())) as u64));
if ((((((__nm_sbound(&*{x_16.clone()}, ((__nm_btos(t_21.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_16.clone()}, t_23)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_24 = __nm_sslice(&*{x_16.clone()}, ((__nm_btos(t_21)) as u64), ((__nm_btos(x_18.clone())) as u64));
t_25 = Big::S(1i64);
t_26 = __nm_badd(x_18.clone(), t_25);
t_27 = __nm_bofu(((__nm_sblen(&*{x_16.clone()})) as u128));
t_28 = Big::S(1i64);
t_29 = __nm_badd(x_18, t_28);
t_30 = __nm_bsub(t_27, t_29);
t_31 = __nm_bofu(((__nm_sblen(&*{x_16.clone()})) as u128));
if (((__nm_blt(t_26.clone(), Big::S(0i64))) | (((__nm_blt(t_30.clone(), Big::S(0i64))) | (((__nm_blt(t_31.clone(), t_26.clone())) | (__nm_blt(__nm_bsub(t_31.clone(), t_26.clone()), t_30.clone())))))))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_32 = (((__nm_btos(t_26.clone())) as u64)).wrapping_add(((__nm_btos(t_30.clone())) as u64));
if ((((((__nm_sbound(&*{x_16.clone()}, ((__nm_btos(t_26.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_16.clone()}, t_32)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_33 = __nm_sslice(&*{x_16}, ((__nm_btos(t_26)) as u64), ((__nm_btos(t_30)) as u64));
t_34 = k_strata_kernel_model_LedgerUnit_new_c8a82c08(x_7);
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_46ef12a2::C0(__f0) => {
v_35 = __f0;
t_36 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_k72c7e369();
t_37 = __nm_seq(&*{x_24.clone()}, &*{t_36});
if (t_37) != 0 {
r_74 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_k5a9c085a();
} else {
t_38 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_kffd05af2();
x_39 = k_std_str_find_f01bda8b_u(x_24.clone(), t_38);
t_40 = Big::S(0i64);
t_41 = __nm_blt(x_39.clone(), t_40);
if (t_41) != 0 {
r_73 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_kde53b5a1();
} else {
t_42 = Big::S(0i64);
t_43 = __nm_bofu(((__nm_sblen(&*{x_24.clone()})) as u128));
if (((__nm_blt(t_42.clone(), Big::S(0i64))) | (((__nm_blt(x_39.clone(), Big::S(0i64))) | (((__nm_blt(t_43.clone(), t_42.clone())) | (__nm_blt(__nm_bsub(t_43.clone(), t_42.clone()), x_39.clone())))))))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_44 = (((__nm_btos(t_42.clone())) as u64)).wrapping_add(((__nm_btos(x_39.clone())) as u64));
if ((((((__nm_sbound(&*{x_24.clone()}, ((__nm_btos(t_42.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_24.clone()}, t_44)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_45 = __nm_sslice(&*{x_24.clone()}, ((__nm_btos(t_42)) as u64), ((__nm_btos(x_39.clone())) as u64));
t_46 = Big::S(1i64);
t_47 = __nm_badd(x_39.clone(), t_46);
t_48 = __nm_bofu(((__nm_sblen(&*{x_24.clone()})) as u128));
t_49 = Big::S(1i64);
t_50 = __nm_badd(x_39, t_49);
t_51 = __nm_bsub(t_48, t_50);
t_52 = __nm_bofu(((__nm_sblen(&*{x_24.clone()})) as u128));
if (((__nm_blt(t_47.clone(), Big::S(0i64))) | (((__nm_blt(t_51.clone(), Big::S(0i64))) | (((__nm_blt(t_52.clone(), t_47.clone())) | (__nm_blt(__nm_bsub(t_52.clone(), t_47.clone()), t_51.clone())))))))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_53 = (((__nm_btos(t_47.clone())) as u64)).wrapping_add(((__nm_btos(t_51.clone())) as u64));
if ((((((__nm_sbound(&*{x_24.clone()}, ((__nm_btos(t_47.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_24.clone()}, t_53)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_54 = __nm_sslice(&*{x_24}, ((__nm_btos(t_47)) as u64), ((__nm_btos(t_51)) as u64));
t_55 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_k3b6d8540();
t_56 = __nm_seq(&*{x_45.clone()}, &*{t_55});
if (t_56) != 0 {
t_57 = k_strata_kernel_model_PrincipalId_new_005520f9(x_54);
{ let __nm_s = t_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a974e693::C0(__f0) => {
v_58 = __f0;
t_59 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(v_58)) };
t_60 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(t_59)) };
r_62 = Tstd_Option_f24e2c45 { v: Arc::new(__nm_Tstd_Option_f24e2c45::C1(t_60)) };
}
__nm_Tstrata_types_Result_a974e693::C1(__f0) => {
v_61 = __f0;
r_62 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_kde53b5a1();
}
_ => {
__nm_trap();
}
}
}
r_72 = r_62;
} else {
t_63 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_k2946d7d4();
t_64 = __nm_seq(&*{x_45}, &*{t_63});
if (t_64) != 0 {
t_65 = k_strata_kernel_model_LedgerPoolName_new_6ca8aa04(x_54);
{ let __nm_s = t_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6fd7a52f::C0(__f0) => {
v_66 = __f0;
t_67 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(v_66)) };
t_68 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(t_67)) };
r_70 = Tstd_Option_f24e2c45 { v: Arc::new(__nm_Tstd_Option_f24e2c45::C1(t_68)) };
}
__nm_Tstrata_types_Result_6fd7a52f::C1(__f0) => {
v_69 = __f0;
r_70 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_kde53b5a1();
}
_ => {
__nm_trap();
}
}
}
r_71 = r_70;
} else {
r_71 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_kde53b5a1();
}
r_72 = r_71;
}
r_73 = r_72;
}
r_74 = r_73;
}
{ let __nm_s = r_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f24e2c45::C0 => {
r_87 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_k469bfdf6();
}
__nm_Tstd_Option_f24e2c45::C1(__f0) => {
v_75 = __f0;
t_76 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_k72c7e369();
t_77 = __nm_seq(&*{x_33.clone()}, &*{t_76});
if (t_77) != 0 {
r_83 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_k9f820e65();
} else {
t_78 = k_strata_kernel_model_LedgerScope_new_ffa48cef(x_33);
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_58c12546::C0(__f0) => {
v_79 = __f0;
t_80 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(v_79)) };
r_82 = Tstd_Option_4e85f490 { v: Arc::new(__nm_Tstd_Option_4e85f490::C1(t_80)) };
}
__nm_Tstrata_types_Result_58c12546::C1(__f0) => {
v_81 = __f0;
r_82 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_k90af6292();
}
_ => {
__nm_trap();
}
}
}
r_83 = r_82;
}
{ let __nm_s = r_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4e85f490::C0 => {
r_86 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_k469bfdf6();
}
__nm_Tstd_Option_4e85f490::C1(__f0) => {
v_84 = __f0;
t_85 = Tstrata_types_LedgerDefinitionRef { v: Arc::new(__nm_Tstrata_types_LedgerDefinitionRef::C2(v_35, v_75, v_84)) };
r_86 = Tstd_Option_1b021e91 { v: Arc::new(__nm_Tstd_Option_1b021e91::C1(t_85)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_86;
}
_ => {
__nm_trap();
}
}
}
r_89 = r_87;
}
__nm_Tstrata_types_Result_46ef12a2::C1(__f0) => {
v_88 = __f0;
r_89 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_k469bfdf6();
}
_ => {
__nm_trap();
}
}
}
r_90 = r_89;
}
r_91 = r_90;
}
return r_91;
}

fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k2946d7d4__nm_init() -> Arc<String> {
return Arc::new(String::from("pool"));
}

pub fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k2946d7d4() -> Arc<String> { __nm_konst(15172251344262545815u64, "k_strata_kernel_products_ledger_limit_ref_2f7296c7_k2946d7d4", k_strata_kernel_products_ledger_limit_ref_2f7296c7_k2946d7d4__nm_init) }

fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k3b6d8540__nm_init() -> Arc<String> {
return Arc::new(String::from("principal"));
}

pub fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k3b6d8540() -> Arc<String> { __nm_konst(16026933404113350423u64, "k_strata_kernel_products_ledger_limit_ref_2f7296c7_k3b6d8540", k_strata_kernel_products_ledger_limit_ref_2f7296c7_k3b6d8540__nm_init) }

fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k469bfdf6__nm_init() -> Tstd_Option_1b021e91 {
return Tstd_Option_1b021e91 { v: Arc::new(__nm_Tstd_Option_1b021e91::C0) };
}

pub fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k469bfdf6() -> Tstd_Option_1b021e91 { __nm_konst(10922992691094805522u64, "k_strata_kernel_products_ledger_limit_ref_2f7296c7_k469bfdf6", k_strata_kernel_products_ledger_limit_ref_2f7296c7_k469bfdf6__nm_init) }

fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k5a9c085a__nm_init() -> Tstd_Option_f24e2c45 {
let mut t_0: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
t_0 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
return Tstd_Option_f24e2c45 { v: Arc::new(__nm_Tstd_Option_f24e2c45::C1(t_0)) };
}

pub fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k5a9c085a() -> Tstd_Option_f24e2c45 { __nm_konst(2318419582986450309u64, "k_strata_kernel_products_ledger_limit_ref_2f7296c7_k5a9c085a", k_strata_kernel_products_ledger_limit_ref_2f7296c7_k5a9c085a__nm_init) }

fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k72c7e369__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k72c7e369() -> Arc<String> { __nm_konst(1725169660892821487u64, "k_strata_kernel_products_ledger_limit_ref_2f7296c7_k72c7e369", k_strata_kernel_products_ledger_limit_ref_2f7296c7_k72c7e369__nm_init) }

fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k90af6292__nm_init() -> Tstd_Option_4e85f490 {
return Tstd_Option_4e85f490 { v: Arc::new(__nm_Tstd_Option_4e85f490::C0) };
}

pub fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k90af6292() -> Tstd_Option_4e85f490 { __nm_konst(5735054253469371551u64, "k_strata_kernel_products_ledger_limit_ref_2f7296c7_k90af6292", k_strata_kernel_products_ledger_limit_ref_2f7296c7_k90af6292__nm_init) }

fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k9daa7613__nm_init() -> Arc<String> {
return Arc::new(String::from("#"));
}

pub fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k9daa7613() -> Arc<String> { __nm_konst(8578991481365019366u64, "k_strata_kernel_products_ledger_limit_ref_2f7296c7_k9daa7613", k_strata_kernel_products_ledger_limit_ref_2f7296c7_k9daa7613__nm_init) }

fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k9f820e65__nm_init() -> Tstd_Option_4e85f490 {
let mut t_0: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
t_0 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
return Tstd_Option_4e85f490 { v: Arc::new(__nm_Tstd_Option_4e85f490::C1(t_0)) };
}

pub fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k9f820e65() -> Tstd_Option_4e85f490 { __nm_konst(18189658144069127288u64, "k_strata_kernel_products_ledger_limit_ref_2f7296c7_k9f820e65", k_strata_kernel_products_ledger_limit_ref_2f7296c7_k9f820e65__nm_init) }

fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_kde53b5a1__nm_init() -> Tstd_Option_f24e2c45 {
return Tstd_Option_f24e2c45 { v: Arc::new(__nm_Tstd_Option_f24e2c45::C0) };
}

pub fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_kde53b5a1() -> Tstd_Option_f24e2c45 { __nm_konst(15674022991793268103u64, "k_strata_kernel_products_ledger_limit_ref_2f7296c7_kde53b5a1", k_strata_kernel_products_ledger_limit_ref_2f7296c7_kde53b5a1__nm_init) }

fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_kffd05af2__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_kffd05af2() -> Arc<String> { __nm_konst(1606016404978971613u64, "k_strata_kernel_products_ledger_limit_ref_2f7296c7_kffd05af2", k_strata_kernel_products_ledger_limit_ref_2f7296c7_kffd05af2__nm_init) }

pub fn k_strata_kernel_products_list_1dc62269(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_InstalledProduct>> {
let mut v_0: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut r_1: Arc<Vec<Tstrata_types_InstalledProduct>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7acb0ed7::C0 => {
r_1 = k_strata_kernel_products_list_1dc62269_k54eb41b3();
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
v_0 = __f0;
r_1 = k_std_map_values_9b75d126(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_products_list_1dc62269_k54eb41b3__nm_init() -> Arc<Vec<Tstrata_types_InstalledProduct>> {
return Arc::new(Vec::<Tstrata_types_InstalledProduct>::new());
}

pub fn k_strata_kernel_products_list_1dc62269_k54eb41b3() -> Arc<Vec<Tstrata_types_InstalledProduct>> { __nm_konst(13059118177223208226u64, "k_strata_kernel_products_list_1dc62269_k54eb41b3", k_strata_kernel_products_list_1dc62269_k54eb41b3__nm_init) }

pub fn k_strata_kernel_products_owner_of_3c88b598_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_EntityKind, mut a2: Arc<String>) -> Tstd_Option_3c059af0 {
let mut t_0: Arc<Vec<Tstrata_types_InstalledProduct>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut t_2: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut t_3: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_12: Arc<dyn Fn(Tstrata_types_EntityRef) -> u8> = (Arc::new(|_p0: Tstrata_types_EntityRef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_EntityRef) -> u8>);
let mut t_13: u8 = 0u8;
let mut r_14: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut v_15: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut r_16: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
t_0 = k_strata_kernel_products_list_1dc62269(a0);
t_1 = k_strata_kernel_products_owner_of_3c88b598_u_k4a852ba9();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.products.owner_of");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3c059af0::C0 => {
t_12 = { let __c0 = a1.clone(); let __c1 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_EntityRef| -> u8 { k_strata_kernel_products_owner_of_3c88b598_u_l_7(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_EntityRef) -> u8>) };
t_13 = k_std_array_any_0985f0ca_u(t_12, t_3.f_3);
if (t_13) != 0 {
r_14 = Tstd_Option_3c059af0 { v: Arc::new(__nm_Tstd_Option_3c059af0::C1(t_3.f_0)) };
} else {
r_14 = k_strata_kernel_products_owner_of_3c88b598_u_k4a852ba9();
}
r_16 = r_14;
}
__nm_Tstd_Option_3c059af0::C1(__f0) => {
v_15 = __f0.clone();
r_16 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_16;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_products_owner_of_3c88b598_u_k4a852ba9__nm_init() -> Tstd_Option_3c059af0 {
return Tstd_Option_3c059af0 { v: Arc::new(__nm_Tstd_Option_3c059af0::C0) };
}

pub fn k_strata_kernel_products_owner_of_3c88b598_u_k4a852ba9() -> Tstd_Option_3c059af0 { __nm_konst(10693242250369652256u64, "k_strata_kernel_products_owner_of_3c88b598_u_k4a852ba9", k_strata_kernel_products_owner_of_3c88b598_u_k4a852ba9__nm_init) }

pub fn k_strata_kernel_products_owner_of_3c88b598_u_l_7(mut cp_8: Tstrata_types_EntityKind, mut cp_10: Arc<String>, mut a0: Tstrata_types_EntityRef) -> u8 {
let mut t_9: u8 = 0u8;
let mut t_11: u8 = 0u8;
t_9 = k_strata_types_EntityKind_eq_74ebbaa8_u(a0.f_0, cp_8);
t_11 = __nm_seq(&*{a0.f_1}, &*{cp_10});
return ((t_9) & (t_11));
}

pub fn k_strata_kernel_products_problems_8aa5d983_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
let mut t_2: Tstd_Map_acf448c6 = Tstd_Map_acf448c6::__nm_zero();
let mut t_3: Tstd_Set_4996b1f3 = Tstd_Set_4996b1f3::__nm_zero();
let mut t_4: Tstd_Tuple2_9ba059f0 = Tstd_Tuple2_9ba059f0::__nm_zero();
let mut t_5: Tstd_Tuple2_fcc24a67 = Tstd_Tuple2_fcc24a67::__nm_zero();
let mut t_6: Tstd_Tuple2_fcc24a67 = Tstd_Tuple2_fcc24a67::__nm_zero();
let mut t_7: Tstd_Tuple2_e24709cc = Tstd_Tuple2_e24709cc::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_22: Tstd_Map_acf448c6 = Tstd_Map_acf448c6::__nm_zero();
let mut t_23: Tstd_Set_4996b1f3 = Tstd_Set_4996b1f3::__nm_zero();
let mut t_24: Tstd_Tuple2_9ba059f0 = Tstd_Tuple2_9ba059f0::__nm_zero();
let mut r_25: Tstd_Tuple2_fcc24a67 = Tstd_Tuple2_fcc24a67::__nm_zero();
let mut x_26: Tstd_Tuple2_fcc24a67 = Tstd_Tuple2_fcc24a67::__nm_zero();
let mut t_27: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut t_28: Tstd_Tuple2_fcc24a67 = Tstd_Tuple2_fcc24a67::__nm_zero();
let mut t_29: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_33: Arc<String> = Arc::new(String::new());
let mut x_34: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_35: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_36: u8 = 0u8;
let mut r_37: u8 = 0u8;
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_51: Tstd_Map_acf448c6 = Tstd_Map_acf448c6::__nm_zero();
let mut t_52: Tstd_Set_4996b1f3 = Tstd_Set_4996b1f3::__nm_zero();
let mut t_53: Tstd_Tuple2_9ba059f0 = Tstd_Tuple2_9ba059f0::__nm_zero();
let mut r_54: Tstd_Tuple2_fcc24a67 = Tstd_Tuple2_fcc24a67::__nm_zero();
let mut x_55: Tstd_Tuple2_fcc24a67 = Tstd_Tuple2_fcc24a67::__nm_zero();
let mut t_56: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_57: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>>);
let mut t_58: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_59: Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_c93ae201| -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>);
let mut t_60: Tstd_Map_acf448c6 = Tstd_Map_acf448c6::__nm_zero();
let mut x_61: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut t_62: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_63: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>>);
let mut t_64: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_65: Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_c93ae201| -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>);
let mut t_66: Tstd_Map_acf448c6 = Tstd_Map_acf448c6::__nm_zero();
let mut x_67: Tstd_Map_acf448c6 = Tstd_Map_acf448c6::__nm_zero();
let mut t_68: Tstd_Set_4996b1f3 = Tstd_Set_4996b1f3::__nm_zero();
let mut t_69: Tstd_Tuple2_9ba059f0 = Tstd_Tuple2_9ba059f0::__nm_zero();
let mut v_70: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_71: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_72: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>>);
let mut t_73: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_74: Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_c93ae201| -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>);
let mut t_75: Tstd_Set_4996b1f3 = Tstd_Set_4996b1f3::__nm_zero();
let mut t_76: u8 = 0u8;
let mut t_77: u8 = 0u8;
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_91: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_92: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>>);
let mut t_93: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_94: Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_c93ae201| -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>);
let mut t_95: Tstd_Set_4996b1f3 = Tstd_Set_4996b1f3::__nm_zero();
let mut t_96: Tstd_Set_4996b1f3 = Tstd_Set_4996b1f3::__nm_zero();
let mut t_97: Tstd_Tuple2_9ba059f0 = Tstd_Tuple2_9ba059f0::__nm_zero();
let mut t_98: Tstd_Set_4996b1f3 = Tstd_Set_4996b1f3::__nm_zero();
let mut t_99: Tstd_Tuple2_9ba059f0 = Tstd_Tuple2_9ba059f0::__nm_zero();
let mut r_100: Tstd_Tuple2_fcc24a67 = Tstd_Tuple2_fcc24a67::__nm_zero();
let mut r_101: Tstd_Tuple2_fcc24a67 = Tstd_Tuple2_fcc24a67::__nm_zero();
let mut r_102: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_19.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7acb0ed7::C0 => {
r_102 = a1;
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
v_0 = __f0.clone();
t_1 = k_std_map_entries_eae4229a(v_0);
t_2 = k_std_map_empty_8ca60ae6();
t_3 = k_std_set_empty_09761b0d();
t_4 = Tstd_Tuple2_9ba059f0 { f_0: t_2, f_1: t_3 };
t_5 = Tstd_Tuple2_fcc24a67 { f_0: a1, f_1: t_4 };
t_6 = t_5;
t_8 = 0u64;
t_9 = (t_1.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.products.problems");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_1[__nm_ix(t_8)].clone();
t_11 = t_7.f_1.f_0.clone();
t_12 = k_strata_types_ProductId_eq_ff61118b_u(t_7.f_0.clone(), t_11);
t_13 = ((t_12) ^ (1u8));
if (t_13) != 0 {
t_14 = k_strata_kernel_products_problems_8aa5d983_u_k9aa4ecdc();
t_15 = t_7.f_0.f_0.clone();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = k_strata_kernel_products_problems_8aa5d983_u_k3c840fac();
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = t_7.f_1.f_0.clone();
t_20 = __nm_cat(t_18, &*{t_19.f_0});
t_21 = { let mut __t = t_6.f_0; let __v = t_20; __nm_push("strata.kernel.products.problems", &mut __t, __v); __t };
t_22 = t_6.f_1.f_0.clone();
t_23 = t_6.f_1.f_1;
t_24 = Tstd_Tuple2_9ba059f0 { f_0: t_22, f_1: t_23 };
r_25 = Tstd_Tuple2_fcc24a67 { f_0: t_21, f_1: t_24 };
} else {
r_25 = t_6;
}
x_26 = r_25;
t_27 = t_7.f_1.f_3;
t_28 = x_26;
t_30 = 0u64;
t_31 = (t_27.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.products.problems");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_27[__nm_ix(t_30)].clone();
t_33 = k_strata_kernel_debug_types_EntityKind_f389e27d(t_29.f_0.clone());
x_34 = Tstd_Tuple2_c93ae201 { f_0: t_33, f_1: t_29.f_1.clone() };
t_35 = k_strata_kernel_products_exists_61b212e0_u(a0.clone(), t_29.clone());
{ let __nm_s = t_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_37 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_36 = __f0;
r_37 = ((v_36) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
if (r_37) != 0 {
t_38 = k_strata_kernel_products_problems_8aa5d983_u_k9aa4ecdc();
t_39 = t_7.f_0.f_0.clone();
t_40 = __nm_cat(t_38, &*{t_39});
t_41 = k_strata_kernel_products_problems_8aa5d983_u_k565b4a31();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_debug_types_EntityKind_f389e27d(t_29.f_0.clone());
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = k_strata_kernel_products_problems_8aa5d983_u_k833e011c();
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = __nm_cat(t_46, &*{t_29.f_1.clone()});
t_48 = k_strata_kernel_products_problems_8aa5d983_u_kfc6d9115();
t_49 = __nm_cat(t_47, &*{t_48});
t_50 = { let mut __t = t_28.f_0; let __v = t_49; __nm_push("strata.kernel.products.problems", &mut __t, __v); __t };
t_51 = t_28.f_1.f_0.clone();
t_52 = t_28.f_1.f_1;
t_53 = Tstd_Tuple2_9ba059f0 { f_0: t_51, f_1: t_52 };
r_54 = Tstd_Tuple2_fcc24a67 { f_0: t_50, f_1: t_53 };
} else {
r_54 = t_28;
}
x_55 = r_54;
t_56 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_57 = k_std_Tuple2_cmp_9527f18c(t_56);
t_58 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_59 = (&*(t_57))(t_58);
t_60 = x_55.f_1.f_0.clone();
x_61 = k_std_map_get_ce899a96_u(t_59, t_60, x_34.clone());
t_62 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_63 = k_std_Tuple2_cmp_9527f18c(t_62);
t_64 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_65 = (&*(t_63))(t_64);
t_66 = x_55.f_1.f_0.clone();
x_67 = k_std_map_insert_9b10113e_u(t_65, t_66, x_34.clone(), t_7.f_0.clone());
{ let __nm_s = x_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3c059af0::C0 => {
t_68 = x_55.f_1.f_1;
t_69 = Tstd_Tuple2_9ba059f0 { f_0: x_67, f_1: t_68 };
r_101 = Tstd_Tuple2_fcc24a67 { f_0: x_55.f_0, f_1: t_69 };
}
__nm_Tstd_Option_3c059af0::C1(__f0) => {
v_70 = __f0;
t_71 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_72 = k_std_Tuple2_cmp_9527f18c(t_71);
t_73 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_74 = (&*(t_72))(t_73);
t_75 = x_55.f_1.f_1.clone();
t_76 = k_std_set_has_4479a490_u(t_74, t_75, x_34.clone());
t_77 = ((t_76) ^ (1u8));
if (t_77) != 0 {
t_78 = k_strata_kernel_debug_types_EntityKind_f389e27d(t_29.f_0);
t_79 = k_std_str_lower_ascii_e68674d5(t_78);
t_80 = k_strata_kernel_products_problems_8aa5d983_u_k833e011c();
t_81 = __nm_cat(t_79, &*{t_80});
t_82 = __nm_cat(t_81, &*{t_29.f_1});
t_83 = k_strata_kernel_products_problems_8aa5d983_u_kb18a25c4();
t_84 = __nm_cat(t_82, &*{t_83});
t_85 = __nm_cat(t_84, &*{v_70.f_0});
t_86 = k_strata_kernel_products_problems_8aa5d983_u_ka7796e19();
t_87 = __nm_cat(t_85, &*{t_86});
t_88 = t_7.f_0.f_0.clone();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = { let mut __t = x_55.f_0; let __v = t_89; __nm_push("strata.kernel.products.problems", &mut __t, __v); __t };
t_91 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_92 = k_std_Tuple2_cmp_9527f18c(t_91);
t_93 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_94 = (&*(t_92))(t_93);
t_95 = x_55.f_1.f_1;
t_96 = k_std_set_insert_01dbc49e_u(t_94, t_95, x_34);
t_97 = Tstd_Tuple2_9ba059f0 { f_0: x_67, f_1: t_96 };
r_100 = Tstd_Tuple2_fcc24a67 { f_0: t_90, f_1: t_97 };
} else {
t_98 = x_55.f_1.f_1;
t_99 = Tstd_Tuple2_9ba059f0 { f_0: x_67, f_1: t_98 };
r_100 = Tstd_Tuple2_fcc24a67 { f_0: x_55.f_0, f_1: t_99 };
}
r_101 = r_100;
}
_ => {
__nm_trap();
}
}
}
t_28 = r_101;
t_30 = (t_30).wrapping_add(1u64);
}
t_6 = t_28;
t_8 = (t_8).wrapping_add(1u64);
}
r_102 = t_6.f_0;
}
_ => {
__nm_trap();
}
}
}
return r_102;
}

fn k_strata_kernel_products_problems_8aa5d983_u_k3c840fac__nm_init() -> Arc<String> {
return Arc::new(String::from(": is stored under another id, "));
}

pub fn k_strata_kernel_products_problems_8aa5d983_u_k3c840fac() -> Arc<String> { __nm_konst(8488922657851072324u64, "k_strata_kernel_products_problems_8aa5d983_u_k3c840fac", k_strata_kernel_products_problems_8aa5d983_u_k3c840fac__nm_init) }

fn k_strata_kernel_products_problems_8aa5d983_u_k565b4a31__nm_init() -> Arc<String> {
return Arc::new(String::from(": owns the "));
}

pub fn k_strata_kernel_products_problems_8aa5d983_u_k565b4a31() -> Arc<String> { __nm_konst(7986575658315036994u64, "k_strata_kernel_products_problems_8aa5d983_u_k565b4a31", k_strata_kernel_products_problems_8aa5d983_u_k565b4a31__nm_init) }

fn k_strata_kernel_products_problems_8aa5d983_u_k833e011c__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_products_problems_8aa5d983_u_k833e011c() -> Arc<String> { __nm_konst(9772441594425524792u64, "k_strata_kernel_products_problems_8aa5d983_u_k833e011c", k_strata_kernel_products_problems_8aa5d983_u_k833e011c__nm_init) }

fn k_strata_kernel_products_problems_8aa5d983_u_k9aa4ecdc__nm_init() -> Arc<String> {
return Arc::new(String::from("product "));
}

pub fn k_strata_kernel_products_problems_8aa5d983_u_k9aa4ecdc() -> Arc<String> { __nm_konst(13788113806083987361u64, "k_strata_kernel_products_problems_8aa5d983_u_k9aa4ecdc", k_strata_kernel_products_problems_8aa5d983_u_k9aa4ecdc__nm_init) }

fn k_strata_kernel_products_problems_8aa5d983_u_ka7796e19__nm_init() -> Arc<String> {
return Arc::new(String::from(" and "));
}

pub fn k_strata_kernel_products_problems_8aa5d983_u_ka7796e19() -> Arc<String> { __nm_konst(9636142952822283622u64, "k_strata_kernel_products_problems_8aa5d983_u_ka7796e19", k_strata_kernel_products_problems_8aa5d983_u_ka7796e19__nm_init) }

fn k_strata_kernel_products_problems_8aa5d983_u_kb18a25c4__nm_init() -> Arc<String> {
return Arc::new(String::from(" is owned by both "));
}

pub fn k_strata_kernel_products_problems_8aa5d983_u_kb18a25c4() -> Arc<String> { __nm_konst(13361323921776926440u64, "k_strata_kernel_products_problems_8aa5d983_u_kb18a25c4", k_strata_kernel_products_problems_8aa5d983_u_kb18a25c4__nm_init) }

fn k_strata_kernel_products_problems_8aa5d983_u_kfc6d9115__nm_init() -> Arc<String> {
return Arc::new(String::from(", which does not exist"));
}

pub fn k_strata_kernel_products_problems_8aa5d983_u_kfc6d9115() -> Arc<String> { __nm_konst(15239008657490675614u64, "k_strata_kernel_products_problems_8aa5d983_u_kfc6d9115", k_strata_kernel_products_problems_8aa5d983_u_kfc6d9115__nm_init) }

pub fn k_strata_kernel_products_touched_d4ac2451(mut a0: Tstrata_types_SchemaChange) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_5: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_11: u8 = 0u8;
let mut t_12: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_15: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_18: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_21: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_22: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_23: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_24: Arc<String> = Arc::new(String::new());
let mut v_25: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_26: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_27: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_28: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_29: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_30: Arc<String> = Arc::new(String::new());
let mut v_31: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_32: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_33: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_34: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_35: Arc<String> = Arc::new(String::new());
let mut v_36: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_37: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_38: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_39: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_40: Arc<String> = Arc::new(String::new());
let mut v_41: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_42: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_43: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_44: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_45: Arc<String> = Arc::new(String::new());
let mut v_46: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_47: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_48: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_49: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_50: Arc<String> = Arc::new(String::new());
let mut v_51: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_52: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_53: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_54: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_55: Arc<String> = Arc::new(String::new());
let mut v_56: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_57: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_58: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_59: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_60: Arc<String> = Arc::new(String::new());
let mut v_61: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_62: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_65: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_66: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_67: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_68: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_69: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_70: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_71: Arc<String> = Arc::new(String::new());
let mut v_72: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_73: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_74: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_75: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_76: Arc<String> = Arc::new(String::new());
let mut v_77: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_78: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_79: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_80: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut v_82: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_83: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_84: Arc<String> = Arc::new(String::new());
let mut v_85: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_86: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_87: Arc<String> = Arc::new(String::new());
let mut v_88: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_89: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_90: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_91: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_92: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_93: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_94: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_95: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_96: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_97: Arc<String> = Arc::new(String::new());
let mut r_98: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_101: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_102: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_103: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_104: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_105: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_106: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_107: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_108: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_109: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_110: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_111: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_112: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_113: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_114: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_115: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_116: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_117: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_118: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_119: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_120: u8 = 0u8;
let mut t_121: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_122: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_123: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_124: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_125: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_126: Arc<String> = Arc::new(String::new());
let mut v_127: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_128: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_129: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_130: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_131: Arc<String> = Arc::new(String::new());
let mut v_132: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_133: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_134: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_135: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_136: Arc<String> = Arc::new(String::new());
let mut t_137: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_138: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_139: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_140: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_141: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_142: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_144: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_145: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_146: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_148: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_149: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_150: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_151: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_152: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_153: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_154: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_155: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_156: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_157: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_158: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_159: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_160: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_161: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_162: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_163: Arc<String> = Arc::new(String::new());
let mut v_164: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_165: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_166: Arc<String> = Arc::new(String::new());
let mut t_167: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_168: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_169: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_170: Arc<String> = Arc::new(String::new());
let mut v_171: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_172: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_173: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_174: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_175: Arc<String> = Arc::new(String::new());
let mut v_176: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_177: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
t_2 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_2, v_0.f_0);
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_3 = __f0;
v_4 = __f1;
t_5 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_5, v_3.f_0);
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_6 = __f0;
v_7 = __f1;
v_8 = __f2;
v_9 = __f3;
v_10 = __f4;
v_11 = __f5;
t_12 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_12, v_6.f_0);
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
t_15 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_15, v_13.f_0);
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_16 = __f0;
v_17 = __f1;
t_18 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_18, v_16.f_0);
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
t_21 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_21, v_19.f_0);
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_22 = __f0;
t_23 = k_strata_kernel_products_touched_d4ac2451_k1741dc25();
t_24 = v_22.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_23, t_24);
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_25 = __f0;
v_26 = __f1;
t_27 = k_strata_kernel_products_touched_d4ac2451_k1741dc25();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_27, v_25.f_0);
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_28 = __f0;
t_29 = k_strata_kernel_products_touched_d4ac2451_k10f1988a();
t_30 = v_28.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_29, t_30);
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_31 = __f0;
t_32 = k_strata_kernel_products_touched_d4ac2451_k10f1988a();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_32, v_31.f_0);
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_33 = __f0;
t_34 = k_strata_kernel_products_touched_d4ac2451_kaa8753e5();
t_35 = v_33.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_34, t_35);
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_36 = __f0;
t_37 = k_strata_kernel_products_touched_d4ac2451_kaa8753e5();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_37, v_36.f_0);
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_38 = __f0;
t_39 = k_strata_kernel_products_touched_d4ac2451_k0aaf095e();
t_40 = v_38.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_39, t_40);
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_41 = __f0;
t_42 = k_strata_kernel_products_touched_d4ac2451_k0aaf095e();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_42, v_41.f_0);
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_43 = __f0;
t_44 = k_strata_kernel_products_touched_d4ac2451_k98cb4eaf();
t_45 = v_43.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_44, t_45);
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_46 = __f0;
t_47 = k_strata_kernel_products_touched_d4ac2451_k98cb4eaf();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_47, v_46.f_0);
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_48 = __f0;
t_49 = k_strata_kernel_products_touched_d4ac2451_k1c2c5a99();
t_50 = v_48.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_49, t_50);
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_51 = __f0;
t_52 = k_strata_kernel_products_touched_d4ac2451_k1c2c5a99();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_52, v_51.f_0);
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_53 = __f0;
t_54 = k_strata_kernel_products_touched_d4ac2451_kb54aebfd();
t_55 = v_53.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_54, t_55);
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_56 = __f0;
t_57 = k_strata_kernel_products_touched_d4ac2451_kb54aebfd();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_57, v_56.f_0);
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_58 = __f0;
t_59 = k_strata_kernel_products_touched_d4ac2451_ka50bc3f6();
t_60 = v_58.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_59, t_60);
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_61 = __f0;
t_62 = k_strata_kernel_products_touched_d4ac2451_ka50bc3f6();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_62, v_61.f_0);
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_63 = __f0;
v_64 = __f1;
t_65 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_65, v_63.f_0);
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_66 = __f0;
v_67 = __f1;
t_68 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_68, v_66.f_0);
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_69 = __f0;
t_70 = k_strata_kernel_products_touched_d4ac2451_k82c8e550();
t_71 = v_69.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_70, t_71);
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_72 = __f0;
t_73 = k_strata_kernel_products_touched_d4ac2451_k82c8e550();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_73, v_72.f_0);
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_74 = __f0;
t_75 = k_strata_kernel_products_touched_d4ac2451_ka1ee1990();
t_76 = v_74.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_75, t_76);
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_77 = __f0;
t_78 = k_strata_kernel_products_touched_d4ac2451_ka1ee1990();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_78, v_77.f_0);
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_79 = __f0;
t_80 = k_strata_kernel_products_touched_d4ac2451_kcd48cb5a();
t_81 = v_79.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_80, t_81);
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_82 = __f0;
t_83 = k_strata_kernel_products_touched_d4ac2451_k67584a3d();
t_84 = v_82.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_83, t_84);
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_85 = __f0;
t_86 = k_strata_kernel_products_touched_d4ac2451_k0db3ed74();
t_87 = k_strata_kernel_products_ledger_limit_id_935b7f60_u(v_85.f_0, v_85.f_1, v_85.f_6);
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_86, t_87);
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_88 = __f0;
{ let __nm_s = v_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerDefinitionRef::C0(__f0) => {
v_89 = __f0;
t_90 = k_strata_kernel_products_touched_d4ac2451_kcd48cb5a();
r_98 = k_strata_kernel_products_entity_14ddafbe_u(t_90, v_89.f_0);
}
__nm_Tstrata_types_LedgerDefinitionRef::C1(__f0) => {
v_91 = __f0;
t_92 = k_strata_kernel_products_touched_d4ac2451_k67584a3d();
r_98 = k_strata_kernel_products_entity_14ddafbe_u(t_92, v_91.f_0);
}
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
v_93 = __f0;
v_94 = __f1;
v_95 = __f2;
t_96 = k_strata_kernel_products_touched_d4ac2451_k0db3ed74();
t_97 = k_strata_kernel_products_ledger_limit_id_935b7f60_u(v_93, v_94, v_95);
r_98 = k_strata_kernel_products_entity_14ddafbe_u(t_96, t_97);
}
_ => {
__nm_trap();
}
}
}
r_178 = r_98;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_99 = __f0;
v_100 = __f1;
t_101 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_101, v_99.f_0);
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_102 = __f0;
t_103 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_103, v_102.f_0);
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_104 = __f0;
v_105 = __f1;
t_106 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_106, v_104.f_0);
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_107 = __f0;
t_108 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_108, v_107.f_0);
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_109 = __f0;
v_110 = __f1;
t_111 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_111, v_109.f_0);
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_112 = __f0;
t_113 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_113, v_112.f_0);
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_114 = __f0;
v_115 = __f1;
t_116 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_116, v_114.f_0);
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_117 = __f0;
t_118 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_118, v_117.f_0);
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_119 = __f0;
v_120 = __f1;
t_121 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_121, v_119.f_0);
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_122 = __f0;
t_123 = k_strata_kernel_products_touched_d4ac2451_k1741dc25();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_123, v_122.f_0);
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_124 = __f0;
t_125 = k_strata_kernel_products_touched_d4ac2451_k77fd43c0();
t_126 = v_124.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_125, t_126);
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_127 = __f0;
t_128 = k_strata_kernel_products_touched_d4ac2451_k77fd43c0();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_128, v_127.f_0);
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_129 = __f0;
t_130 = k_strata_kernel_products_touched_d4ac2451_kffe2c09a();
t_131 = v_129.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_130, t_131);
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_132 = __f0;
t_133 = k_strata_kernel_products_touched_d4ac2451_kffe2c09a();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_133, v_132.f_0);
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_134 = __f0;
t_135 = k_strata_kernel_products_touched_d4ac2451_k6afba03b();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_135, v_134.f_0);
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_136 = __f0;
t_137 = k_strata_kernel_products_touched_d4ac2451_k6afba03b();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_137, v_136);
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_138 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_k910d0c71();
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_139 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_k910d0c71();
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_140 = __f0;
v_141 = __f1;
t_142 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_142, v_140.f_0);
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_143 = __f0;
t_144 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_144, v_143.f_0);
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_145 = __f0;
t_146 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_146, v_145.f_0);
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_147 = __f0;
v_148 = __f1;
v_149 = __f2;
t_150 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_150, v_147.f_0);
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_151 = __f0;
v_152 = __f1;
v_153 = __f2;
v_154 = __f3;
t_155 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_155, v_151.f_0);
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_156 = __f0;
v_157 = __f1;
v_158 = __f2;
v_159 = __f3;
v_160 = __f4;
v_161 = __f5;
t_162 = k_strata_kernel_products_touched_d4ac2451_k7f296f21();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_162, v_156.f_0);
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_163 = __f0;
v_164 = __f1;
t_165 = k_strata_kernel_products_touched_d4ac2451_kba786a56();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_165, v_163);
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_166 = __f0;
t_167 = k_strata_kernel_products_touched_d4ac2451_kba786a56();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_167, v_166);
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_168 = __f0;
t_169 = k_strata_kernel_products_touched_d4ac2451_k368d9f7a();
t_170 = v_168.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_169, t_170);
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_171 = __f0;
t_172 = k_strata_kernel_products_touched_d4ac2451_k368d9f7a();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_172, v_171.f_0);
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_173 = __f0;
t_174 = k_strata_kernel_products_touched_d4ac2451_k25aa625a();
t_175 = v_173.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_174, t_175);
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_176 = __f0;
t_177 = k_strata_kernel_products_touched_d4ac2451_k25aa625a();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_177, v_176.f_0);
}
_ => {
__nm_trap();
}
}
}
return r_178;
}

fn k_strata_kernel_products_touched_d4ac2451_k0aaf095e__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C5) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_k0aaf095e() -> Tstrata_types_EntityKind { __nm_konst(16406239933032575689u64, "k_strata_kernel_products_touched_d4ac2451_k0aaf095e", k_strata_kernel_products_touched_d4ac2451_k0aaf095e__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_k0db3ed74__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C11) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_k0db3ed74() -> Tstrata_types_EntityKind { __nm_konst(8016188906823389288u64, "k_strata_kernel_products_touched_d4ac2451_k0db3ed74", k_strata_kernel_products_touched_d4ac2451_k0db3ed74__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_k10f1988a__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C3) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_k10f1988a() -> Tstrata_types_EntityKind { __nm_konst(11499744833044106665u64, "k_strata_kernel_products_touched_d4ac2451_k10f1988a", k_strata_kernel_products_touched_d4ac2451_k10f1988a__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_k1741dc25__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C1) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_k1741dc25() -> Tstrata_types_EntityKind { __nm_konst(14049006246579172543u64, "k_strata_kernel_products_touched_d4ac2451_k1741dc25", k_strata_kernel_products_touched_d4ac2451_k1741dc25__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_k1c2c5a99__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C15) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_k1c2c5a99() -> Tstrata_types_EntityKind { __nm_konst(14247027253039984768u64, "k_strata_kernel_products_touched_d4ac2451_k1c2c5a99", k_strata_kernel_products_touched_d4ac2451_k1c2c5a99__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_k25aa625a__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C20) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_k25aa625a() -> Tstrata_types_EntityKind { __nm_konst(3940690522302680236u64, "k_strata_kernel_products_touched_d4ac2451_k25aa625a", k_strata_kernel_products_touched_d4ac2451_k25aa625a__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_k368d9f7a__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C19) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_k368d9f7a() -> Tstrata_types_EntityKind { __nm_konst(7295004327986040757u64, "k_strata_kernel_products_touched_d4ac2451_k368d9f7a", k_strata_kernel_products_touched_d4ac2451_k368d9f7a__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_k67584a3d__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C10) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_k67584a3d() -> Tstrata_types_EntityKind { __nm_konst(7846798904344710031u64, "k_strata_kernel_products_touched_d4ac2451_k67584a3d", k_strata_kernel_products_touched_d4ac2451_k67584a3d__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_k6afba03b__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C14) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_k6afba03b() -> Tstrata_types_EntityKind { __nm_konst(15903115683572650817u64, "k_strata_kernel_products_touched_d4ac2451_k6afba03b", k_strata_kernel_products_touched_d4ac2451_k6afba03b__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_k77fd43c0__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C12) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_k77fd43c0() -> Tstrata_types_EntityKind { __nm_konst(8778544751346573573u64, "k_strata_kernel_products_touched_d4ac2451_k77fd43c0", k_strata_kernel_products_touched_d4ac2451_k77fd43c0__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_k7f296f21__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_k7f296f21() -> Tstrata_types_EntityKind { __nm_konst(18176007335623844295u64, "k_strata_kernel_products_touched_d4ac2451_k7f296f21", k_strata_kernel_products_touched_d4ac2451_k7f296f21__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_k82c8e550__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C8) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_k82c8e550() -> Tstrata_types_EntityKind { __nm_konst(11517581007043047857u64, "k_strata_kernel_products_touched_d4ac2451_k82c8e550", k_strata_kernel_products_touched_d4ac2451_k82c8e550__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_k910d0c71__nm_init() -> Arc<Vec<Tstrata_types_EntityRef>> {
return Arc::new(Vec::<Tstrata_types_EntityRef>::new());
}

pub fn k_strata_kernel_products_touched_d4ac2451_k910d0c71() -> Arc<Vec<Tstrata_types_EntityRef>> { __nm_konst(10821177321066590428u64, "k_strata_kernel_products_touched_d4ac2451_k910d0c71", k_strata_kernel_products_touched_d4ac2451_k910d0c71__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_k98cb4eaf__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C6) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_k98cb4eaf() -> Tstrata_types_EntityKind { __nm_konst(4510956692713962683u64, "k_strata_kernel_products_touched_d4ac2451_k98cb4eaf", k_strata_kernel_products_touched_d4ac2451_k98cb4eaf__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_ka1ee1990__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C2) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_ka1ee1990() -> Tstrata_types_EntityKind { __nm_konst(1350822844742947473u64, "k_strata_kernel_products_touched_d4ac2451_ka1ee1990", k_strata_kernel_products_touched_d4ac2451_ka1ee1990__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_ka50bc3f6__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C17) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_ka50bc3f6() -> Tstrata_types_EntityKind { __nm_konst(1046181684750211003u64, "k_strata_kernel_products_touched_d4ac2451_ka50bc3f6", k_strata_kernel_products_touched_d4ac2451_ka50bc3f6__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_kaa8753e5__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C4) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_kaa8753e5() -> Tstrata_types_EntityKind { __nm_konst(14696322008891159200u64, "k_strata_kernel_products_touched_d4ac2451_kaa8753e5", k_strata_kernel_products_touched_d4ac2451_kaa8753e5__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_kb54aebfd__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C16) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_kb54aebfd() -> Tstrata_types_EntityKind { __nm_konst(4625355285035485981u64, "k_strata_kernel_products_touched_d4ac2451_kb54aebfd", k_strata_kernel_products_touched_d4ac2451_kb54aebfd__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_kba786a56__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C18) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_kba786a56() -> Tstrata_types_EntityKind { __nm_konst(17737629125187926035u64, "k_strata_kernel_products_touched_d4ac2451_kba786a56", k_strata_kernel_products_touched_d4ac2451_kba786a56__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_kcd48cb5a__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C9) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_kcd48cb5a() -> Tstrata_types_EntityKind { __nm_konst(11239105980433717055u64, "k_strata_kernel_products_touched_d4ac2451_kcd48cb5a", k_strata_kernel_products_touched_d4ac2451_kcd48cb5a__nm_init) }

fn k_strata_kernel_products_touched_d4ac2451_kffe2c09a__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C13) };
}

pub fn k_strata_kernel_products_touched_d4ac2451_kffe2c09a() -> Tstrata_types_EntityKind { __nm_konst(12432640299202757574u64, "k_strata_kernel_products_touched_d4ac2451_kffe2c09a", k_strata_kernel_products_touched_d4ac2451_kffe2c09a__nm_init) }

