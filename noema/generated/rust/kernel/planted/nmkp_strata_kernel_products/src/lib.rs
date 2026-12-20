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
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_debug_cyc_1::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_kernel_ui::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;
use nmkp_strata_types_3::*;

pub fn k_strata_kernel_products_BUNDLE_INSTALL_83de7545(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("bundle-install");
}

pub fn k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("__staging");
}

pub fn k_strata_kernel_products_apply_ae07703d_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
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
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_190: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_191: Arc<str> = Arc::<str>::from("");
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_194: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_198: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_202: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_203: Arc<str> = Arc::<str>::from("");
let mut t_204: Arc<str> = Arc::<str>::from("");
let mut t_205: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_206: Arc<str> = Arc::<str>::from("");
let mut t_207: Arc<str> = Arc::<str>::from("");
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_210: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_211: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Arc<str> = Arc::<str>::from("");
let mut t_214: Arc<str> = Arc::<str>::from("");
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut t_216: Arc<str> = Arc::<str>::from("");
let mut t_217: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_218: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_219: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut t_220: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut t_221: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_222: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut v_223: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut t_224: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut t_225: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_226: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut r_227: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_228: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_229: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_230: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut t_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_234: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut t_235: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut t_236: Tstd_Option_a250239d = Tstd_Option_a250239d::__nm_zero();
let mut t_237: Arc<str> = Arc::<str>::from("");
let mut t_238: Arc<str> = Arc::<str>::from("");
let mut t_239: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_240: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_241: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut x_242: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut t_245: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_246: Big = Big::default();
let mut t_247: Big = Big::default();
let mut t_248: u8 = 0u8;
let mut r_249: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_250: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_251: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_252: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_253: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_254: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_258: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_259: Arc<str> = Arc::<str>::from("");
let mut t_260: Arc<str> = Arc::<str>::from("");
let mut t_261: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_262: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_263: Arc<str> = Arc::<str>::from("");
let mut t_264: Arc<str> = Arc::<str>::from("");
let mut t_265: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_266: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_267: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_268: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_269: Arc<str> = Arc::<str>::from("");
let mut t_270: Arc<str> = Arc::<str>::from("");
let mut t_271: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_272: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_273: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_274: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_275: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_276: Arc<str> = Arc::<str>::from("");
let mut t_277: Arc<str> = Arc::<str>::from("");
let mut t_278: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_279: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_280: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_281: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_282: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_283: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_284: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_285: Arc<str> = Arc::<str>::from("");
let mut t_286: Arc<str> = Arc::<str>::from("");
let mut t_287: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_288: Arc<str> = Arc::<str>::from("");
let mut v_289: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_290: Arc<str> = Arc::<str>::from("");
let mut t_291: Arc<str> = Arc::<str>::from("");
let mut t_292: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_293: Arc<str> = Arc::<str>::from("");
let mut t_294: Arc<str> = Arc::<str>::from("");
let mut t_295: Arc<str> = Arc::<str>::from("");
let mut t_296: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_297: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_298: Arc<str> = Arc::<str>::from("");
let mut t_299: Arc<str> = Arc::<str>::from("");
let mut t_300: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_301: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_302: Arc<str> = Arc::<str>::from("");
let mut t_303: Arc<str> = Arc::<str>::from("");
let mut t_304: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_305: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_306: Arc<str> = Arc::<str>::from("");
let mut t_307: Arc<str> = Arc::<str>::from("");
let mut t_308: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_309: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut t_311: Arc<str> = Arc::<str>::from("");
let mut t_312: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_313: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(" is not a change of a product record")));
t_4 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_3)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_4, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
t_7 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" is not a change of a product record")));
t_9 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_8)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_9, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
v_13 = __f3.clone();
v_14 = __f4.clone();
v_15 = __f5.clone();
t_16 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(" is not a change of a product record")));
t_18 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_17)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_18, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
t_21 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(" is not a change of a product record")));
t_23 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_22)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_23, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
t_26 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_27 = __nm_cat(&*(t_26), &*(Arc::<str>::from(" is not a change of a product record")));
t_28 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_27)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_28, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
t_31 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_32 = __nm_cat(&*(t_31), &*(Arc::<str>::from(" is not a change of a product record")));
t_33 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_32)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_33, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_34 = __f0.clone();
t_35 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(" is not a change of a product record")));
t_37 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_36)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_37, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
t_40 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_41 = __nm_cat(&*(t_40), &*(Arc::<str>::from(" is not a change of a product record")));
t_42 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_41)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_42, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_43 = __f0.clone();
t_44 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_45 = __nm_cat(&*(t_44), &*(Arc::<str>::from(" is not a change of a product record")));
t_46 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_45)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_46, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_47 = __f0.clone();
t_48 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_49 = __nm_cat(&*(t_48), &*(Arc::<str>::from(" is not a change of a product record")));
t_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_49)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_50, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_51 = __f0.clone();
t_52 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_53 = __nm_cat(&*(t_52), &*(Arc::<str>::from(" is not a change of a product record")));
t_54 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_53)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_54, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_55 = __f0.clone();
t_56 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_57 = __nm_cat(&*(t_56), &*(Arc::<str>::from(" is not a change of a product record")));
t_58 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_57)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_58, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_59 = __f0.clone();
t_60 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_61 = __nm_cat(&*(t_60), &*(Arc::<str>::from(" is not a change of a product record")));
t_62 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_61)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_62, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_63 = __f0.clone();
t_64 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_65 = __nm_cat(&*(t_64), &*(Arc::<str>::from(" is not a change of a product record")));
t_66 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_65)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_66, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_67 = __f0.clone();
t_68 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_69 = __nm_cat(&*(t_68), &*(Arc::<str>::from(" is not a change of a product record")));
t_70 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_69)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_70, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_71 = __f0.clone();
t_72 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_73 = __nm_cat(&*(t_72), &*(Arc::<str>::from(" is not a change of a product record")));
t_74 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_73)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_74, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_75 = __f0.clone();
t_76 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_77 = __nm_cat(&*(t_76), &*(Arc::<str>::from(" is not a change of a product record")));
t_78 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_77)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_78, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_79 = __f0.clone();
t_80 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_81 = __nm_cat(&*(t_80), &*(Arc::<str>::from(" is not a change of a product record")));
t_82 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_81)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_82, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_83 = __f0.clone();
t_84 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_85 = __nm_cat(&*(t_84), &*(Arc::<str>::from(" is not a change of a product record")));
t_86 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_85)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_86, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_87 = __f0.clone();
t_88 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_89 = __nm_cat(&*(t_88), &*(Arc::<str>::from(" is not a change of a product record")));
t_90 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_89)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_90, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_91 = __f0.clone();
t_92 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_93 = __nm_cat(&*(t_92), &*(Arc::<str>::from(" is not a change of a product record")));
t_94 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_93)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_94, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_95 = __f0.clone();
t_96 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_97 = __nm_cat(&*(t_96), &*(Arc::<str>::from(" is not a change of a product record")));
t_98 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_97)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_98, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
t_101 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_102 = __nm_cat(&*(t_101), &*(Arc::<str>::from(" is not a change of a product record")));
t_103 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_102)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_103, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_104 = __f0.clone();
v_105 = __f1.clone();
t_106 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_107 = __nm_cat(&*(t_106), &*(Arc::<str>::from(" is not a change of a product record")));
t_108 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_107)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_108, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_109 = __f0.clone();
t_110 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_111 = __nm_cat(&*(t_110), &*(Arc::<str>::from(" is not a change of a product record")));
t_112 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_111)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_112, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_113 = __f0.clone();
t_114 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_115 = __nm_cat(&*(t_114), &*(Arc::<str>::from(" is not a change of a product record")));
t_116 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_115)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_116, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_117 = __f0.clone();
t_118 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_119 = __nm_cat(&*(t_118), &*(Arc::<str>::from(" is not a change of a product record")));
t_120 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_119)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_120, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_121 = __f0.clone();
t_122 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_123 = __nm_cat(&*(t_122), &*(Arc::<str>::from(" is not a change of a product record")));
t_124 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_123)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_124, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_125 = __f0.clone();
t_126 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_127 = __nm_cat(&*(t_126), &*(Arc::<str>::from(" is not a change of a product record")));
t_128 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_127)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_128, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_129 = __f0.clone();
t_130 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_131 = __nm_cat(&*(t_130), &*(Arc::<str>::from(" is not a change of a product record")));
t_132 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_131)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_132, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_133 = __f0.clone();
t_134 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_135 = __nm_cat(&*(t_134), &*(Arc::<str>::from(" is not a change of a product record")));
t_136 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_135)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_136, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_137 = __f0.clone();
t_138 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_139 = __nm_cat(&*(t_138), &*(Arc::<str>::from(" is not a change of a product record")));
t_140 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_139)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_140, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
t_143 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_144 = __nm_cat(&*(t_143), &*(Arc::<str>::from(" is not a change of a product record")));
t_145 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_144)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_145, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_146 = __f0.clone();
t_147 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_148 = __nm_cat(&*(t_147), &*(Arc::<str>::from(" is not a change of a product record")));
t_149 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_148)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_149, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_150 = __f0.clone();
v_151 = __f1.clone();
t_152 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_153 = __nm_cat(&*(t_152), &*(Arc::<str>::from(" is not a change of a product record")));
t_154 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_153)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_154, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_155 = __f0.clone();
t_156 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_157 = __nm_cat(&*(t_156), &*(Arc::<str>::from(" is not a change of a product record")));
t_158 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_157)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_158, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_159 = __f0.clone();
v_160 = __f1.clone();
t_161 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_162 = __nm_cat(&*(t_161), &*(Arc::<str>::from(" is not a change of a product record")));
t_163 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_162)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_163, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_164 = __f0.clone();
t_165 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_166 = __nm_cat(&*(t_165), &*(Arc::<str>::from(" is not a change of a product record")));
t_167 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_166)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_167, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_168 = __f0.clone();
v_169 = __f1.clone();
t_170 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_171 = __nm_cat(&*(t_170), &*(Arc::<str>::from(" is not a change of a product record")));
t_172 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_171)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_172, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_173 = __f0.clone();
t_174 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_175 = __nm_cat(&*(t_174), &*(Arc::<str>::from(" is not a change of a product record")));
t_176 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_175)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_176, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_177 = __f0.clone();
v_178 = __f1.clone();
t_179 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_180 = __nm_cat(&*(t_179), &*(Arc::<str>::from(" is not a change of a product record")));
t_181 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_180)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_181, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_182 = __f0.clone();
t_183 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_184 = __nm_cat(&*(t_183), &*(Arc::<str>::from(" is not a change of a product record")));
t_185 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_184)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_185, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_186 = __f0.clone();
t_187 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_188 = __nm_cat(&*(t_187), &*(Arc::<str>::from(" is not a change of a product record")));
t_189 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_188)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_189, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_190 = __f0.clone();
t_191 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_192 = __nm_cat(&*(t_191), &*(Arc::<str>::from(" is not a change of a product record")));
t_193 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_192)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_193, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_194 = __f0.clone();
t_195 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_196 = __nm_cat(&*(t_195), &*(Arc::<str>::from(" is not a change of a product record")));
t_197 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_196)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_197, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_198 = __f0.clone();
t_199 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_200 = __nm_cat(&*(t_199), &*(Arc::<str>::from(" is not a change of a product record")));
t_201 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_200)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_201, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_202 = __f0.clone();
t_203 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_204 = __nm_cat(&*(t_203), &*(Arc::<str>::from(" is not a change of a product record")));
t_205 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_204)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_205, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_206 = __f0.clone();
t_207 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_208 = __nm_cat(&*(t_207), &*(Arc::<str>::from(" is not a change of a product record")));
t_209 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_208)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_209, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_210 = __f0.clone();
t_211 = v_210.f_0.clone();
t_212 = t_211.f_0.clone();
t_213 = __nm_cat(&*(Arc::<str>::from("record product ")), &*(t_212));
t_214 = __nm_cat(&*(t_213), &*(Arc::<str>::from(" ")));
t_215 = v_210.f_1.clone();
t_216 = __nm_cat(&*(t_214), &*(t_215));
t_217 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_216)) };
t_218 = a0.f_19.clone();
{ let __nm_s = t_218;
match &*__nm_s.v {
__nm_Tstd_Option_7acb0ed7::C0 => {
t_219 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
t_220 = k_std_map_empty_f80e6202();
t_221 = v_210.f_0.clone();
t_222 = k_std_map_insert_282c3bd8_u(t_219, t_220, t_221, v_210);
r_227 = Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C1(t_222)) };
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
v_223 = __f0.clone();
t_224 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
t_225 = v_210.f_0.clone();
t_226 = k_std_map_insert_282c3bd8_u(t_224, v_223, t_225, v_210);
r_227 = Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C1(t_226)) };
}
_ => {
__nm_trap();
}
}
}
t_228 = Tstrata_types_TenantSchema { f_19: r_227, ..a0 };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_217, f_1: t_228 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_229 = __f0.clone();
t_230 = a0.f_19.clone();
{ let __nm_s = t_230;
match &*__nm_s.v {
__nm_Tstd_Option_7acb0ed7::C0 => {
t_231 = v_229.f_0.clone();
t_232 = __nm_cat(&*(Arc::<str>::from("no product ")), &*(t_231));
t_233 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_232)) };
r_252 = Tstd_Tuple2_19b4253f { f_0: t_233, f_1: a0 };
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
v_234 = __f0.clone();
t_235 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
t_236 = k_std_map_get_a13c5efa_u(t_235, v_234.clone(), v_229.clone());
{ let __nm_s = t_236;
match &*__nm_s.v {
__nm_Tstd_Option_a250239d::C0 => {
t_237 = v_229.f_0.clone();
t_238 = __nm_cat(&*(Arc::<str>::from("no product ")), &*(t_237));
t_239 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_238)) };
r_251 = Tstd_Tuple2_19b4253f { f_0: t_239, f_1: a0 };
}
__nm_Tstd_Option_a250239d::C1(__f0) => {
v_240 = __f0.clone();
t_241 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
x_242 = k_std_map_remove_19f6969d_u(t_241, v_234, v_229.clone());
t_243 = v_229.f_0.clone();
t_244 = __nm_cat(&*(Arc::<str>::from("remove product ")), &*(t_243));
t_245 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_244)) };
t_246 = k_std_map_size_aff80e60(x_242.clone());
t_247 = Big::S(0i64);
t_248 = __nm_beq(t_246, t_247);
if (t_248) != 0 {
r_249 = Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) };
} else {
r_249 = Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C1(x_242)) };
}
t_250 = Tstrata_types_TenantSchema { f_19: r_249, ..a0 };
r_251 = Tstd_Tuple2_19b4253f { f_0: t_245, f_1: t_250 };
}
_ => {
__nm_trap();
}
}
}
r_252 = r_251;
}
_ => {
__nm_trap();
}
}
}
r_313 = r_252;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_253 = __f0.clone();
v_254 = __f1.clone();
t_255 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_256 = __nm_cat(&*(t_255), &*(Arc::<str>::from(" is not a change of a product record")));
t_257 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_256)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_257, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_258 = __f0.clone();
t_259 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_260 = __nm_cat(&*(t_259), &*(Arc::<str>::from(" is not a change of a product record")));
t_261 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_260)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_261, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_262 = __f0.clone();
t_263 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_264 = __nm_cat(&*(t_263), &*(Arc::<str>::from(" is not a change of a product record")));
t_265 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_264)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_265, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_266 = __f0.clone();
v_267 = __f1.clone();
v_268 = __f2.clone();
t_269 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_270 = __nm_cat(&*(t_269), &*(Arc::<str>::from(" is not a change of a product record")));
t_271 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_270)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_271, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_272 = __f0.clone();
v_273 = __f1.clone();
v_274 = __f2.clone();
v_275 = __f3.clone();
t_276 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_277 = __nm_cat(&*(t_276), &*(Arc::<str>::from(" is not a change of a product record")));
t_278 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_277)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_278, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_279 = __f0.clone();
v_280 = __f1.clone();
v_281 = __f2.clone();
v_282 = __f3.clone();
v_283 = __f4.clone();
v_284 = __f5.clone();
t_285 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_286 = __nm_cat(&*(t_285), &*(Arc::<str>::from(" is not a change of a product record")));
t_287 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_286)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_287, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_288 = __f0.clone();
v_289 = __f1.clone();
t_290 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_291 = __nm_cat(&*(t_290), &*(Arc::<str>::from(" is not a change of a product record")));
t_292 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_291)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_292, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_293 = __f0.clone();
t_294 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_295 = __nm_cat(&*(t_294), &*(Arc::<str>::from(" is not a change of a product record")));
t_296 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_295)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_296, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_297 = __f0.clone();
t_298 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_299 = __nm_cat(&*(t_298), &*(Arc::<str>::from(" is not a change of a product record")));
t_300 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_299)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_300, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_301 = __f0.clone();
t_302 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_303 = __nm_cat(&*(t_302), &*(Arc::<str>::from(" is not a change of a product record")));
t_304 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_303)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_304, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_305 = __f0.clone();
t_306 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_307 = __nm_cat(&*(t_306), &*(Arc::<str>::from(" is not a change of a product record")));
t_308 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_307)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_308, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_309 = __f0.clone();
t_310 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_311 = __nm_cat(&*(t_310), &*(Arc::<str>::from(" is not a change of a product record")));
t_312 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_311)) };
r_313 = Tstd_Tuple2_19b4253f { f_0: t_312, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_313;
}

pub fn k_strata_kernel_products_entity_14ddafbe_u(mut a0: Tstrata_types_EntityKind, mut a1: Arc<str>) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_0: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_EntityRef>::new());
t_1 = Tstrata_types_EntityRef { f_0: a0, f_1: a1 };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.products.entity", &mut __t, __v); __t };
}

pub fn k_strata_kernel_products_exists_61b212e0_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_EntityRef) -> Tstd_Option_eb5e3c8e {
let mut t_0: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut v_12: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut t_13: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>);
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut r_16: u8 = 0u8;
let mut t_17: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_18: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_23: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_28: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_31: u8 = 0u8;
let mut t_32: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_33: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_36: u8 = 0u8;
let mut t_37: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut v_38: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_39: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_42: u8 = 0u8;
let mut t_43: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut v_44: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_45: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_46: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut r_49: u8 = 0u8;
let mut t_50: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut v_51: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_52: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_53: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_56: u8 = 0u8;
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Tstd_Option_1b021e91 = Tstd_Option_1b021e91::__nm_zero();
let mut v_59: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_60: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_61: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut v_62: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_63: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_64: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut v_65: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_66: Arc<str> = Arc::<str>::from("");
let mut x_67: Arc<str> = Arc::<str>::from("");
let mut x_81: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_82: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut v_83: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_84: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_85: u8 = 0u8;
let mut v_86: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_87: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut r_88: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut r_89: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_90: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_91: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_92: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_95: u8 = 0u8;
let mut t_96: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_97: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_98: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_101: u8 = 0u8;
let mut t_102: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut v_103: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
let mut t_104: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut r_106: u8 = 0u8;
let mut t_107: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut v_108: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_109: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut r_112: u8 = 0u8;
let mut t_113: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_114: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_115: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_118: u8 = 0u8;
let mut t_119: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_120: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_121: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut r_124: u8 = 0u8;
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Tstd_Option_1fb2d2eb = Tstd_Option_1fb2d2eb::__nm_zero();
let mut v_127: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut r_128: u8 = 0u8;
let mut t_129: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut v_130: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_131: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>);
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut r_134: u8 = 0u8;
let mut t_135: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut v_136: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut t_137: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>);
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_140: u8 = 0u8;
let mut r_141: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
t_0 = a1.f_0.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_EntityKind::C0 => {
t_1 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_2 = a0.f_1.clone();
t_3 = a1.f_1.clone();
t_4 = Tstrata_types_ObjectTypeId { f_0: t_3 };
t_5 = k_std_map_has_603daa88_u(t_1, t_2, t_4);
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(t_5)) };
}
__nm_Tstrata_types_EntityKind::C1 => {
t_6 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_7 = a0.f_2.clone();
t_8 = a1.f_1.clone();
t_9 = Tstrata_types_RoleId { f_0: t_8 };
t_10 = k_std_map_has_17017063_u(t_6, t_7, t_9);
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(t_10)) };
}
__nm_Tstrata_types_EntityKind::C2 => {
t_11 = a0.f_14.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_036c948e::C0 => {
r_16 = 0u8;
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { k_strata_types_CapabilityName_cmp_66e8d360(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>) };
t_14 = a1.f_1.clone();
t_15 = Tstrata_types_CapabilityName { f_0: t_14 };
r_16 = k_std_map_has_0c120a9d_u(t_13, v_12, t_15);
}
_ => {
__nm_trap();
}
}
}
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_16)) };
}
__nm_Tstrata_types_EntityKind::C3 => {
t_17 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_18 = a0.f_6.clone();
t_19 = a1.f_1.clone();
t_20 = Tstrata_types_PolicyId { f_0: t_19 };
t_21 = k_std_map_has_de378564_u(t_17, t_18, t_20);
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(t_21)) };
}
__nm_Tstrata_types_EntityKind::C4 => {
t_22 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_23 = a0.f_7.clone();
t_24 = a1.f_1.clone();
t_25 = Tstrata_types_WorkflowId { f_0: t_24 };
t_26 = k_std_map_has_7cb01060_u(t_22, t_23, t_25);
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(t_26)) };
}
__nm_Tstrata_types_EntityKind::C5 => {
t_27 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_28 = a0.f_8.clone();
t_29 = a1.f_1.clone();
t_30 = Tstrata_types_QueryId { f_0: t_29 };
t_31 = k_std_map_has_68c960c3_u(t_27, t_28, t_30);
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(t_31)) };
}
__nm_Tstrata_types_EntityKind::C6 => {
t_32 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_33 = a0.f_9.clone();
t_34 = a1.f_1.clone();
t_35 = Tstrata_types_ViewId { f_0: t_34 };
t_36 = k_std_map_has_eacd6021_u(t_32, t_33, t_35);
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(t_36)) };
}
__nm_Tstrata_types_EntityKind::C7 => {
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
}
__nm_Tstrata_types_EntityKind::C8 => {
t_37 = a0.f_13.clone();
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_d569fa66::C0 => {
r_42 = 0u8;
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
v_38 = __f0.clone();
t_39 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_40 = a1.f_1.clone();
t_41 = Tstrata_types_SettingId { f_0: t_40 };
r_42 = k_std_map_has_cfe66c13_u(t_39, v_38, t_41);
}
_ => {
__nm_trap();
}
}
}
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_42)) };
}
__nm_Tstrata_types_EntityKind::C9 => {
t_43 = a0.f_15.clone();
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_49 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_46 = v_44.f_0.clone();
t_47 = a1.f_1.clone();
t_48 = Tstrata_types_LedgerUnit { f_0: t_47 };
r_49 = k_std_map_has_cccebae6_u(t_45, t_46, t_48);
}
_ => {
__nm_trap();
}
}
}
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_49)) };
}
__nm_Tstrata_types_EntityKind::C10 => {
t_50 = a0.f_15.clone();
{ let __nm_s = t_50;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_56 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_51 = __f0.clone();
t_52 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_53 = v_51.f_1.clone();
t_54 = a1.f_1.clone();
t_55 = Tstrata_types_LedgerPoolName { f_0: t_54 };
r_56 = k_std_map_has_b0354769_u(t_52, t_53, t_55);
}
_ => {
__nm_trap();
}
}
}
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_56)) };
}
__nm_Tstrata_types_EntityKind::C11 => {
t_57 = a1.f_1.clone();
t_58 = k_strata_kernel_products_ledger_limit_ref_2f7296c7(t_57);
{ let __nm_s = t_58;
match &*__nm_s.v {
__nm_Tstd_Option_1b021e91::C0 => {
r_89 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(0u8)) };
}
__nm_Tstd_Option_1b021e91::C1(__f0) => {
v_59 = __f0.clone();
{ let __nm_s = v_59;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerDefinitionRef::C0(__f0) => {
v_60 = __f0.clone();
r_88 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(0u8)) };
}
__nm_Tstrata_types_LedgerDefinitionRef::C1(__f0) => {
v_61 = __f0.clone();
r_88 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(0u8)) };
}
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
v_64 = __f2.clone();
{ let __nm_s = v_63;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
{ let __nm_s = v_64;
match &*__nm_s.v {
__nm_Tstd_Option_19a690c6::C0 => {
r_66 = Arc::<str>::from("");
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_65 = __f0.clone();
r_66 = v_65.f_0.clone();
}
_ => {
__nm_trap();
}
}
}
x_67 = r_66;
x_81 = { let __c0 = v_62; let __c1 = x_67; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_products_exists_61b212e0_u_l_68(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_82 = a0.f_15.clone();
{ let __nm_s = t_82;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_85 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_83 = __f0.clone();
t_84 = v_83.f_2.clone();
r_85 = k_std_array_any_b535d3c4_u(x_81, t_84);
}
_ => {
__nm_trap();
}
}
}
r_87 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_85)) };
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_86 = __f0.clone();
r_87 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
}
_ => {
__nm_trap();
}
}
}
r_88 = r_87;
}
_ => {
__nm_trap();
}
}
}
r_89 = r_88;
}
_ => {
__nm_trap();
}
}
}
r_141 = r_89;
}
__nm_Tstrata_types_EntityKind::C12 => {
t_90 = a0.f_16.clone();
{ let __nm_s = t_90;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_95 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_91 = __f0.clone();
t_92 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
t_93 = a1.f_1.clone();
t_94 = Tstrata_types_TemplateId { f_0: t_93 };
r_95 = k_std_map_has_5bd37e71_u(t_92, v_91, t_94);
}
_ => {
__nm_trap();
}
}
}
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_95)) };
}
__nm_Tstrata_types_EntityKind::C13 => {
t_96 = a0.f_17.clone();
{ let __nm_s = t_96;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_101 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_97 = __f0.clone();
t_98 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
t_99 = a1.f_1.clone();
t_100 = Tstrata_types_TemplateId { f_0: t_99 };
r_101 = k_std_map_has_ed48918e_u(t_98, v_97, t_100);
}
_ => {
__nm_trap();
}
}
}
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_101)) };
}
__nm_Tstrata_types_EntityKind::C14 => {
t_102 = a0.f_18.clone();
{ let __nm_s = t_102;
match &*__nm_s.v {
__nm_Tstd_Option_b7b7d024::C0 => {
r_106 = 0u8;
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
v_103 = __f0.clone();
t_104 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_105 = a1.f_1.clone();
r_106 = k_std_map_has_e04d1dcc_u(t_104, v_103, t_105);
}
_ => {
__nm_trap();
}
}
}
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_106)) };
}
__nm_Tstrata_types_EntityKind::C15 => {
t_107 = a0.f_10.clone();
{ let __nm_s = t_107;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_112 = 0u8;
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_108 = __f0.clone();
t_109 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
t_110 = a1.f_1.clone();
t_111 = Tstrata_types_TriggerId { f_0: t_110 };
r_112 = k_std_map_has_652e82ba_u(t_109, v_108, t_111);
}
_ => {
__nm_trap();
}
}
}
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_112)) };
}
__nm_Tstrata_types_EntityKind::C16 => {
t_113 = a0.f_11.clone();
{ let __nm_s = t_113;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_118 = 0u8;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_114 = __f0.clone();
t_115 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_116 = a1.f_1.clone();
t_117 = Tstrata_types_WorkflowId { f_0: t_116 };
r_118 = k_std_map_has_c4ce051a_u(t_115, v_114, t_117);
}
_ => {
__nm_trap();
}
}
}
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_118)) };
}
__nm_Tstrata_types_EntityKind::C17 => {
t_119 = a0.f_12.clone();
{ let __nm_s = t_119;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_124 = 0u8;
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_120 = __f0.clone();
t_121 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_122 = a1.f_1.clone();
t_123 = Tstrata_types_TenantOperationId { f_0: t_122 };
r_124 = k_std_map_has_62d58222_u(t_121, v_120, t_123);
}
_ => {
__nm_trap();
}
}
}
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_124)) };
}
__nm_Tstrata_types_EntityKind::C18 => {
t_125 = a1.f_1.clone();
t_126 = k_strata_kernel_ui_element_745b5b04_u(a0, t_125);
{ let __nm_s = t_126;
match &*__nm_s.v {
__nm_Tstd_Option_1fb2d2eb::C0 => {
r_128 = 0u8;
}
__nm_Tstd_Option_1fb2d2eb::C1(__f0) => {
v_127 = __f0.clone();
r_128 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_128)) };
}
__nm_Tstrata_types_EntityKind::C19 => {
t_129 = a0.f_22.clone();
{ let __nm_s = t_129;
match &*__nm_s.v {
__nm_Tstd_Option_ad3387a8::C0 => {
r_134 = 0u8;
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
v_130 = __f0.clone();
t_131 = { (Arc::new(move |_a0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { k_strata_types_HoldRuleId_cmp_8eca5ded(_a0) }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>) };
t_132 = a1.f_1.clone();
t_133 = Tstrata_types_HoldRuleId { f_0: t_132 };
r_134 = k_std_map_has_549458a0_u(t_131, v_130, t_133);
}
_ => {
__nm_trap();
}
}
}
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_134)) };
}
__nm_Tstrata_types_EntityKind::C20 => {
t_135 = a0.f_24.clone();
{ let __nm_s = t_135;
match &*__nm_s.v {
__nm_Tstd_Option_a89b1db4::C0 => {
r_140 = 0u8;
}
__nm_Tstd_Option_a89b1db4::C1(__f0) => {
v_136 = __f0.clone();
t_137 = { (Arc::new(move |_a0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { k_strata_types_SeparationId_cmp_674b3f4b(_a0) }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>) };
t_138 = a1.f_1.clone();
t_139 = Tstrata_types_SeparationId { f_0: t_138 };
r_140 = k_std_map_has_9bc28bfd_u(t_137, v_136, t_139);
}
_ => {
__nm_trap();
}
}
}
r_141 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_140)) };
}
_ => {
__nm_trap();
}
}
}
return r_141;
}

pub fn k_strata_kernel_products_exists_61b212e0_u_l_68(mut cp_70: Tstrata_types_LedgerUnit, mut cp_78: Arc<str>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_69: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_71: u8 = 0u8;
let mut t_72: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_73: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_74: u8 = 0u8;
let mut t_75: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut v_76: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_77: Arc<str> = Arc::<str>::from("");
let mut t_79: u8 = 0u8;
let mut t_80: u8 = 0u8;
t_69 = a0.f_0.clone();
t_71 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_69, cp_70);
t_72 = a0.f_1.clone();
{ let __nm_s = t_72;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_74 = 1u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_73 = __f0.clone();
r_74 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_75 = a0.f_6.clone();
{ let __nm_s = t_75;
match &*__nm_s.v {
__nm_Tstd_Option_19a690c6::C0 => {
r_77 = Arc::<str>::from("");
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_76 = __f0.clone();
r_77 = v_76.f_0.clone();
}
_ => {
__nm_trap();
}
}
}
t_79 = __nm_seq(&*(r_77), &*(cp_78));
t_80 = ((r_74) & (t_79));
return ((t_71) & (t_80));
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Option_ac72a09a {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut t_2: Tstd_Tuple2_978c4f4b = Tstd_Tuple2_978c4f4b::__nm_zero();
let mut t_3: Tstd_Tuple2_978c4f4b = Tstd_Tuple2_978c4f4b::__nm_zero();
let mut t_4: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_12: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_16: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_21: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_22: u8 = 0u8;
let mut t_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_24: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_27: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_28: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_31: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_32: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_35: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_36: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_37: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_38: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_39: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_40: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_41: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_42: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_43: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_44: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_45: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_46: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_47: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_48: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_49: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_50: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_51: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_52: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_53: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_54: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_55: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_56: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_57: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_58: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_59: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_60: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_61: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_62: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_63: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_64: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_65: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_66: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_67: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_68: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_69: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_70: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_71: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_72: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_73: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_74: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_75: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_76: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_77: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_78: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_79: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_80: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_81: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_82: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_83: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_84: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_85: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_87: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_88: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_89: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_91: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_92: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_93: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_94: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_95: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_96: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_97: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_98: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_99: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_100: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_101: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_102: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_103: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_104: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_105: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_106: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_107: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_108: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_109: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_110: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_111: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_112: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_113: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_114: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_115: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_116: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_117: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_119: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_120: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_121: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_123: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_124: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_127: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_128: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_129: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_130: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_131: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_132: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_133: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_134: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_135: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_136: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_137: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_138: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_139: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_140: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_141: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_142: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_144: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_145: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_146: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_147: u8 = 0u8;
let mut t_148: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_149: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_150: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_151: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_152: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_153: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_154: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_155: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_156: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_157: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_158: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_159: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_160: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_161: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_162: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_163: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_164: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_165: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_166: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_167: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_170: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_171: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_172: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_173: Tstd_Option_a250239d = Tstd_Option_a250239d::__nm_zero();
let mut t_174: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_175: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_176: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut t_179: u8 = 0u8;
let mut t_180: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_188: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut t_189: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_190: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut t_191: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut t_192: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_193: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut r_194: Tstd_Tuple2_978c4f4b = Tstd_Tuple2_978c4f4b::__nm_zero();
let mut r_195: Tstd_Tuple2_978c4f4b = Tstd_Tuple2_978c4f4b::__nm_zero();
let mut v_196: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_197: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_198: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut t_199: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut t_200: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_201: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_202: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_203: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_204: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_205: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_206: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_207: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_208: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_209: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_210: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_211: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_212: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_213: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_214: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_215: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_216: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_217: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_218: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_219: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_220: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_221: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_222: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_223: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_224: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_225: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_226: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_227: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_228: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_229: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_230: Arc<str> = Arc::<str>::from("");
let mut v_231: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_232: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_233: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_234: Arc<str> = Arc::<str>::from("");
let mut t_235: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_236: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_237: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_238: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_239: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_240: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_241: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_242: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_243: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_244: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_245: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut v_246: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_247: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_248: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut r_249: Tstd_Tuple2_978c4f4b = Tstd_Tuple2_978c4f4b::__nm_zero();
let mut v_250: Arc<str> = Arc::<str>::from("");
let mut r_251: Tstd_Tuple2_978c4f4b = Tstd_Tuple2_978c4f4b::__nm_zero();
let mut t_252: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_253: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_254: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_255: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_256: u64 = 0u64;
let mut t_257: u64 = 0u64;
let mut t_259: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut t_260: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_261: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_262: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_263: u64 = 0u64;
let mut t_264: u64 = 0u64;
let mut t_266: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_267: Arc<str> = Arc::<str>::from("");
let mut t_268: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut v_269: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_270: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut t_271: Tstd_Set_25cfe336 = Tstd_Set_25cfe336::__nm_zero();
let mut t_272: u8 = 0u8;
let mut t_273: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut r_274: Arc<str> = Arc::<str>::from("");
let mut t_275: Arc<str> = Arc::<str>::from("");
let mut t_276: Arc<str> = Arc::<str>::from("");
let mut t_277: Arc<str> = Arc::<str>::from("");
let mut t_278: Arc<str> = Arc::<str>::from("");
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Arc<str> = Arc::<str>::from("");
let mut t_282: Arc<str> = Arc::<str>::from("");
let mut r_283: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_284: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_285: Arc<str> = Arc::<str>::from("");
let mut r_286: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_287: Arc<str> = Arc::<str>::from("");
let mut r_288: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_289: Arc<str> = Arc::<str>::from("");
let mut r_290: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_1 = k_std_set_empty_c03e4919();
t_2 = Tstd_Tuple2_978c4f4b { f_0: t_0, f_1: t_1 };
t_3 = t_2;
t_5 = 0u64;
t_6 = (a1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.products.foreign_change");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a1[__nm_ix(t_5)].clone();
t_8 = t_3.f_0.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
t_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_12 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_11, f_1: t_12 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
t_15 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_16 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_15, f_1: t_16 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
v_20 = __f3.clone();
v_21 = __f4.clone();
v_22 = __f5.clone();
t_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_24 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_23, f_1: t_24 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
t_27 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_28 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_27, f_1: t_28 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
t_31 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_32 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_31, f_1: t_32 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
t_35 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_36 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_35, f_1: t_36 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_37 = __f0.clone();
t_38 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_39 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_38, f_1: t_39 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
t_42 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_43 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_42, f_1: t_43 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_44 = __f0.clone();
t_45 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_46 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_45, f_1: t_46 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_47 = __f0.clone();
t_48 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_49 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_48, f_1: t_49 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_50 = __f0.clone();
t_51 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_52 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_51, f_1: t_52 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_53 = __f0.clone();
t_54 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_55 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_54, f_1: t_55 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_56 = __f0.clone();
t_57 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_58 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_57, f_1: t_58 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_59 = __f0.clone();
t_60 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_61 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_60, f_1: t_61 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_62 = __f0.clone();
t_63 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_64 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_63, f_1: t_64 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_65 = __f0.clone();
t_66 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_67 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_66, f_1: t_67 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_68 = __f0.clone();
t_69 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_70 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_69, f_1: t_70 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_71 = __f0.clone();
t_72 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_73 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_72, f_1: t_73 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_74 = __f0.clone();
t_75 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_76 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_75, f_1: t_76 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_77 = __f0.clone();
t_78 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_79 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_78, f_1: t_79 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_80 = __f0.clone();
t_81 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_82 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_81, f_1: t_82 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_83 = __f0.clone();
t_84 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_85 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_84, f_1: t_85 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
t_88 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_89 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_88, f_1: t_89 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
t_92 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_93 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_92, f_1: t_93 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_94 = __f0.clone();
t_95 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_96 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_95, f_1: t_96 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_97 = __f0.clone();
t_98 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_99 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_98, f_1: t_99 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_100 = __f0.clone();
t_101 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_102 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_101, f_1: t_102 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_103 = __f0.clone();
t_104 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_105 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_104, f_1: t_105 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_106 = __f0.clone();
t_107 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_108 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_107, f_1: t_108 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_109 = __f0.clone();
t_110 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_111 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_110, f_1: t_111 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_112 = __f0.clone();
t_113 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_114 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_113, f_1: t_114 };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_115 = __f0.clone();
t_116 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_117 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_116, f_1: t_117 };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_118 = __f0.clone();
v_119 = __f1.clone();
t_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_121 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_120, f_1: t_121 };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_122 = __f0.clone();
t_123 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_124 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_123, f_1: t_124 };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_125 = __f0.clone();
v_126 = __f1.clone();
t_127 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_128 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_127, f_1: t_128 };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_129 = __f0.clone();
t_130 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_131 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_130, f_1: t_131 };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_132 = __f0.clone();
v_133 = __f1.clone();
t_134 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_135 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_134, f_1: t_135 };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_136 = __f0.clone();
t_137 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_138 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_137, f_1: t_138 };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_139 = __f0.clone();
v_140 = __f1.clone();
t_141 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_142 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_141, f_1: t_142 };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_143 = __f0.clone();
t_144 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_145 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_144, f_1: t_145 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_146 = __f0.clone();
v_147 = __f1.clone();
t_148 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_149 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_148, f_1: t_149 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_150 = __f0.clone();
t_151 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_152 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_151, f_1: t_152 };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_153 = __f0.clone();
t_154 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_155 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_154, f_1: t_155 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_156 = __f0.clone();
t_157 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_158 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_157, f_1: t_158 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_159 = __f0.clone();
t_160 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_161 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_160, f_1: t_161 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_162 = __f0.clone();
t_163 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_164 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_163, f_1: t_164 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_165 = __f0.clone();
t_166 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_167 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_166, f_1: t_167 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_168 = __f0.clone();
t_169 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_170 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_169, f_1: t_170 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_171 = __f0.clone();
t_172 = v_171.f_0.clone();
t_173 = k_strata_kernel_products_get_a404526c_u(a0.clone(), t_172);
{ let __nm_s = t_173;
match &*__nm_s.v {
__nm_Tstd_Option_a250239d::C0 => {
t_174 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_175 = t_3.f_1.clone();
r_195 = Tstd_Tuple2_978c4f4b { f_0: t_174, f_1: t_175 };
}
__nm_Tstd_Option_a250239d::C1(__f0) => {
v_176 = __f0.clone();
t_177 = v_176.f_1.clone();
t_178 = v_171.f_1.clone();
t_179 = __nm_seq(&*(t_177), &*(t_178));
if (t_179) != 0 {
t_180 = v_171.f_0.clone();
t_181 = t_180.f_0.clone();
t_182 = __nm_cat(&*(Arc::<str>::from("the record of the product ")), &*(t_181));
t_183 = __nm_cat(&*(t_182), &*(Arc::<str>::from(" at version ")));
t_184 = v_171.f_1.clone();
t_185 = __nm_cat(&*(t_183), &*(t_184));
t_186 = __nm_cat(&*(t_185), &*(Arc::<str>::from(" is already installed; only an upgrade to another version replaces it")));
t_187 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_186)) };
t_188 = t_3.f_1.clone();
r_194 = Tstd_Tuple2_978c4f4b { f_0: t_187, f_1: t_188 };
} else {
t_189 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_190 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
t_191 = t_3.f_1.clone();
t_192 = v_171.f_0.clone();
t_193 = k_std_set_insert_69d37aac_u(t_190, t_191, t_192);
r_194 = Tstd_Tuple2_978c4f4b { f_0: t_189, f_1: t_193 };
}
r_195 = r_194;
}
_ => {
__nm_trap();
}
}
}
r_249 = r_195;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_196 = __f0.clone();
t_197 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_198 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
t_199 = t_3.f_1.clone();
t_200 = k_std_set_insert_69d37aac_u(t_198, t_199, v_196);
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_197, f_1: t_200 };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_201 = __f0.clone();
v_202 = __f1.clone();
t_203 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_204 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_203, f_1: t_204 };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_205 = __f0.clone();
t_206 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_207 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_206, f_1: t_207 };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_208 = __f0.clone();
t_209 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_210 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_209, f_1: t_210 };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_211 = __f0.clone();
v_212 = __f1.clone();
v_213 = __f2.clone();
t_214 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_215 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_214, f_1: t_215 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_216 = __f0.clone();
v_217 = __f1.clone();
v_218 = __f2.clone();
v_219 = __f3.clone();
t_220 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_221 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_220, f_1: t_221 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_222 = __f0.clone();
v_223 = __f1.clone();
v_224 = __f2.clone();
v_225 = __f3.clone();
v_226 = __f4.clone();
v_227 = __f5.clone();
t_228 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_229 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_228, f_1: t_229 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_230 = __f0.clone();
v_231 = __f1.clone();
t_232 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_233 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_232, f_1: t_233 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_234 = __f0.clone();
t_235 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_236 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_235, f_1: t_236 };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_237 = __f0.clone();
t_238 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_239 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_238, f_1: t_239 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_240 = __f0.clone();
t_241 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_242 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_241, f_1: t_242 };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_243 = __f0.clone();
t_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_245 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_244, f_1: t_245 };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_246 = __f0.clone();
t_247 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_248 = t_3.f_1.clone();
r_249 = Tstd_Tuple2_978c4f4b { f_0: t_247, f_1: t_248 };
}
_ => {
__nm_trap();
}
}
}
r_251 = r_249;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_250 = __f0.clone();
r_251 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_251;
t_5 = (t_5).wrapping_add(1u64);
}
t_252 = t_3.f_0.clone();
{ let __nm_s = t_252;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_253 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_254 = t_253;
t_256 = 0u64;
t_257 = (a1.len() as u64);
'l_L_258: loop {
__nm_tick("strata.kernel.products.foreign_change");
if ((((t_256) >= (t_257)) as u8)) != 0 {
break 'l_L_258;
} else {
}
t_255 = a1[__nm_ix(t_256)].clone();
{ let __nm_s = t_254.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_259 = k_strata_kernel_products_touched_d4ac2451(t_255);
t_260 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_261 = t_260;
t_263 = 0u64;
t_264 = (t_259.len() as u64);
'l_L_265: loop {
__nm_tick("strata.kernel.products.foreign_change");
if ((((t_263) >= (t_264)) as u8)) != 0 {
break 'l_L_265;
} else {
}
t_262 = t_259[__nm_ix(t_263)].clone();
{ let __nm_s = t_261.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_266 = t_262.f_0.clone();
t_267 = t_262.f_1.clone();
t_268 = k_strata_kernel_products_owner_of_3c88b598_u(a0.clone(), t_266, t_267);
{ let __nm_s = t_268;
match &*__nm_s.v {
__nm_Tstd_Option_3c059af0::C0 => {
r_284 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_3c059af0::C1(__f0) => {
v_269 = __f0.clone();
t_270 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
t_271 = t_3.f_1.clone();
t_272 = k_std_set_has_ad8573f0_u(t_270, t_271, v_269.clone());
if (t_272) != 0 {
r_283 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
} else {
t_273 = t_262.f_0.clone();
{ let __nm_s = t_273;
match &*__nm_s.v {
__nm_Tstrata_types_EntityKind::C0 => {
r_274 = Arc::<str>::from("object");
}
__nm_Tstrata_types_EntityKind::C1 => {
r_274 = Arc::<str>::from("role");
}
__nm_Tstrata_types_EntityKind::C2 => {
r_274 = Arc::<str>::from("capability");
}
__nm_Tstrata_types_EntityKind::C3 => {
r_274 = Arc::<str>::from("policy");
}
__nm_Tstrata_types_EntityKind::C4 => {
r_274 = Arc::<str>::from("workflow");
}
__nm_Tstrata_types_EntityKind::C5 => {
r_274 = Arc::<str>::from("query");
}
__nm_Tstrata_types_EntityKind::C6 => {
r_274 = Arc::<str>::from("view");
}
__nm_Tstrata_types_EntityKind::C7 => {
r_274 = Arc::<str>::from("segment");
}
__nm_Tstrata_types_EntityKind::C8 => {
r_274 = Arc::<str>::from("setting");
}
__nm_Tstrata_types_EntityKind::C9 => {
r_274 = Arc::<str>::from("ledger-unit");
}
__nm_Tstrata_types_EntityKind::C10 => {
r_274 = Arc::<str>::from("ledger-pool");
}
__nm_Tstrata_types_EntityKind::C11 => {
r_274 = Arc::<str>::from("ledger-limit");
}
__nm_Tstrata_types_EntityKind::C12 => {
r_274 = Arc::<str>::from("mail-template");
}
__nm_Tstrata_types_EntityKind::C13 => {
r_274 = Arc::<str>::from("notice-template");
}
__nm_Tstrata_types_EntityKind::C14 => {
r_274 = Arc::<str>::from("token");
}
__nm_Tstrata_types_EntityKind::C15 => {
r_274 = Arc::<str>::from("trigger");
}
__nm_Tstrata_types_EntityKind::C16 => {
r_274 = Arc::<str>::from("automation");
}
__nm_Tstrata_types_EntityKind::C17 => {
r_274 = Arc::<str>::from("operation");
}
__nm_Tstrata_types_EntityKind::C18 => {
r_274 = Arc::<str>::from("ui-element");
}
__nm_Tstrata_types_EntityKind::C19 => {
r_274 = Arc::<str>::from("hold-rule");
}
__nm_Tstrata_types_EntityKind::C20 => {
r_274 = Arc::<str>::from("separation");
}
_ => {
__nm_trap();
}
}
}
t_275 = __nm_cat(&*(Arc::<str>::from("the ")), &*(r_274));
t_276 = __nm_cat(&*(t_275), &*(Arc::<str>::from(" ")));
t_277 = t_262.f_1.clone();
t_278 = __nm_cat(&*(t_276), &*(t_277));
t_279 = __nm_cat(&*(t_278), &*(Arc::<str>::from(" is owned by the product ")));
t_280 = v_269.f_0.clone();
t_281 = __nm_cat(&*(t_279), &*(t_280));
t_282 = __nm_cat(&*(t_281), &*(Arc::<str>::from("; it changes only through that product's upgrade or removal")));
r_283 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_282)) };
}
r_284 = r_283;
}
_ => {
__nm_trap();
}
}
}
r_286 = r_284;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_285 = __f0.clone();
r_286 = t_261;
}
_ => {
__nm_trap();
}
}
}
t_261 = r_286;
t_263 = (t_263).wrapping_add(1u64);
}
r_288 = t_261;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_287 = __f0.clone();
r_288 = t_254;
}
_ => {
__nm_trap();
}
}
}
t_254 = r_288;
t_256 = (t_256).wrapping_add(1u64);
}
r_290 = t_254;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_289 = __f0.clone();
r_290 = t_3.f_0.clone();
}
_ => {
__nm_trap();
}
}
}
return r_290;
}

pub fn k_strata_kernel_products_get_a404526c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ProductId) -> Tstd_Option_a250239d {
let mut t_0: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut v_1: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut r_3: Tstd_Option_a250239d = Tstd_Option_a250239d::__nm_zero();
t_0 = a0.f_19.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_7acb0ed7::C0 => {
r_3 = Tstd_Option_a250239d { v: Arc::new(__nm_Tstd_Option_a250239d::C0) };
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
r_3 = k_std_map_get_a13c5efa_u(t_2, v_1, a1);
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_products_is_product_change_25453d2b(mut a0: Tstrata_types_SchemaChange) -> u8 {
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
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_61 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_62 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_63 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_64 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_65 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_66 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_67 = __f0.clone();
r_92 = 1u8;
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

pub fn k_strata_kernel_products_is_staging_role_7ec0bfc5(mut a0: Arc<str>) -> u8 {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307(0u8);
return k_std_str_ends_with_8b272ed6_u(a0, t_0);
}

pub fn k_strata_kernel_products_ledger_limit_id_935b7f60_u(mut a0: Tstrata_types_LedgerUnit, mut a1: Tstd_Option_fa0a2375, mut a2: Tstd_Option_19a690c6) -> Arc<str> {
let mut v_0: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut r_5: Arc<str> = Arc::<str>::from("");
let mut r_6: Arc<str> = Arc::<str>::from("");
let mut x_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_9: Arc<str> = Arc::<str>::from("");
let mut x_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_6 = Arc::<str>::from("");
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_0 = __f0.clone();
{ let __nm_s = v_0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_0.clone();
r_5 = __nm_cat(&*(Arc::<str>::from("principal:")), &*(t_2));
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_3 = __f0.clone();
t_4 = v_3.f_0.clone();
r_5 = __nm_cat(&*(Arc::<str>::from("pool:")), &*(t_4));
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
match &*__nm_s.v {
__nm_Tstd_Option_19a690c6::C0 => {
r_9 = Arc::<str>::from("");
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_8 = __f0.clone();
r_9 = v_8.f_0.clone();
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = a0.f_0.clone();
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from("#")));
t_13 = __nm_cat(&*(t_12), &*(x_7));
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from("#")));
return __nm_cat(&*(t_14), &*(x_10));
}

pub fn k_strata_kernel_products_ledger_limit_ref_2f7296c7(mut a0: Arc<str>) -> Tstd_Option_1b021e91 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u64 = 0u64;
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u64 = 0u64;
let mut x_15: Arc<str> = Arc::<str>::from("");
let mut x_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u64 = 0u64;
let mut x_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: u64 = 0u64;
let mut x_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Tstrata_types_Result_46ef12a2 = Tstrata_types_Result_46ef12a2::__nm_zero();
let mut v_33: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_34: u8 = 0u8;
let mut t_35: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut x_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: u64 = 0u64;
let mut x_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut t_50: u64 = 0u64;
let mut x_51: Arc<str> = Arc::<str>::from("");
let mut t_52: u8 = 0u8;
let mut t_53: Tstrata_types_Result_a974e693 = Tstrata_types_Result_a974e693::__nm_zero();
let mut v_54: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_55: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_56: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_57: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_58: Tstd_Option_f24e2c45 = Tstd_Option_f24e2c45::__nm_zero();
let mut t_59: u8 = 0u8;
let mut t_60: Tstrata_types_Result_6fd7a52f = Tstrata_types_Result_6fd7a52f::__nm_zero();
let mut v_61: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_62: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_63: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_64: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_65: Tstd_Option_f24e2c45 = Tstd_Option_f24e2c45::__nm_zero();
let mut r_66: Tstd_Option_f24e2c45 = Tstd_Option_f24e2c45::__nm_zero();
let mut r_67: Tstd_Option_f24e2c45 = Tstd_Option_f24e2c45::__nm_zero();
let mut r_68: Tstd_Option_f24e2c45 = Tstd_Option_f24e2c45::__nm_zero();
let mut r_69: Tstd_Option_f24e2c45 = Tstd_Option_f24e2c45::__nm_zero();
let mut v_70: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_71: u8 = 0u8;
let mut t_72: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_73: Tstrata_types_Result_58c12546 = Tstrata_types_Result_58c12546::__nm_zero();
let mut v_74: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_75: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut v_76: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_77: Tstd_Option_4e85f490 = Tstd_Option_4e85f490::__nm_zero();
let mut r_78: Tstd_Option_4e85f490 = Tstd_Option_4e85f490::__nm_zero();
let mut v_79: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_80: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut r_81: Tstd_Option_1b021e91 = Tstd_Option_1b021e91::__nm_zero();
let mut r_82: Tstd_Option_1b021e91 = Tstd_Option_1b021e91::__nm_zero();
let mut v_83: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_84: Tstd_Option_1b021e91 = Tstd_Option_1b021e91::__nm_zero();
let mut r_85: Tstd_Option_1b021e91 = Tstd_Option_1b021e91::__nm_zero();
let mut r_86: Tstd_Option_1b021e91 = Tstd_Option_1b021e91::__nm_zero();
x_0 = k_std_str_find_f01bda8b_u(a0.clone(), Arc::<str>::from("#"));
t_1 = Big::S(0i64);
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
r_86 = Tstd_Option_1b021e91 { v: Arc::new(__nm_Tstd_Option_1b021e91::C0) };
} else {
t_3 = Big::S(0i64);
t_4 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (((__nm_blt(x_0.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), t_3.clone())) | (__nm_blt(__nm_bsub(t_4.clone(), t_3.clone()), x_0.clone())))))))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_5 = (((__nm_btos(t_3.clone())) as u64)).wrapping_add(((__nm_btos(x_0.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_3.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_5)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_6 = __nm_sslice(&*(a0.clone()), ((__nm_btos(t_3)) as u64), ((__nm_btos(x_0.clone())) as u64));
t_7 = Big::S(1i64);
t_8 = __nm_badd(x_0.clone(), t_7);
t_9 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_10 = Big::S(1i64);
t_11 = __nm_badd(x_0, t_10);
t_12 = __nm_bsub(t_9, t_11);
t_13 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_12.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), t_8.clone())) | (__nm_blt(__nm_bsub(t_13.clone(), t_8.clone()), t_12.clone())))))))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_14 = (((__nm_btos(t_8.clone())) as u64)).wrapping_add(((__nm_btos(t_12.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_8.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_14)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_15 = __nm_sslice(&*(a0), ((__nm_btos(t_8)) as u64), ((__nm_btos(t_12)) as u64));
x_16 = k_std_str_find_f01bda8b_u(x_15.clone(), Arc::<str>::from("#"));
t_17 = Big::S(0i64);
t_18 = __nm_blt(x_16.clone(), t_17);
if (t_18) != 0 {
r_85 = Tstd_Option_1b021e91 { v: Arc::new(__nm_Tstd_Option_1b021e91::C0) };
} else {
t_19 = Big::S(0i64);
t_20 = __nm_bofu(((__nm_sblen(&*(x_15.clone()))) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (((__nm_blt(x_16.clone(), Big::S(0i64))) | (((__nm_blt(t_20.clone(), t_19.clone())) | (__nm_blt(__nm_bsub(t_20.clone(), t_19.clone()), x_16.clone())))))))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_21 = (((__nm_btos(t_19.clone())) as u64)).wrapping_add(((__nm_btos(x_16.clone())) as u64));
if ((((((__nm_sbound(&*(x_15.clone()), ((__nm_btos(t_19.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_15.clone()), t_21)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_22 = __nm_sslice(&*(x_15.clone()), ((__nm_btos(t_19)) as u64), ((__nm_btos(x_16.clone())) as u64));
t_23 = Big::S(1i64);
t_24 = __nm_badd(x_16.clone(), t_23);
t_25 = __nm_bofu(((__nm_sblen(&*(x_15.clone()))) as u128));
t_26 = Big::S(1i64);
t_27 = __nm_badd(x_16, t_26);
t_28 = __nm_bsub(t_25, t_27);
t_29 = __nm_bofu(((__nm_sblen(&*(x_15.clone()))) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (((__nm_blt(t_28.clone(), Big::S(0i64))) | (((__nm_blt(t_29.clone(), t_24.clone())) | (__nm_blt(__nm_bsub(t_29.clone(), t_24.clone()), t_28.clone())))))))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_30 = (((__nm_btos(t_24.clone())) as u64)).wrapping_add(((__nm_btos(t_28.clone())) as u64));
if ((((((__nm_sbound(&*(x_15.clone()), ((__nm_btos(t_24.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_15.clone()), t_30)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_31 = __nm_sslice(&*(x_15), ((__nm_btos(t_24)) as u64), ((__nm_btos(t_28)) as u64));
t_32 = k_strata_kernel_model_LedgerUnit_new_c8a82c08(x_6);
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstrata_types_Result_46ef12a2::C0(__f0) => {
v_33 = __f0.clone();
t_34 = __nm_seq(&*(x_22.clone()), &*(Arc::<str>::from("")));
if (t_34) != 0 {
t_35 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
r_69 = Tstd_Option_f24e2c45 { v: Arc::new(__nm_Tstd_Option_f24e2c45::C1(t_35)) };
} else {
x_36 = k_std_str_find_f01bda8b_u(x_22.clone(), Arc::<str>::from(":"));
t_37 = Big::S(0i64);
t_38 = __nm_blt(x_36.clone(), t_37);
if (t_38) != 0 {
r_68 = Tstd_Option_f24e2c45 { v: Arc::new(__nm_Tstd_Option_f24e2c45::C0) };
} else {
t_39 = Big::S(0i64);
t_40 = __nm_bofu(((__nm_sblen(&*(x_22.clone()))) as u128));
if (((__nm_blt(t_39.clone(), Big::S(0i64))) | (((__nm_blt(x_36.clone(), Big::S(0i64))) | (((__nm_blt(t_40.clone(), t_39.clone())) | (__nm_blt(__nm_bsub(t_40.clone(), t_39.clone()), x_36.clone())))))))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_41 = (((__nm_btos(t_39.clone())) as u64)).wrapping_add(((__nm_btos(x_36.clone())) as u64));
if ((((((__nm_sbound(&*(x_22.clone()), ((__nm_btos(t_39.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_22.clone()), t_41)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_42 = __nm_sslice(&*(x_22.clone()), ((__nm_btos(t_39)) as u64), ((__nm_btos(x_36.clone())) as u64));
t_43 = Big::S(1i64);
t_44 = __nm_badd(x_36.clone(), t_43);
t_45 = __nm_bofu(((__nm_sblen(&*(x_22.clone()))) as u128));
t_46 = Big::S(1i64);
t_47 = __nm_badd(x_36, t_46);
t_48 = __nm_bsub(t_45, t_47);
t_49 = __nm_bofu(((__nm_sblen(&*(x_22.clone()))) as u128));
if (((__nm_blt(t_44.clone(), Big::S(0i64))) | (((__nm_blt(t_48.clone(), Big::S(0i64))) | (((__nm_blt(t_49.clone(), t_44.clone())) | (__nm_blt(__nm_bsub(t_49.clone(), t_44.clone()), t_48.clone())))))))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_50 = (((__nm_btos(t_44.clone())) as u64)).wrapping_add(((__nm_btos(t_48.clone())) as u64));
if ((((((__nm_sbound(&*(x_22.clone()), ((__nm_btos(t_44.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_22.clone()), t_50)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_51 = __nm_sslice(&*(x_22), ((__nm_btos(t_44)) as u64), ((__nm_btos(t_48)) as u64));
t_52 = __nm_seq(&*(x_42.clone()), &*(Arc::<str>::from("principal")));
if (t_52) != 0 {
t_53 = k_strata_kernel_model_PrincipalId_new_005520f9(x_51);
{ let __nm_s = t_53;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a974e693::C0(__f0) => {
v_54 = __f0.clone();
t_55 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(v_54)) };
t_56 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(t_55)) };
r_58 = Tstd_Option_f24e2c45 { v: Arc::new(__nm_Tstd_Option_f24e2c45::C1(t_56)) };
}
__nm_Tstrata_types_Result_a974e693::C1(__f0) => {
v_57 = __f0.clone();
r_58 = Tstd_Option_f24e2c45 { v: Arc::new(__nm_Tstd_Option_f24e2c45::C0) };
}
_ => {
__nm_trap();
}
}
}
r_67 = r_58;
} else {
t_59 = __nm_seq(&*(x_42), &*(Arc::<str>::from("pool")));
if (t_59) != 0 {
t_60 = k_strata_kernel_model_LedgerPoolName_new_6ca8aa04(x_51);
{ let __nm_s = t_60;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6fd7a52f::C0(__f0) => {
v_61 = __f0.clone();
t_62 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(v_61)) };
t_63 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(t_62)) };
r_65 = Tstd_Option_f24e2c45 { v: Arc::new(__nm_Tstd_Option_f24e2c45::C1(t_63)) };
}
__nm_Tstrata_types_Result_6fd7a52f::C1(__f0) => {
v_64 = __f0.clone();
r_65 = Tstd_Option_f24e2c45 { v: Arc::new(__nm_Tstd_Option_f24e2c45::C0) };
}
_ => {
__nm_trap();
}
}
}
r_66 = r_65;
} else {
r_66 = Tstd_Option_f24e2c45 { v: Arc::new(__nm_Tstd_Option_f24e2c45::C0) };
}
r_67 = r_66;
}
r_68 = r_67;
}
r_69 = r_68;
}
{ let __nm_s = r_69;
match &*__nm_s.v {
__nm_Tstd_Option_f24e2c45::C0 => {
r_82 = Tstd_Option_1b021e91 { v: Arc::new(__nm_Tstd_Option_1b021e91::C0) };
}
__nm_Tstd_Option_f24e2c45::C1(__f0) => {
v_70 = __f0.clone();
t_71 = __nm_seq(&*(x_31.clone()), &*(Arc::<str>::from("")));
if (t_71) != 0 {
t_72 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
r_78 = Tstd_Option_4e85f490 { v: Arc::new(__nm_Tstd_Option_4e85f490::C1(t_72)) };
} else {
t_73 = k_strata_kernel_model_LedgerScope_new_ffa48cef(x_31);
{ let __nm_s = t_73;
match &*__nm_s.v {
__nm_Tstrata_types_Result_58c12546::C0(__f0) => {
v_74 = __f0.clone();
t_75 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(v_74)) };
r_77 = Tstd_Option_4e85f490 { v: Arc::new(__nm_Tstd_Option_4e85f490::C1(t_75)) };
}
__nm_Tstrata_types_Result_58c12546::C1(__f0) => {
v_76 = __f0.clone();
r_77 = Tstd_Option_4e85f490 { v: Arc::new(__nm_Tstd_Option_4e85f490::C0) };
}
_ => {
__nm_trap();
}
}
}
r_78 = r_77;
}
{ let __nm_s = r_78;
match &*__nm_s.v {
__nm_Tstd_Option_4e85f490::C0 => {
r_81 = Tstd_Option_1b021e91 { v: Arc::new(__nm_Tstd_Option_1b021e91::C0) };
}
__nm_Tstd_Option_4e85f490::C1(__f0) => {
v_79 = __f0.clone();
t_80 = Tstrata_types_LedgerDefinitionRef { v: Arc::new(__nm_Tstrata_types_LedgerDefinitionRef::C2(v_33, v_70, v_79)) };
r_81 = Tstd_Option_1b021e91 { v: Arc::new(__nm_Tstd_Option_1b021e91::C1(t_80)) };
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
r_84 = r_82;
}
__nm_Tstrata_types_Result_46ef12a2::C1(__f0) => {
v_83 = __f0.clone();
r_84 = Tstd_Option_1b021e91 { v: Arc::new(__nm_Tstd_Option_1b021e91::C0) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_84;
}
r_86 = r_85;
}
return r_86;
}

pub fn k_strata_kernel_products_list_1dc62269(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_InstalledProduct>> {
let mut t_0: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut v_1: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut r_2: Arc<Vec<Tstrata_types_InstalledProduct>> = Arc::new(Vec::new());
t_0 = a0.f_19.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_7acb0ed7::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_InstalledProduct>::new());
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_std_map_values_9b75d126(v_1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_products_owner_of_3c88b598_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_EntityKind, mut a2: Arc<str>) -> Tstd_Option_3c059af0 {
let mut t_0: Arc<Vec<Tstrata_types_InstalledProduct>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut t_2: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut t_3: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_14: Arc<dyn Fn(Tstrata_types_EntityRef) -> u8> = (Arc::new(|_p0: Tstrata_types_EntityRef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_EntityRef) -> u8>);
let mut t_15: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut t_16: u8 = 0u8;
let mut t_17: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut r_18: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut v_19: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut r_20: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
t_0 = k_strata_kernel_products_list_1dc62269(a0);
t_1 = Tstd_Option_3c059af0 { v: Arc::new(__nm_Tstd_Option_3c059af0::C0) };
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
t_14 = { let __c0 = a1.clone(); let __c1 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_EntityRef| -> u8 { k_strata_kernel_products_owner_of_3c88b598_u_l_7(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_EntityRef) -> u8>) };
t_15 = t_3.f_3.clone();
t_16 = k_std_array_any_0985f0ca_u(t_14, t_15);
if (t_16) != 0 {
t_17 = t_3.f_0.clone();
r_18 = Tstd_Option_3c059af0 { v: Arc::new(__nm_Tstd_Option_3c059af0::C1(t_17)) };
} else {
r_18 = Tstd_Option_3c059af0 { v: Arc::new(__nm_Tstd_Option_3c059af0::C0) };
}
r_20 = r_18;
}
__nm_Tstd_Option_3c059af0::C1(__f0) => {
v_19 = __f0.clone();
r_20 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_20;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_products_owner_of_3c88b598_u_l_7(mut cp_9: Tstrata_types_EntityKind, mut cp_12: Arc<str>, mut a0: Tstrata_types_EntityRef) -> u8 {
let mut t_8: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_13: u8 = 0u8;
t_8 = a0.f_0.clone();
t_10 = k_strata_types_EntityKind_eq_74ebbaa8_u(t_8, cp_9);
t_11 = a0.f_1.clone();
t_13 = __nm_seq(&*(t_11), &*(cp_12));
return ((t_10) & (t_13));
}

pub fn k_strata_kernel_products_problems_8aa5d983_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut v_1: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut t_2: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
let mut t_3: Tstd_Map_acf448c6 = Tstd_Map_acf448c6::__nm_zero();
let mut t_4: Tstd_Set_4996b1f3 = Tstd_Set_4996b1f3::__nm_zero();
let mut t_5: Tstd_Tuple2_9ba059f0 = Tstd_Tuple2_9ba059f0::__nm_zero();
let mut t_6: Tstd_Tuple2_fcc24a67 = Tstd_Tuple2_fcc24a67::__nm_zero();
let mut t_7: Tstd_Tuple2_fcc24a67 = Tstd_Tuple2_fcc24a67::__nm_zero();
let mut t_8: Tstd_Tuple2_e24709cc = Tstd_Tuple2_e24709cc::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_13: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_14: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: Tstd_Tuple2_9ba059f0 = Tstd_Tuple2_9ba059f0::__nm_zero();
let mut t_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_19: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_24: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_28: Tstd_Map_acf448c6 = Tstd_Map_acf448c6::__nm_zero();
let mut t_29: Tstd_Set_4996b1f3 = Tstd_Set_4996b1f3::__nm_zero();
let mut t_30: Tstd_Tuple2_9ba059f0 = Tstd_Tuple2_9ba059f0::__nm_zero();
let mut r_31: Tstd_Tuple2_fcc24a67 = Tstd_Tuple2_fcc24a67::__nm_zero();
let mut x_32: Tstd_Tuple2_fcc24a67 = Tstd_Tuple2_fcc24a67::__nm_zero();
let mut t_33: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_34: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut t_35: Tstd_Tuple2_fcc24a67 = Tstd_Tuple2_fcc24a67::__nm_zero();
let mut t_36: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_37: u64 = 0u64;
let mut t_38: u64 = 0u64;
let mut t_40: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut x_43: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_44: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_45: u8 = 0u8;
let mut r_46: u8 = 0u8;
let mut t_47: Tstd_Tuple2_9ba059f0 = Tstd_Tuple2_9ba059f0::__nm_zero();
let mut t_48: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_49: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_61: Tstd_Map_acf448c6 = Tstd_Map_acf448c6::__nm_zero();
let mut t_62: Tstd_Set_4996b1f3 = Tstd_Set_4996b1f3::__nm_zero();
let mut t_63: Tstd_Tuple2_9ba059f0 = Tstd_Tuple2_9ba059f0::__nm_zero();
let mut r_64: Tstd_Tuple2_fcc24a67 = Tstd_Tuple2_fcc24a67::__nm_zero();
let mut x_65: Tstd_Tuple2_fcc24a67 = Tstd_Tuple2_fcc24a67::__nm_zero();
let mut t_66: Tstd_Tuple2_9ba059f0 = Tstd_Tuple2_9ba059f0::__nm_zero();
let mut t_67: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_68: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>>);
let mut t_69: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_70: Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_c93ae201| -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>);
let mut t_71: Tstd_Map_acf448c6 = Tstd_Map_acf448c6::__nm_zero();
let mut x_72: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut t_73: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_74: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>>);
let mut t_75: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_76: Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_c93ae201| -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>);
let mut t_77: Tstd_Map_acf448c6 = Tstd_Map_acf448c6::__nm_zero();
let mut t_78: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut x_79: Tstd_Map_acf448c6 = Tstd_Map_acf448c6::__nm_zero();
let mut t_80: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_81: Tstd_Set_4996b1f3 = Tstd_Set_4996b1f3::__nm_zero();
let mut t_82: Tstd_Tuple2_9ba059f0 = Tstd_Tuple2_9ba059f0::__nm_zero();
let mut v_83: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_84: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_85: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>>);
let mut t_86: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_87: Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_c93ae201| -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>);
let mut t_88: Tstd_Set_4996b1f3 = Tstd_Set_4996b1f3::__nm_zero();
let mut t_89: u8 = 0u8;
let mut t_90: u8 = 0u8;
let mut t_91: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_92: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_106: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_107: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>>);
let mut t_108: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_109: Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_c93ae201| -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>);
let mut t_110: Tstd_Set_4996b1f3 = Tstd_Set_4996b1f3::__nm_zero();
let mut t_111: Tstd_Set_4996b1f3 = Tstd_Set_4996b1f3::__nm_zero();
let mut t_112: Tstd_Tuple2_9ba059f0 = Tstd_Tuple2_9ba059f0::__nm_zero();
let mut t_113: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_114: Tstd_Set_4996b1f3 = Tstd_Set_4996b1f3::__nm_zero();
let mut t_115: Tstd_Tuple2_9ba059f0 = Tstd_Tuple2_9ba059f0::__nm_zero();
let mut r_116: Tstd_Tuple2_fcc24a67 = Tstd_Tuple2_fcc24a67::__nm_zero();
let mut r_117: Tstd_Tuple2_fcc24a67 = Tstd_Tuple2_fcc24a67::__nm_zero();
let mut r_118: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_19.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_7acb0ed7::C0 => {
r_118 = a1;
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
v_1 = __f0.clone();
t_2 = k_std_map_entries_eae4229a(v_1);
t_3 = k_std_map_empty_8ca60ae6();
t_4 = k_std_set_empty_09761b0d();
t_5 = Tstd_Tuple2_9ba059f0 { f_0: t_3, f_1: t_4 };
t_6 = Tstd_Tuple2_fcc24a67 { f_0: a1, f_1: t_5 };
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_2.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.products.problems");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_2[__nm_ix(t_9)].clone();
t_12 = t_8.f_0.clone();
t_13 = t_8.f_1.clone();
t_14 = t_13.f_0.clone();
t_15 = k_strata_types_ProductId_eq_ff61118b_u(t_12, t_14);
t_16 = ((t_15) ^ (1u8));
if (t_16) != 0 {
t_17 = t_7.f_1.clone();
t_18 = t_7.f_0.clone();
t_19 = t_8.f_0.clone();
t_20 = t_19.f_0.clone();
t_21 = __nm_cat(&*(Arc::<str>::from("product ")), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(": is stored under another id, ")));
t_23 = t_8.f_1.clone();
t_24 = t_23.f_0.clone();
t_25 = t_24.f_0.clone();
t_26 = __nm_cat(&*(t_22), &*(t_25));
t_27 = { let mut __t = t_18; let __v = t_26; __nm_push("strata.kernel.products.problems", &mut __t, __v); __t };
t_28 = t_17.f_0.clone();
t_29 = t_17.f_1.clone();
t_30 = Tstd_Tuple2_9ba059f0 { f_0: t_28, f_1: t_29 };
r_31 = Tstd_Tuple2_fcc24a67 { f_0: t_27, f_1: t_30 };
} else {
r_31 = t_7;
}
x_32 = r_31;
t_33 = t_8.f_1.clone();
t_34 = t_33.f_3.clone();
t_35 = x_32;
t_37 = 0u64;
t_38 = (t_34.len() as u64);
'l_L_39: loop {
__nm_tick("strata.kernel.products.problems");
if ((((t_37) >= (t_38)) as u8)) != 0 {
break 'l_L_39;
} else {
}
t_36 = t_34[__nm_ix(t_37)].clone();
t_40 = t_36.f_0.clone();
t_41 = k_strata_kernel_debug_types_EntityKind_f389e27d(t_40);
t_42 = t_36.f_1.clone();
x_43 = Tstd_Tuple2_c93ae201 { f_0: t_41, f_1: t_42 };
t_44 = k_strata_kernel_products_exists_61b212e0_u(a0.clone(), t_36.clone());
{ let __nm_s = t_44;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_46 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_45 = __f0.clone();
r_46 = ((v_45) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
if (r_46) != 0 {
t_47 = t_35.f_1.clone();
t_48 = t_35.f_0.clone();
t_49 = t_8.f_0.clone();
t_50 = t_49.f_0.clone();
t_51 = __nm_cat(&*(Arc::<str>::from("product ")), &*(t_50));
t_52 = __nm_cat(&*(t_51), &*(Arc::<str>::from(": owns the ")));
t_53 = t_36.f_0.clone();
t_54 = k_strata_kernel_debug_types_EntityKind_f389e27d(t_53);
t_55 = __nm_cat(&*(t_52), &*(t_54));
t_56 = __nm_cat(&*(t_55), &*(Arc::<str>::from(" ")));
t_57 = t_36.f_1.clone();
t_58 = __nm_cat(&*(t_56), &*(t_57));
t_59 = __nm_cat(&*(t_58), &*(Arc::<str>::from(", which does not exist")));
t_60 = { let mut __t = t_48; let __v = t_59; __nm_push("strata.kernel.products.problems", &mut __t, __v); __t };
t_61 = t_47.f_0.clone();
t_62 = t_47.f_1.clone();
t_63 = Tstd_Tuple2_9ba059f0 { f_0: t_61, f_1: t_62 };
r_64 = Tstd_Tuple2_fcc24a67 { f_0: t_60, f_1: t_63 };
} else {
r_64 = t_35;
}
x_65 = r_64;
t_66 = x_65.f_1.clone();
t_67 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_68 = k_std_Tuple2_cmp_9527f18c(t_67);
t_69 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_70 = (&*(t_68))(t_69);
t_71 = t_66.f_0.clone();
x_72 = k_std_map_get_ce899a96_u(t_70, t_71, x_43.clone());
t_73 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_74 = k_std_Tuple2_cmp_9527f18c(t_73);
t_75 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_76 = (&*(t_74))(t_75);
t_77 = t_66.f_0.clone();
t_78 = t_8.f_0.clone();
x_79 = k_std_map_insert_9b10113e_u(t_76, t_77, x_43.clone(), t_78);
{ let __nm_s = x_72;
match &*__nm_s.v {
__nm_Tstd_Option_3c059af0::C0 => {
t_80 = x_65.f_0.clone();
t_81 = t_66.f_1.clone();
t_82 = Tstd_Tuple2_9ba059f0 { f_0: x_79, f_1: t_81 };
r_117 = Tstd_Tuple2_fcc24a67 { f_0: t_80, f_1: t_82 };
}
__nm_Tstd_Option_3c059af0::C1(__f0) => {
v_83 = __f0.clone();
t_84 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_85 = k_std_Tuple2_cmp_9527f18c(t_84);
t_86 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_87 = (&*(t_85))(t_86);
t_88 = t_66.f_1.clone();
t_89 = k_std_set_has_4479a490_u(t_87, t_88, x_43.clone());
t_90 = ((t_89) ^ (1u8));
if (t_90) != 0 {
t_91 = x_65.f_0.clone();
t_92 = t_36.f_0.clone();
t_93 = k_strata_kernel_debug_types_EntityKind_f389e27d(t_92);
t_94 = k_std_str_lower_ascii_e68674d5(t_93);
t_95 = __nm_cat(&*(t_94), &*(Arc::<str>::from(" ")));
t_96 = t_36.f_1.clone();
t_97 = __nm_cat(&*(t_95), &*(t_96));
t_98 = __nm_cat(&*(t_97), &*(Arc::<str>::from(" is owned by both ")));
t_99 = v_83.f_0.clone();
t_100 = __nm_cat(&*(t_98), &*(t_99));
t_101 = __nm_cat(&*(t_100), &*(Arc::<str>::from(" and ")));
t_102 = t_8.f_0.clone();
t_103 = t_102.f_0.clone();
t_104 = __nm_cat(&*(t_101), &*(t_103));
t_105 = { let mut __t = t_91; let __v = t_104; __nm_push("strata.kernel.products.problems", &mut __t, __v); __t };
t_106 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_107 = k_std_Tuple2_cmp_9527f18c(t_106);
t_108 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_109 = (&*(t_107))(t_108);
t_110 = t_66.f_1.clone();
t_111 = k_std_set_insert_01dbc49e_u(t_109, t_110, x_43);
t_112 = Tstd_Tuple2_9ba059f0 { f_0: x_79, f_1: t_111 };
r_116 = Tstd_Tuple2_fcc24a67 { f_0: t_105, f_1: t_112 };
} else {
t_113 = x_65.f_0.clone();
t_114 = t_66.f_1.clone();
t_115 = Tstd_Tuple2_9ba059f0 { f_0: x_79, f_1: t_114 };
r_116 = Tstd_Tuple2_fcc24a67 { f_0: t_113, f_1: t_115 };
}
r_117 = r_116;
}
_ => {
__nm_trap();
}
}
}
t_35 = r_117;
t_37 = (t_37).wrapping_add(1u64);
}
t_7 = t_35;
t_9 = (t_9).wrapping_add(1u64);
}
r_118 = t_7.f_0.clone();
}
_ => {
__nm_trap();
}
}
}
return r_118;
}

pub fn k_strata_kernel_products_touched_d4ac2451(mut a0: Tstrata_types_SchemaChange) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_6: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_13: u8 = 0u8;
let mut t_14: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_18: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_21: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_22: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_26: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut v_28: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_29: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_30: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut v_32: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_33: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_34: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut v_36: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_37: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_38: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut v_40: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_41: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut v_43: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_44: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_45: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut v_47: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_48: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut v_50: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_51: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_52: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut v_54: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_55: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut v_57: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_58: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_59: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut v_61: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_62: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut v_64: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_65: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_66: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut v_68: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_69: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut v_71: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_72: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_73: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut v_75: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_76: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut v_78: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_79: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_80: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut v_82: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_83: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_86: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_87: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut v_89: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_90: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_91: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut v_93: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_94: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_95: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut v_97: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_98: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut v_100: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_101: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_102: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut v_104: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_105: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut v_107: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_108: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_109: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut v_111: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_112: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_113: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut v_115: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_116: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_117: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_118: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_119: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut v_121: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_122: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_123: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut v_125: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_126: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut v_128: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_129: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_130: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_131: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut r_133: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut v_134: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_135: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_136: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut v_138: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_139: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut v_141: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_142: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_143: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut v_145: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_146: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut v_148: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_149: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_150: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut v_152: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_153: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut v_155: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_156: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_157: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut v_159: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_160: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut v_162: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_163: u8 = 0u8;
let mut t_164: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut v_166: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_167: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut v_169: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_170: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_171: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut v_173: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_174: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut v_176: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_177: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_178: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut v_180: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_181: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut v_183: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_184: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut v_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_188: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_189: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_190: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_191: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_192: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut v_194: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_195: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut v_197: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_198: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut v_200: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_201: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_202: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_203: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_204: Arc<str> = Arc::<str>::from("");
let mut v_205: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_206: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_207: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_208: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_209: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut v_211: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_212: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_213: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_214: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_215: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_216: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_217: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut v_219: Arc<str> = Arc::<str>::from("");
let mut v_220: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_221: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut v_224: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_225: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_226: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut v_228: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_229: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut v_231: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_232: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_233: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_234: Arc<str> = Arc::<str>::from("");
let mut v_235: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_236: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_237: Arc<str> = Arc::<str>::from("");
let mut r_238: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_3 = v_0.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_2, t_3);
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
t_6 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_7 = v_4.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_6, t_7);
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
v_10 = __f2.clone();
v_11 = __f3.clone();
v_12 = __f4.clone();
v_13 = __f5.clone();
t_14 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_15 = v_8.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_14, t_15);
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
t_18 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_19 = v_16.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_18, t_19);
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
t_22 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_23 = v_20.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_22, t_23);
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
t_26 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_27 = v_24.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_26, t_27);
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_28 = __f0.clone();
t_29 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C1) };
t_30 = v_28.f_0.clone();
t_31 = t_30.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_29, t_31);
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
t_34 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C1) };
t_35 = v_32.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_34, t_35);
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_36 = __f0.clone();
t_37 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C3) };
t_38 = v_36.f_0.clone();
t_39 = t_38.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_37, t_39);
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_40 = __f0.clone();
t_41 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C3) };
t_42 = v_40.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_41, t_42);
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_43 = __f0.clone();
t_44 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C4) };
t_45 = v_43.f_0.clone();
t_46 = t_45.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_44, t_46);
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_47 = __f0.clone();
t_48 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C4) };
t_49 = v_47.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_48, t_49);
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_50 = __f0.clone();
t_51 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C5) };
t_52 = v_50.f_0.clone();
t_53 = t_52.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_51, t_53);
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_54 = __f0.clone();
t_55 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C5) };
t_56 = v_54.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_55, t_56);
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_57 = __f0.clone();
t_58 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C6) };
t_59 = v_57.f_0.clone();
t_60 = t_59.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_58, t_60);
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_61 = __f0.clone();
t_62 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C6) };
t_63 = v_61.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_62, t_63);
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_64 = __f0.clone();
t_65 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C15) };
t_66 = v_64.f_0.clone();
t_67 = t_66.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_65, t_67);
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_68 = __f0.clone();
t_69 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C15) };
t_70 = v_68.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_69, t_70);
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_71 = __f0.clone();
t_72 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C16) };
t_73 = v_71.f_0.clone();
t_74 = t_73.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_72, t_74);
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_75 = __f0.clone();
t_76 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C16) };
t_77 = v_75.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_76, t_77);
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_78 = __f0.clone();
t_79 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C17) };
t_80 = v_78.f_0.clone();
t_81 = t_80.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_79, t_81);
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_82 = __f0.clone();
t_83 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C17) };
t_84 = v_82.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_83, t_84);
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
t_87 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_88 = v_85.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_87, t_88);
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_89 = __f0.clone();
v_90 = __f1.clone();
t_91 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_92 = v_89.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_91, t_92);
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_93 = __f0.clone();
t_94 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C8) };
t_95 = v_93.f_0.clone();
t_96 = t_95.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_94, t_96);
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_97 = __f0.clone();
t_98 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C8) };
t_99 = v_97.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_98, t_99);
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_100 = __f0.clone();
t_101 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C2) };
t_102 = v_100.f_0.clone();
t_103 = t_102.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_101, t_103);
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_104 = __f0.clone();
t_105 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C2) };
t_106 = v_104.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_105, t_106);
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_107 = __f0.clone();
t_108 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C9) };
t_109 = v_107.f_0.clone();
t_110 = t_109.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_108, t_110);
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_111 = __f0.clone();
t_112 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C10) };
t_113 = v_111.f_0.clone();
t_114 = t_113.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_112, t_114);
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_115 = __f0.clone();
t_116 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C11) };
t_117 = v_115.f_0.clone();
t_118 = v_115.f_1.clone();
t_119 = v_115.f_6.clone();
t_120 = k_strata_kernel_products_ledger_limit_id_935b7f60_u(t_117, t_118, t_119);
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_116, t_120);
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_121 = __f0.clone();
{ let __nm_s = v_121;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerDefinitionRef::C0(__f0) => {
v_122 = __f0.clone();
t_123 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C9) };
t_124 = v_122.f_0.clone();
r_133 = k_strata_kernel_products_entity_14ddafbe_u(t_123, t_124);
}
__nm_Tstrata_types_LedgerDefinitionRef::C1(__f0) => {
v_125 = __f0.clone();
t_126 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C10) };
t_127 = v_125.f_0.clone();
r_133 = k_strata_kernel_products_entity_14ddafbe_u(t_126, t_127);
}
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
v_128 = __f0.clone();
v_129 = __f1.clone();
v_130 = __f2.clone();
t_131 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C11) };
t_132 = k_strata_kernel_products_ledger_limit_id_935b7f60_u(v_128, v_129, v_130);
r_133 = k_strata_kernel_products_entity_14ddafbe_u(t_131, t_132);
}
_ => {
__nm_trap();
}
}
}
r_238 = r_133;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
t_136 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_137 = v_134.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_136, t_137);
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_138 = __f0.clone();
t_139 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_140 = v_138.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_139, t_140);
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
t_143 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_144 = v_141.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_143, t_144);
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_145 = __f0.clone();
t_146 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_147 = v_145.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_146, t_147);
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_148 = __f0.clone();
v_149 = __f1.clone();
t_150 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_151 = v_148.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_150, t_151);
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_152 = __f0.clone();
t_153 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_154 = v_152.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_153, t_154);
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_155 = __f0.clone();
v_156 = __f1.clone();
t_157 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_158 = v_155.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_157, t_158);
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_159 = __f0.clone();
t_160 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_161 = v_159.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_160, t_161);
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_162 = __f0.clone();
v_163 = __f1.clone();
t_164 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_165 = v_162.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_164, t_165);
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_166 = __f0.clone();
t_167 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C1) };
t_168 = v_166.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_167, t_168);
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_169 = __f0.clone();
t_170 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C12) };
t_171 = v_169.f_0.clone();
t_172 = t_171.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_170, t_172);
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_173 = __f0.clone();
t_174 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C12) };
t_175 = v_173.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_174, t_175);
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_176 = __f0.clone();
t_177 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C13) };
t_178 = v_176.f_0.clone();
t_179 = t_178.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_177, t_179);
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_180 = __f0.clone();
t_181 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C13) };
t_182 = v_180.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_181, t_182);
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_183 = __f0.clone();
t_184 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C14) };
t_185 = v_183.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_184, t_185);
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_186 = __f0.clone();
t_187 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C14) };
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_187, v_186);
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_188 = __f0.clone();
r_238 = Arc::new(Vec::<Tstrata_types_EntityRef>::new());
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_189 = __f0.clone();
r_238 = Arc::new(Vec::<Tstrata_types_EntityRef>::new());
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_190 = __f0.clone();
v_191 = __f1.clone();
t_192 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_193 = v_190.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_192, t_193);
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_194 = __f0.clone();
t_195 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_196 = v_194.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_195, t_196);
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_197 = __f0.clone();
t_198 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_199 = v_197.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_198, t_199);
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_200 = __f0.clone();
v_201 = __f1.clone();
v_202 = __f2.clone();
t_203 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_204 = v_200.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_203, t_204);
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_205 = __f0.clone();
v_206 = __f1.clone();
v_207 = __f2.clone();
v_208 = __f3.clone();
t_209 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_210 = v_205.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_209, t_210);
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_211 = __f0.clone();
v_212 = __f1.clone();
v_213 = __f2.clone();
v_214 = __f3.clone();
v_215 = __f4.clone();
v_216 = __f5.clone();
t_217 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_218 = v_211.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_217, t_218);
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_219 = __f0.clone();
v_220 = __f1.clone();
t_221 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C18) };
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_221, v_219);
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_222 = __f0.clone();
t_223 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C18) };
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_223, v_222);
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_224 = __f0.clone();
t_225 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C19) };
t_226 = v_224.f_0.clone();
t_227 = t_226.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_225, t_227);
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_228 = __f0.clone();
t_229 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C19) };
t_230 = v_228.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_229, t_230);
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_231 = __f0.clone();
t_232 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C20) };
t_233 = v_231.f_0.clone();
t_234 = t_233.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_232, t_234);
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_235 = __f0.clone();
t_236 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C20) };
t_237 = v_235.f_0.clone();
r_238 = k_strata_kernel_products_entity_14ddafbe_u(t_236, t_237);
}
_ => {
__nm_trap();
}
}
}
return r_238;
}

