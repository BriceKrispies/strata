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
use nmkp_strata_kernel_types::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;
use nmkp_strata_types_3::*;

pub fn k_strata_kernel_search_MAX_SEARCHABLE_FIEL_83e32d6a(mut a0: u8) -> Big {
return Big::S(20i64);
}

pub fn k_strata_kernel_search_apply_95751212_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut x_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_8: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_17: u8 = 0u8;
let mut x_18: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_23: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_24: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut x_30: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut x_36: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_40: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut x_41: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_45: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_46: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut x_47: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_51: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut x_52: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_56: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut x_57: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_61: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut x_62: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_66: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut x_67: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_71: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_72: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_76: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut x_77: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_81: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut x_82: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_86: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut x_87: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_91: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut x_92: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_96: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut x_97: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_101: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut x_102: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_106: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut x_107: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_111: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut x_112: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_116: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut x_117: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_121: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_122: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut x_123: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_127: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_128: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut x_129: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_133: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut x_134: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_138: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut x_139: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_143: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut x_144: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_148: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut x_149: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_153: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut x_154: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_158: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut x_159: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_163: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut x_164: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_168: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut x_169: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_173: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_174: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut x_175: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_179: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_180: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_184: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_185: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut x_186: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_190: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_191: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_195: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_196: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_197: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_201: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_202: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_203: Arc<str> = Arc::<str>::from("");
let mut t_204: Arc<str> = Arc::<str>::from("");
let mut t_205: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_206: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_207: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_208: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut t_211: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_212: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_213: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_214: Arc<str> = Arc::<str>::from("");
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut t_216: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_217: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_218: u8 = 0u8;
let mut x_219: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_223: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut x_224: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut t_226: Arc<str> = Arc::<str>::from("");
let mut t_227: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_228: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut x_229: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut t_232: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_233: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut x_234: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_235: Arc<str> = Arc::<str>::from("");
let mut t_236: Arc<str> = Arc::<str>::from("");
let mut t_237: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_238: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut x_239: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Arc<str> = Arc::<str>::from("");
let mut t_242: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_243: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut x_244: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_245: Arc<str> = Arc::<str>::from("");
let mut t_246: Arc<str> = Arc::<str>::from("");
let mut t_247: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_248: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut x_249: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_250: Arc<str> = Arc::<str>::from("");
let mut t_251: Arc<str> = Arc::<str>::from("");
let mut t_252: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_253: Arc<str> = Arc::<str>::from("");
let mut x_254: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_258: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut x_259: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_260: Arc<str> = Arc::<str>::from("");
let mut t_261: Arc<str> = Arc::<str>::from("");
let mut t_262: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_263: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut x_264: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_265: Arc<str> = Arc::<str>::from("");
let mut t_266: Arc<str> = Arc::<str>::from("");
let mut t_267: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_268: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_269: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_270: Arc<str> = Arc::<str>::from("");
let mut t_271: Big = Big::default();
let mut t_272: Big = Big::default();
let mut t_273: u8 = 0u8;
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut t_275: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_276: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_277: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_278: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_281: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_282: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut x_283: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_284: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_285: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_286: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_287: Arc<str> = Arc::<str>::from("");
let mut t_288: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_289: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_290: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_291: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_292: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_293: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_294: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_295: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_296: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_297: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_298: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_299: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_300: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_301: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_302: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_303: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_304: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_305: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_306: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_307: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_308: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_309: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_310: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_311: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_312: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_313: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_314: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_315: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_316: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_317: Arc<str> = Arc::<str>::from("");
let mut t_318: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_319: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_320: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_321: Arc<str> = Arc::<str>::from("");
let mut t_322: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_323: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_324: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_325: Arc<str> = Arc::<str>::from("");
let mut t_326: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_327: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_328: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_329: Arc<str> = Arc::<str>::from("");
let mut t_330: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_331: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_332: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_333: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_334: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_335: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_336: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_337: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_338: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_339: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_340: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_341: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_342: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_343: Arc<str> = Arc::<str>::from("");
let mut t_344: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_345: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_346: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_347: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_348: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_349: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_350: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_351: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_352: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_353: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_354: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_355: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_356: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_357: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_358: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_359: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_360: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_361: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_362: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_363: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_364: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_365: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_366: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_367: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_368: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_369: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_370: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_371: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_372: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_373: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_374: Arc<str> = Arc::<str>::from("");
let mut t_375: Arc<str> = Arc::<str>::from("");
let mut t_376: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_377: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_378: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_379: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_380: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_381: Arc<str> = Arc::<str>::from("");
let mut t_382: Arc<str> = Arc::<str>::from("");
let mut t_383: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_384: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_385: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_386: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_387: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_388: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_389: Arc<str> = Arc::<str>::from("");
let mut t_390: Arc<str> = Arc::<str>::from("");
let mut t_391: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_392: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_393: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_394: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_395: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_396: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_397: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut x_398: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_399: Arc<str> = Arc::<str>::from("");
let mut t_400: Arc<str> = Arc::<str>::from("");
let mut t_401: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_402: Arc<str> = Arc::<str>::from("");
let mut v_403: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut x_404: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_405: Arc<str> = Arc::<str>::from("");
let mut t_406: Arc<str> = Arc::<str>::from("");
let mut t_407: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_408: Arc<str> = Arc::<str>::from("");
let mut x_409: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_410: Arc<str> = Arc::<str>::from("");
let mut t_411: Arc<str> = Arc::<str>::from("");
let mut t_412: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_413: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut x_414: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_415: Arc<str> = Arc::<str>::from("");
let mut t_416: Arc<str> = Arc::<str>::from("");
let mut t_417: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_418: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut x_419: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_420: Arc<str> = Arc::<str>::from("");
let mut t_421: Arc<str> = Arc::<str>::from("");
let mut t_422: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_423: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut x_424: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_425: Arc<str> = Arc::<str>::from("");
let mut t_426: Arc<str> = Arc::<str>::from("");
let mut t_427: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_428: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut x_429: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_430: Arc<str> = Arc::<str>::from("");
let mut t_431: Arc<str> = Arc::<str>::from("");
let mut t_432: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_433: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
x_2 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(v_0, v_1)) };
t_3 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_2);
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_5 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_4)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_5, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
x_8 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C1(v_6, v_7)) };
t_9 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_8);
t_10 = __nm_cat(&*(t_9), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_11 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_10)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_11, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
v_14 = __f2.clone();
v_15 = __f3.clone();
v_16 = __f4.clone();
v_17 = __f5.clone();
x_18 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C2(v_12, v_13, v_14, v_15, v_16, v_17)) };
t_19 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_18);
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_21 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_20)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_21, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
x_24 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C3(v_22, v_23)) };
t_25 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_24);
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_27 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_26)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_27, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
x_30 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C4(v_28, v_29)) };
t_31 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_30);
t_32 = __nm_cat(&*(t_31), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_33 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_32)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_33, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
x_36 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C5(v_34, v_35)) };
t_37 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_36);
t_38 = __nm_cat(&*(t_37), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_39 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_38)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_39, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_40 = __f0.clone();
x_41 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C6(v_40)) };
t_42 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_41);
t_43 = __nm_cat(&*(t_42), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_44 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_43)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_44, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
x_47 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C7(v_45, v_46)) };
t_48 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_47);
t_49 = __nm_cat(&*(t_48), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_49)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_50, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_51 = __f0.clone();
x_52 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(v_51)) };
t_53 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_52);
t_54 = __nm_cat(&*(t_53), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_55 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_54)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_55, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_56 = __f0.clone();
x_57 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C9(v_56)) };
t_58 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_57);
t_59 = __nm_cat(&*(t_58), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_60 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_59)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_60, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_61 = __f0.clone();
x_62 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C10(v_61)) };
t_63 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_62);
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_65 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_64)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_65, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_66 = __f0.clone();
x_67 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C11(v_66)) };
t_68 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_67);
t_69 = __nm_cat(&*(t_68), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_70 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_69)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_70, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_71 = __f0.clone();
x_72 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(v_71)) };
t_73 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_72);
t_74 = __nm_cat(&*(t_73), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_75 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_74)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_75, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_76 = __f0.clone();
x_77 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C13(v_76)) };
t_78 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_77);
t_79 = __nm_cat(&*(t_78), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_80 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_79)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_80, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_81 = __f0.clone();
x_82 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C14(v_81)) };
t_83 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_82);
t_84 = __nm_cat(&*(t_83), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_85 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_84)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_85, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_86 = __f0.clone();
x_87 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C15(v_86)) };
t_88 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_87);
t_89 = __nm_cat(&*(t_88), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_90 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_89)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_90, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_91 = __f0.clone();
x_92 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(v_91)) };
t_93 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_92);
t_94 = __nm_cat(&*(t_93), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_95 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_94)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_95, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_96 = __f0.clone();
x_97 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C17(v_96)) };
t_98 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_97);
t_99 = __nm_cat(&*(t_98), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_100 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_99)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_100, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_101 = __f0.clone();
x_102 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C18(v_101)) };
t_103 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_102);
t_104 = __nm_cat(&*(t_103), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_105 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_104)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_105, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_106 = __f0.clone();
x_107 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C19(v_106)) };
t_108 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_107);
t_109 = __nm_cat(&*(t_108), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_110 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_109)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_110, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_111 = __f0.clone();
x_112 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C20(v_111)) };
t_113 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_112);
t_114 = __nm_cat(&*(t_113), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_115 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_114)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_115, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_116 = __f0.clone();
x_117 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C21(v_116)) };
t_118 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_117);
t_119 = __nm_cat(&*(t_118), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_120 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_119)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_120, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_121 = __f0.clone();
v_122 = __f1.clone();
x_123 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C22(v_121, v_122)) };
t_124 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_123);
t_125 = __nm_cat(&*(t_124), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_126 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_125)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_126, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_127 = __f0.clone();
v_128 = __f1.clone();
x_129 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C23(v_127, v_128)) };
t_130 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_129);
t_131 = __nm_cat(&*(t_130), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_132 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_131)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_132, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_133 = __f0.clone();
x_134 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C24(v_133)) };
t_135 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_134);
t_136 = __nm_cat(&*(t_135), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_137 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_136)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_137, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_138 = __f0.clone();
x_139 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C25(v_138)) };
t_140 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_139);
t_141 = __nm_cat(&*(t_140), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_142 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_141)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_142, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_143 = __f0.clone();
x_144 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C26(v_143)) };
t_145 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_144);
t_146 = __nm_cat(&*(t_145), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_147 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_146)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_147, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_148 = __f0.clone();
x_149 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C27(v_148)) };
t_150 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_149);
t_151 = __nm_cat(&*(t_150), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_152 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_151)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_152, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_153 = __f0.clone();
x_154 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C28(v_153)) };
t_155 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_154);
t_156 = __nm_cat(&*(t_155), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_157 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_156)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_157, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_158 = __f0.clone();
x_159 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C29(v_158)) };
t_160 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_159);
t_161 = __nm_cat(&*(t_160), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_162 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_161)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_162, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_163 = __f0.clone();
x_164 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C30(v_163)) };
t_165 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_164);
t_166 = __nm_cat(&*(t_165), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_167 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_166)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_167, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_168 = __f0.clone();
x_169 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C31(v_168)) };
t_170 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_169);
t_171 = __nm_cat(&*(t_170), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_172 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_171)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_172, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_173 = __f0.clone();
v_174 = __f1.clone();
x_175 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C32(v_173, v_174)) };
t_176 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_175);
t_177 = __nm_cat(&*(t_176), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_178 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_177)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_178, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_179 = __f0.clone();
x_180 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C33(v_179)) };
t_181 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_180);
t_182 = __nm_cat(&*(t_181), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_183 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_182)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_183, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_184 = __f0.clone();
v_185 = __f1.clone();
x_186 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C34(v_184, v_185)) };
t_187 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_186);
t_188 = __nm_cat(&*(t_187), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_189 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_188)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_189, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_190 = __f0.clone();
x_191 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C35(v_190)) };
t_192 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_191);
t_193 = __nm_cat(&*(t_192), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_194 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_193)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_194, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_195 = __f0.clone();
v_196 = __f1.clone();
x_197 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C36(v_195, v_196)) };
t_198 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_197);
t_199 = __nm_cat(&*(t_198), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_200 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_199)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_200, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_201 = __f0.clone();
x_202 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C37(v_201)) };
t_203 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_202);
t_204 = __nm_cat(&*(t_203), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_205 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_204)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_205, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_206 = __f0.clone();
v_207 = __f1.clone();
x_208 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C38(v_206, v_207)) };
t_209 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_208);
t_210 = __nm_cat(&*(t_209), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_211 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_210)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_211, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_212 = __f0.clone();
x_213 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C39(v_212)) };
t_214 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_213);
t_215 = __nm_cat(&*(t_214), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_216 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_215)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_216, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_217 = __f0.clone();
v_218 = __f1.clone();
x_219 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C40(v_217, v_218)) };
t_220 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_219);
t_221 = __nm_cat(&*(t_220), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_222 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_221)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_222, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_223 = __f0.clone();
x_224 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C41(v_223)) };
t_225 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_224);
t_226 = __nm_cat(&*(t_225), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_227 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_226)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_227, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_228 = __f0.clone();
x_229 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C42(v_228)) };
t_230 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_229);
t_231 = __nm_cat(&*(t_230), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_232 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_231)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_232, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_233 = __f0.clone();
x_234 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C43(v_233)) };
t_235 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_234);
t_236 = __nm_cat(&*(t_235), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_237 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_236)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_237, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_238 = __f0.clone();
x_239 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C44(v_238)) };
t_240 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_239);
t_241 = __nm_cat(&*(t_240), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_242 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_241)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_242, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_243 = __f0.clone();
x_244 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C45(v_243)) };
t_245 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_244);
t_246 = __nm_cat(&*(t_245), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_247 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_246)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_247, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_248 = __f0.clone();
x_249 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C46(v_248)) };
t_250 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_249);
t_251 = __nm_cat(&*(t_250), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_252 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_251)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_252, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_253 = __f0.clone();
x_254 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C47(v_253)) };
t_255 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_254);
t_256 = __nm_cat(&*(t_255), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_257 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_256)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_257, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_258 = __f0.clone();
x_259 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_258)) };
t_260 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_259);
t_261 = __nm_cat(&*(t_260), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_262 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_261)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_262, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_263 = __f0.clone();
x_264 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C49(v_263)) };
t_265 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_264);
t_266 = __nm_cat(&*(t_265), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_267 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_266)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_267, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_268 = __f0.clone();
v_269 = __f1.clone();
x_270 = v_268.f_0.clone();
t_271 = __nm_bofu((((v_269.len() as u64)) as u128));
t_272 = Big::S(0i64);
t_273 = __nm_beq(t_271, t_272);
if (t_273) != 0 {
t_274 = __nm_cat(&*(x_270), &*(Arc::<str>::from(": a searchable declaration names a field; clear it to index none")));
t_275 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_274)) };
r_315 = Tstd_Tuple2_19b4253f { f_0: t_275, f_1: a0 };
} else {
t_276 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_277 = a0.f_1.clone();
x_278 = k_std_map_get_72d7be2b_u(t_276, t_277, v_268.clone());
{ let __nm_s = x_278;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_279 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(x_270));
t_280 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_279)) };
r_314 = Tstd_Tuple2_19b4253f { f_0: t_280, f_1: a0 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_281 = __f0.clone();
t_282 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C1(v_269)) };
x_283 = Tstrata_types_ObjectTypeDef { f_9: t_282, ..v_281 };
t_284 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_285 = a0.f_1.clone();
x_286 = k_std_map_insert_45005843_u(t_284, t_285, v_268, x_283);
t_287 = __nm_cat(&*(Arc::<str>::from("set searchable fields of ")), &*(x_270));
t_288 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_287)) };
t_289 = a0.f_0.clone();
t_290 = a0.f_2.clone();
t_291 = a0.f_3.clone();
t_292 = a0.f_4.clone();
t_293 = a0.f_5.clone();
t_294 = a0.f_6.clone();
t_295 = a0.f_7.clone();
t_296 = a0.f_8.clone();
t_297 = a0.f_9.clone();
t_298 = a0.f_10.clone();
t_299 = a0.f_11.clone();
t_300 = a0.f_12.clone();
t_301 = a0.f_13.clone();
t_302 = a0.f_14.clone();
t_303 = a0.f_15.clone();
t_304 = a0.f_16.clone();
t_305 = a0.f_17.clone();
t_306 = a0.f_18.clone();
t_307 = a0.f_19.clone();
t_308 = a0.f_20.clone();
t_309 = a0.f_21.clone();
t_310 = a0.f_22.clone();
t_311 = a0.f_23.clone();
t_312 = a0.f_24.clone();
t_313 = Tstrata_types_TenantSchema { f_0: t_289, f_1: x_286, f_2: t_290, f_3: t_291, f_4: t_292, f_5: t_293, f_6: t_294, f_7: t_295, f_8: t_296, f_9: t_297, f_10: t_298, f_11: t_299, f_12: t_300, f_13: t_301, f_14: t_302, f_15: t_303, f_16: t_304, f_17: t_305, f_18: t_306, f_19: t_307, f_20: t_308, f_21: t_309, f_22: t_310, f_23: t_311, f_24: t_312 };
r_314 = Tstd_Tuple2_19b4253f { f_0: t_288, f_1: t_313 };
}
_ => {
__nm_trap();
}
}
}
r_315 = r_314;
}
r_433 = r_315;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_316 = __f0.clone();
x_317 = v_316.f_0.clone();
t_318 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_319 = a0.f_1.clone();
x_320 = k_std_map_get_72d7be2b_u(t_318, t_319, v_316.clone());
{ let __nm_s = x_320;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_321 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(x_317));
t_322 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_321)) };
r_371 = Tstd_Tuple2_19b4253f { f_0: t_322, f_1: a0 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_323 = __f0.clone();
t_324 = v_323.f_9.clone();
{ let __nm_s = t_324;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
t_325 = __nm_cat(&*(x_317), &*(Arc::<str>::from(" declares no searchable fields")));
t_326 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_325)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_326, f_1: a0 };
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_327 = __f0.clone();
t_328 = v_323.f_0.clone();
t_329 = v_323.f_1.clone();
t_330 = v_323.f_2.clone();
t_331 = v_323.f_3.clone();
t_332 = v_323.f_4.clone();
t_333 = v_323.f_5.clone();
t_334 = v_323.f_6.clone();
t_335 = v_323.f_7.clone();
t_336 = v_323.f_8.clone();
t_337 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) };
t_338 = v_323.f_10.clone();
x_339 = Tstrata_types_ObjectTypeDef { f_0: t_328, f_1: t_329, f_2: t_330, f_3: t_331, f_4: t_332, f_5: t_333, f_6: t_334, f_7: t_335, f_8: t_336, f_9: t_337, f_10: t_338 };
t_340 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_341 = a0.f_1.clone();
x_342 = k_std_map_insert_45005843_u(t_340, t_341, v_316, x_339);
t_343 = __nm_cat(&*(Arc::<str>::from("clear searchable fields of ")), &*(x_317));
t_344 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_343)) };
t_345 = a0.f_0.clone();
t_346 = a0.f_2.clone();
t_347 = a0.f_3.clone();
t_348 = a0.f_4.clone();
t_349 = a0.f_5.clone();
t_350 = a0.f_6.clone();
t_351 = a0.f_7.clone();
t_352 = a0.f_8.clone();
t_353 = a0.f_9.clone();
t_354 = a0.f_10.clone();
t_355 = a0.f_11.clone();
t_356 = a0.f_12.clone();
t_357 = a0.f_13.clone();
t_358 = a0.f_14.clone();
t_359 = a0.f_15.clone();
t_360 = a0.f_16.clone();
t_361 = a0.f_17.clone();
t_362 = a0.f_18.clone();
t_363 = a0.f_19.clone();
t_364 = a0.f_20.clone();
t_365 = a0.f_21.clone();
t_366 = a0.f_22.clone();
t_367 = a0.f_23.clone();
t_368 = a0.f_24.clone();
t_369 = Tstrata_types_TenantSchema { f_0: t_345, f_1: x_342, f_2: t_346, f_3: t_347, f_4: t_348, f_5: t_349, f_6: t_350, f_7: t_351, f_8: t_352, f_9: t_353, f_10: t_354, f_11: t_355, f_12: t_356, f_13: t_357, f_14: t_358, f_15: t_359, f_16: t_360, f_17: t_361, f_18: t_362, f_19: t_363, f_20: t_364, f_21: t_365, f_22: t_366, f_23: t_367, f_24: t_368 };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_344, f_1: t_369 };
}
_ => {
__nm_trap();
}
}
}
r_371 = r_370;
}
_ => {
__nm_trap();
}
}
}
r_433 = r_371;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_372 = __f0.clone();
x_373 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C52(v_372)) };
t_374 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_373);
t_375 = __nm_cat(&*(t_374), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_376 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_375)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_376, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_377 = __f0.clone();
v_378 = __f1.clone();
v_379 = __f2.clone();
x_380 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C53(v_377, v_378, v_379)) };
t_381 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_380);
t_382 = __nm_cat(&*(t_381), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_383 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_382)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_383, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_384 = __f0.clone();
v_385 = __f1.clone();
v_386 = __f2.clone();
v_387 = __f3.clone();
x_388 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C54(v_384, v_385, v_386, v_387)) };
t_389 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_388);
t_390 = __nm_cat(&*(t_389), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_391 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_390)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_391, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_392 = __f0.clone();
v_393 = __f1.clone();
v_394 = __f2.clone();
v_395 = __f3.clone();
v_396 = __f4.clone();
v_397 = __f5.clone();
x_398 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C55(v_392, v_393, v_394, v_395, v_396, v_397)) };
t_399 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_398);
t_400 = __nm_cat(&*(t_399), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_401 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_400)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_401, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_402 = __f0.clone();
v_403 = __f1.clone();
x_404 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C56(v_402, v_403)) };
t_405 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_404);
t_406 = __nm_cat(&*(t_405), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_407 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_406)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_407, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_408 = __f0.clone();
x_409 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C57(v_408)) };
t_410 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_409);
t_411 = __nm_cat(&*(t_410), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_412 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_411)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_412, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_413 = __f0.clone();
x_414 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C58(v_413)) };
t_415 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_414);
t_416 = __nm_cat(&*(t_415), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_417 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_416)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_417, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_418 = __f0.clone();
x_419 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C59(v_418)) };
t_420 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_419);
t_421 = __nm_cat(&*(t_420), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_422 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_421)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_422, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_423 = __f0.clone();
x_424 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C60(v_423)) };
t_425 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_424);
t_426 = __nm_cat(&*(t_425), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_427 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_426)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_427, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_428 = __f0.clone();
x_429 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C61(v_428)) };
t_430 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_429);
t_431 = __nm_cat(&*(t_430), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_432 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_431)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_432, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_433;
}

pub fn k_strata_kernel_search_problems_833baaed_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_10: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut r_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Big = Big::default();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut r_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_30: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut t_31: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut t_32: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut x_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_38: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut x_39: u8 = 0u8;
let mut t_40: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut r_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_45: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_46: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_47: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_48: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut v_52: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_53: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut x_54: u8 = 0u8;
let mut t_55: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut x_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut r_62: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_63: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_64: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_65: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_66: u8 = 0u8;
let mut t_67: u8 = 0u8;
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut r_71: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_72: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_73: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_74: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_75: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_76: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_77: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut x_78: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut r_79: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_1.clone();
t_1 = k_std_map_values_0e7cc881(t_0);
t_2 = a1;
t_4 = 0u64;
t_5 = (t_1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.search.problems");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_1[__nm_ix(t_4)].clone();
t_7 = t_3.f_0.clone();
x_8 = t_7.f_0.clone();
t_9 = t_3.f_9.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_79 = t_2;
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_10 = __f0.clone();
x_11 = __nm_bofu((((v_10.len() as u64)) as u128));
t_12 = Big::S(0i64);
t_13 = __nm_beq(x_11.clone(), t_12);
if (t_13) != 0 {
t_14 = __nm_cat(&*(x_8.clone()), &*(Arc::<str>::from(": a searchable declaration names a field")));
r_15 = { let mut __t = t_2; let __v = t_14; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_15 = t_2;
}
x_16 = r_15;
t_17 = k_strata_kernel_search_MAX_SEARCHABLE_FIEL_83e32d6a(0u8);
t_18 = __nm_blt(t_17, x_11.clone());
if (t_18) != 0 {
t_19 = __nm_bdec(x_11);
t_20 = k_strata_kernel_search_MAX_SEARCHABLE_FIEL_83e32d6a(0u8);
t_21 = __nm_bdec(t_20);
t_22 = __nm_cat(&*(Arc::<str>::from(" searchable fields, more than the maximum of ")), &*(t_21));
t_23 = __nm_cat(&*(t_19), &*(t_22));
t_24 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_23));
t_25 = __nm_cat(&*(x_8.clone()), &*(t_24));
t_26 = __nm_cat(&*(Arc::<str>::from("limit: ")), &*(t_25));
r_27 = { let mut __t = x_16; let __v = t_26; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_27 = x_16;
}
x_28 = r_27;
t_29 = k_std_set_empty_2e508217();
t_30 = Tstd_Tuple2_bf336508 { f_0: t_29, f_1: x_28 };
t_31 = t_30;
t_33 = 0u64;
t_34 = (v_10.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.search.problems");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = v_10[__nm_ix(t_33)].clone();
x_36 = t_32.f_0.clone();
t_37 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_38 = t_31.f_0.clone();
x_39 = k_std_set_has_f402d93c_u(t_37, t_38, t_32.clone());
if (x_39) != 0 {
t_40 = t_31.f_1.clone();
t_41 = __nm_cat(&*(x_36.clone()), &*(Arc::<str>::from(" is named twice")));
t_42 = __nm_cat(&*(Arc::<str>::from(": searchable field ")), &*(t_41));
t_43 = __nm_cat(&*(x_8.clone()), &*(t_42));
r_44 = { let mut __t = t_40; let __v = t_43; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_44 = t_31.f_1.clone();
}
x_45 = r_44;
t_46 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_47 = t_3.f_2.clone();
x_48 = k_std_map_get_57f6cd71_u(t_46, t_47, t_32.clone());
{ let __nm_s = x_48;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_49 = __nm_cat(&*(x_36), &*(Arc::<str>::from(" is not a field")));
t_50 = __nm_cat(&*(Arc::<str>::from(": searchable field ")), &*(t_49));
t_51 = __nm_cat(&*(x_8.clone()), &*(t_50));
r_73 = { let mut __t = x_45; let __v = t_51; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_52 = __f0.clone();
t_53 = v_52.f_2.clone();
x_54 = k_strata_kernel_search_text_like_31815e69(t_53);
t_55 = v_52.f_2.clone();
x_56 = k_strata_kernel_types_FieldType_name_f8696b0f(t_55);
if (x_54) != 0 {
r_62 = x_45;
} else {
t_57 = __nm_cat(&*(x_56), &*(Arc::<str>::from(" is not text")));
t_58 = __nm_cat(&*(Arc::<str>::from(" of type ")), &*(t_57));
t_59 = __nm_cat(&*(x_36.clone()), &*(t_58));
t_60 = __nm_cat(&*(Arc::<str>::from(": searchable field ")), &*(t_59));
t_61 = __nm_cat(&*(x_8.clone()), &*(t_60));
r_62 = { let mut __t = x_45; let __v = t_61; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
}
x_63 = r_62;
t_64 = v_52.f_7.clone();
{ let __nm_s = t_64;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_72 = x_63;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_65 = __f0.clone();
t_66 = v_65.f_2.clone();
t_67 = ((t_66) ^ (1u8));
if (t_67) != 0 {
t_68 = __nm_cat(&*(x_36), &*(Arc::<str>::from(" is personal and its declaration is not searchable (D-6585)")));
t_69 = __nm_cat(&*(Arc::<str>::from(": searchable field ")), &*(t_68));
t_70 = __nm_cat(&*(x_8.clone()), &*(t_69));
r_71 = { let mut __t = x_63; let __v = t_70; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_71 = x_63;
}
r_72 = r_71;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_72;
}
_ => {
__nm_trap();
}
}
}
x_74 = r_73;
t_75 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_76 = t_31.f_0.clone();
t_77 = k_std_set_insert_7629e770_u(t_75, t_76, t_32);
t_31 = Tstd_Tuple2_bf336508 { f_0: t_77, f_1: x_74 };
t_33 = (t_33).wrapping_add(1u64);
}
x_78 = t_31;
r_79 = x_78.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
t_2 = r_79;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_search_text_like_31815e69(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_5: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_7: u64 = 0u64;
let mut v_8: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_9: u8 = 0u8;
let mut v_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_11: u64 = 0u64;
let mut v_12: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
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
v_0 = __f0.clone();
v_1 = __f1.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0.clone();
{ let __nm_s = v_2;
match &*__nm_s.v {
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
v_3 = __f0.clone();
v_4 = __f1.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_5 = __f0.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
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
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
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

