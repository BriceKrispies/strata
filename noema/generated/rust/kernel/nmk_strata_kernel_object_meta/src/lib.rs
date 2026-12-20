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
use nmk_strata_kernel_schema::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_object_meta_apply_d9188353_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_8: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_17: u8 = 0u8;
let mut t_18: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_23: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_24: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_30: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_36: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_40: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_41: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_45: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_46: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_47: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_51: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_52: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_56: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_57: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_61: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_62: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_66: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_67: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_71: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_72: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_76: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_77: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_81: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_82: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_86: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_87: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_91: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_92: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_96: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_97: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_101: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_102: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_106: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_107: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_111: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_112: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_116: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_117: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_121: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_122: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_123: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_127: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_128: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_129: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_133: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_134: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_138: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_139: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_143: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_144: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_148: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_149: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_153: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_154: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_158: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_159: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_163: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_164: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_168: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_169: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_173: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_174: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_175: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_176: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut t_179: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_180: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_183: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_184: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_185: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_186: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_187: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_188: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_189: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_190: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_191: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_192: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_195: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_196: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_197: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_198: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_199: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut t_202: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_203: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_204: Arc<str> = Arc::<str>::from("");
let mut t_205: Arc<str> = Arc::<str>::from("");
let mut t_206: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_207: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_210: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_211: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_212: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_213: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_214: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_215: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_216: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_217: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_218: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_219: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_220: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_223: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_224: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_225: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_226: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_227: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_231: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_234: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_235: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_236: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_237: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_238: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_239: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_240: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_241: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_242: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_243: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_244: Arc<str> = Arc::<str>::from("");
let mut t_245: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_246: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_247: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_248: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_249: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_250: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_251: Arc<str> = Arc::<str>::from("");
let mut t_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_254: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_258: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_259: Arc<str> = Arc::<str>::from("");
let mut t_260: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_261: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_262: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_263: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_264: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_265: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_266: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_267: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_268: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_269: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_270: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_271: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_272: Arc<str> = Arc::<str>::from("");
let mut t_273: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_274: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_275: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_276: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_277: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_278: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Arc<str> = Arc::<str>::from("");
let mut t_282: Arc<str> = Arc::<str>::from("");
let mut t_283: Arc<str> = Arc::<str>::from("");
let mut t_284: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_285: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_286: Arc<str> = Arc::<str>::from("");
let mut t_287: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_288: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_289: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_290: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_291: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_292: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_293: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_294: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_295: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_296: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_297: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_298: Arc<str> = Arc::<str>::from("");
let mut t_299: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_300: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_301: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_302: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_303: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_304: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_305: Arc<str> = Arc::<str>::from("");
let mut t_306: Arc<str> = Arc::<str>::from("");
let mut t_307: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_308: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_309: Arc<str> = Arc::<str>::from("");
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut t_311: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_312: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut t_314: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_315: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_316: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_317: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_318: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_319: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_320: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_321: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_322: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_323: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_324: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_325: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_326: Arc<str> = Arc::<str>::from("");
let mut t_327: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_328: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_329: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_330: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_331: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_332: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_333: Arc<str> = Arc::<str>::from("");
let mut t_334: Arc<str> = Arc::<str>::from("");
let mut t_335: Arc<str> = Arc::<str>::from("");
let mut t_336: Arc<str> = Arc::<str>::from("");
let mut t_337: Arc<str> = Arc::<str>::from("");
let mut t_338: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_339: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_340: Arc<str> = Arc::<str>::from("");
let mut t_341: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_342: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_343: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_344: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_345: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_346: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_347: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_348: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_349: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_350: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_351: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_352: Arc<str> = Arc::<str>::from("");
let mut t_353: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_354: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_355: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_356: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_357: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_358: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_359: Arc<str> = Arc::<str>::from("");
let mut t_360: Arc<str> = Arc::<str>::from("");
let mut t_361: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_362: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_363: Arc<str> = Arc::<str>::from("");
let mut t_364: Arc<str> = Arc::<str>::from("");
let mut t_365: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_366: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_367: Arc<str> = Arc::<str>::from("");
let mut t_368: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_369: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_370: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_371: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_372: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_373: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_374: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_375: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_376: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_377: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_378: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_379: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_380: Arc<str> = Arc::<str>::from("");
let mut t_381: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_382: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_383: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_384: u8 = 0u8;
let mut t_385: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_386: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_387: u8 = 0u8;
let mut t_388: Arc<str> = Arc::<str>::from("");
let mut t_389: Arc<str> = Arc::<str>::from("");
let mut t_390: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_391: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_392: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_393: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_394: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_395: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_396: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_397: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_398: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_399: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_400: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_401: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_402: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_403: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_404: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_405: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_406: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_407: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_408: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_409: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_410: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_411: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_412: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_413: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_414: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_415: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_416: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_417: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_418: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_419: Arc<str> = Arc::<str>::from("");
let mut t_420: Arc<str> = Arc::<str>::from("");
let mut t_421: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_422: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_423: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_424: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_425: u8 = 0u8;
let mut t_426: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_427: u8 = 0u8;
let mut x_428: u8 = 0u8;
let mut t_429: Arc<str> = Arc::<str>::from("");
let mut t_430: Arc<str> = Arc::<str>::from("");
let mut t_431: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_432: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_433: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_434: u8 = 0u8;
let mut t_435: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_436: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut x_437: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_438: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_439: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_440: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_441: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_442: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_443: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_444: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_445: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_446: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_447: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_448: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_449: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_450: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_451: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_452: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_453: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_454: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_455: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_456: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_457: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_458: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_459: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_460: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_461: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut x_462: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_463: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut x_464: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_465: Arc<str> = Arc::<str>::from("");
let mut t_466: Arc<str> = Arc::<str>::from("");
let mut t_467: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_468: Arc<str> = Arc::<str>::from("");
let mut t_469: Arc<str> = Arc::<str>::from("");
let mut t_470: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_471: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_472: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_473: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_474: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_475: Arc<str> = Arc::<str>::from("");
let mut t_476: Arc<str> = Arc::<str>::from("");
let mut t_477: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_478: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_479: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_480: Arc<str> = Arc::<str>::from("");
let mut t_481: Arc<str> = Arc::<str>::from("");
let mut t_482: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_483: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_484: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_485: Arc<str> = Arc::<str>::from("");
let mut t_486: Arc<str> = Arc::<str>::from("");
let mut t_487: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_488: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_489: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_490: Arc<str> = Arc::<str>::from("");
let mut t_491: Arc<str> = Arc::<str>::from("");
let mut t_492: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_493: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_494: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_495: Arc<str> = Arc::<str>::from("");
let mut t_496: Arc<str> = Arc::<str>::from("");
let mut t_497: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_498: Arc<str> = Arc::<str>::from("");
let mut t_499: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_500: Arc<str> = Arc::<str>::from("");
let mut t_501: Arc<str> = Arc::<str>::from("");
let mut t_502: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_503: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_504: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_505: Arc<str> = Arc::<str>::from("");
let mut t_506: Arc<str> = Arc::<str>::from("");
let mut t_507: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_508: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_509: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_510: Arc<str> = Arc::<str>::from("");
let mut t_511: Arc<str> = Arc::<str>::from("");
let mut t_512: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_513: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_514: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_515: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_516: Arc<str> = Arc::<str>::from("");
let mut t_517: Arc<str> = Arc::<str>::from("");
let mut t_518: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_519: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_520: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_521: Arc<str> = Arc::<str>::from("");
let mut t_522: Arc<str> = Arc::<str>::from("");
let mut t_523: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_524: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_525: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_526: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_527: Arc<str> = Arc::<str>::from("");
let mut t_528: Arc<str> = Arc::<str>::from("");
let mut t_529: Arc<str> = Arc::<str>::from("");
let mut t_530: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_531: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_532: Arc<str> = Arc::<str>::from("");
let mut t_533: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_534: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_535: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_536: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_537: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_538: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_539: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_540: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_541: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_542: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_543: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_544: Arc<str> = Arc::<str>::from("");
let mut t_545: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_546: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_547: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_548: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_549: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_550: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_551: Arc<str> = Arc::<str>::from("");
let mut t_552: Arc<str> = Arc::<str>::from("");
let mut t_553: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_554: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_555: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_556: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_557: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_558: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_559: Arc<str> = Arc::<str>::from("");
let mut t_560: Arc<str> = Arc::<str>::from("");
let mut t_561: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_562: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_563: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_564: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_565: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_566: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_567: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_568: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_569: Arc<str> = Arc::<str>::from("");
let mut t_570: Arc<str> = Arc::<str>::from("");
let mut t_571: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_572: Arc<str> = Arc::<str>::from("");
let mut v_573: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_574: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_575: Arc<str> = Arc::<str>::from("");
let mut t_576: Arc<str> = Arc::<str>::from("");
let mut t_577: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_578: Arc<str> = Arc::<str>::from("");
let mut t_579: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_580: Arc<str> = Arc::<str>::from("");
let mut t_581: Arc<str> = Arc::<str>::from("");
let mut t_582: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_583: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_584: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_585: Arc<str> = Arc::<str>::from("");
let mut t_586: Arc<str> = Arc::<str>::from("");
let mut t_587: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_588: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_589: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_590: Arc<str> = Arc::<str>::from("");
let mut t_591: Arc<str> = Arc::<str>::from("");
let mut t_592: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_593: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_594: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_595: Arc<str> = Arc::<str>::from("");
let mut t_596: Arc<str> = Arc::<str>::from("");
let mut t_597: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_598: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_599: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_600: Arc<str> = Arc::<str>::from("");
let mut t_601: Arc<str> = Arc::<str>::from("");
let mut t_602: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_603: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(v_0, v_1)) };
t_3 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_2);
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_5 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_4)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_5, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
t_8 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C1(v_6, v_7)) };
t_9 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_8);
t_10 = __nm_cat(&*(t_9), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_11 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_10)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_11, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
v_14 = __f2.clone();
v_15 = __f3.clone();
v_16 = __f4.clone();
v_17 = __f5.clone();
t_18 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C2(v_12, v_13, v_14, v_15, v_16, v_17)) };
t_19 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_18);
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_21 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_20)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_21, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
t_24 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C3(v_22, v_23)) };
t_25 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_24);
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_27 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_26)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_27, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
t_30 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C4(v_28, v_29)) };
t_31 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_30);
t_32 = __nm_cat(&*(t_31), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_33 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_32)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_33, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
t_36 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C5(v_34, v_35)) };
t_37 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_36);
t_38 = __nm_cat(&*(t_37), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_39 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_38)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_39, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_40 = __f0.clone();
t_41 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C6(v_40)) };
t_42 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_41);
t_43 = __nm_cat(&*(t_42), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_44 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_43)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_44, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
t_47 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C7(v_45, v_46)) };
t_48 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_47);
t_49 = __nm_cat(&*(t_48), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_49)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_50, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_51 = __f0.clone();
t_52 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(v_51)) };
t_53 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_52);
t_54 = __nm_cat(&*(t_53), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_55 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_54)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_55, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_56 = __f0.clone();
t_57 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C9(v_56)) };
t_58 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_57);
t_59 = __nm_cat(&*(t_58), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_60 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_59)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_60, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_61 = __f0.clone();
t_62 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C10(v_61)) };
t_63 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_62);
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_65 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_64)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_65, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_66 = __f0.clone();
t_67 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C11(v_66)) };
t_68 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_67);
t_69 = __nm_cat(&*(t_68), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_70 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_69)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_70, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_71 = __f0.clone();
t_72 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(v_71)) };
t_73 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_72);
t_74 = __nm_cat(&*(t_73), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_75 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_74)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_75, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_76 = __f0.clone();
t_77 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C13(v_76)) };
t_78 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_77);
t_79 = __nm_cat(&*(t_78), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_80 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_79)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_80, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_81 = __f0.clone();
t_82 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C14(v_81)) };
t_83 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_82);
t_84 = __nm_cat(&*(t_83), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_85 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_84)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_85, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_86 = __f0.clone();
t_87 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C15(v_86)) };
t_88 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_87);
t_89 = __nm_cat(&*(t_88), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_90 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_89)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_90, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_91 = __f0.clone();
t_92 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(v_91)) };
t_93 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_92);
t_94 = __nm_cat(&*(t_93), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_95 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_94)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_95, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_96 = __f0.clone();
t_97 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C17(v_96)) };
t_98 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_97);
t_99 = __nm_cat(&*(t_98), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_100 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_99)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_100, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_101 = __f0.clone();
t_102 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C18(v_101)) };
t_103 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_102);
t_104 = __nm_cat(&*(t_103), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_105 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_104)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_105, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_106 = __f0.clone();
t_107 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C19(v_106)) };
t_108 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_107);
t_109 = __nm_cat(&*(t_108), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_110 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_109)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_110, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_111 = __f0.clone();
t_112 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C20(v_111)) };
t_113 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_112);
t_114 = __nm_cat(&*(t_113), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_115 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_114)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_115, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_116 = __f0.clone();
t_117 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C21(v_116)) };
t_118 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_117);
t_119 = __nm_cat(&*(t_118), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_120 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_119)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_120, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_121 = __f0.clone();
v_122 = __f1.clone();
t_123 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C22(v_121, v_122)) };
t_124 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_123);
t_125 = __nm_cat(&*(t_124), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_126 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_125)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_126, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_127 = __f0.clone();
v_128 = __f1.clone();
t_129 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C23(v_127, v_128)) };
t_130 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_129);
t_131 = __nm_cat(&*(t_130), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_132 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_131)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_132, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_133 = __f0.clone();
t_134 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C24(v_133)) };
t_135 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_134);
t_136 = __nm_cat(&*(t_135), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_137 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_136)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_137, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_138 = __f0.clone();
t_139 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C25(v_138)) };
t_140 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_139);
t_141 = __nm_cat(&*(t_140), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_142 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_141)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_142, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_143 = __f0.clone();
t_144 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C26(v_143)) };
t_145 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_144);
t_146 = __nm_cat(&*(t_145), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_147 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_146)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_147, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_148 = __f0.clone();
t_149 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C27(v_148)) };
t_150 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_149);
t_151 = __nm_cat(&*(t_150), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_152 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_151)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_152, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_153 = __f0.clone();
t_154 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C28(v_153)) };
t_155 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_154);
t_156 = __nm_cat(&*(t_155), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_157 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_156)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_157, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_158 = __f0.clone();
t_159 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C29(v_158)) };
t_160 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_159);
t_161 = __nm_cat(&*(t_160), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_162 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_161)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_162, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_163 = __f0.clone();
t_164 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C30(v_163)) };
t_165 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_164);
t_166 = __nm_cat(&*(t_165), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_167 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_166)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_167, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_168 = __f0.clone();
t_169 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C31(v_168)) };
t_170 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_169);
t_171 = __nm_cat(&*(t_170), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_172 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_171)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_172, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_173 = __f0.clone();
v_174 = __f1.clone();
t_175 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_173.clone());
{ let __nm_s = t_175;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_176 = __f0.clone();
t_177 = v_173.f_0.clone();
t_178 = __nm_cat(&*(Arc::<str>::from("set retention of ")), &*(t_177));
t_179 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_178)) };
t_180 = v_176.f_0.clone();
t_181 = v_176.f_1.clone();
t_182 = v_176.f_2.clone();
t_183 = v_176.f_3.clone();
t_184 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C1(v_174)) };
t_185 = v_176.f_5.clone();
t_186 = v_176.f_6.clone();
t_187 = v_176.f_7.clone();
t_188 = v_176.f_8.clone();
t_189 = v_176.f_9.clone();
t_190 = v_176.f_10.clone();
t_191 = Tstrata_types_ObjectTypeDef { f_0: t_180, f_1: t_181, f_2: t_182, f_3: t_183, f_4: t_184, f_5: t_185, f_6: t_186, f_7: t_187, f_8: t_188, f_9: t_189, f_10: t_190 };
t_192 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_173, t_191);
r_195 = Tstd_Tuple2_19b4253f { f_0: t_179, f_1: t_192 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_193 = __f0.clone();
t_194 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_193)) };
r_195 = Tstd_Tuple2_19b4253f { f_0: t_194, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_195;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_196 = __f0.clone();
t_197 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_196.clone());
{ let __nm_s = t_197;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_198 = __f0.clone();
t_199 = v_198.f_4.clone();
{ let __nm_s = t_199;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
t_200 = v_196.f_0.clone();
t_201 = __nm_cat(&*(t_200), &*(Arc::<str>::from(" declares no retention")));
t_202 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_201)) };
r_220 = Tstd_Tuple2_19b4253f { f_0: t_202, f_1: a0 };
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_203 = __f0.clone();
t_204 = v_196.f_0.clone();
t_205 = __nm_cat(&*(Arc::<str>::from("clear retention of ")), &*(t_204));
t_206 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_205)) };
t_207 = v_198.f_0.clone();
t_208 = v_198.f_1.clone();
t_209 = v_198.f_2.clone();
t_210 = v_198.f_3.clone();
t_211 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) };
t_212 = v_198.f_5.clone();
t_213 = v_198.f_6.clone();
t_214 = v_198.f_7.clone();
t_215 = v_198.f_8.clone();
t_216 = v_198.f_9.clone();
t_217 = v_198.f_10.clone();
t_218 = Tstrata_types_ObjectTypeDef { f_0: t_207, f_1: t_208, f_2: t_209, f_3: t_210, f_4: t_211, f_5: t_212, f_6: t_213, f_7: t_214, f_8: t_215, f_9: t_216, f_10: t_217 };
t_219 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_196, t_218);
r_220 = Tstd_Tuple2_19b4253f { f_0: t_206, f_1: t_219 };
}
_ => {
__nm_trap();
}
}
}
r_223 = r_220;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_221 = __f0.clone();
t_222 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_221)) };
r_223 = Tstd_Tuple2_19b4253f { f_0: t_222, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_223;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_224 = __f0.clone();
v_225 = __f1.clone();
t_226 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_224.clone());
{ let __nm_s = t_226;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_227 = __f0.clone();
t_228 = v_224.f_0.clone();
t_229 = __nm_cat(&*(Arc::<str>::from("set publication of ")), &*(t_228));
t_230 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_229)) };
t_231 = v_227.f_0.clone();
t_232 = v_227.f_1.clone();
t_233 = v_227.f_2.clone();
t_234 = v_227.f_3.clone();
t_235 = v_227.f_4.clone();
t_236 = Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C1(v_225)) };
t_237 = v_227.f_6.clone();
t_238 = v_227.f_7.clone();
t_239 = v_227.f_8.clone();
t_240 = v_227.f_9.clone();
t_241 = v_227.f_10.clone();
t_242 = Tstrata_types_ObjectTypeDef { f_0: t_231, f_1: t_232, f_2: t_233, f_3: t_234, f_4: t_235, f_5: t_236, f_6: t_237, f_7: t_238, f_8: t_239, f_9: t_240, f_10: t_241 };
t_243 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_224, t_242);
r_246 = Tstd_Tuple2_19b4253f { f_0: t_230, f_1: t_243 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_244 = __f0.clone();
t_245 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_244)) };
r_246 = Tstd_Tuple2_19b4253f { f_0: t_245, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_246;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_247 = __f0.clone();
t_248 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_247.clone());
{ let __nm_s = t_248;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_249 = __f0.clone();
t_250 = v_249.f_5.clone();
{ let __nm_s = t_250;
match &*__nm_s.v {
__nm_Tstd_Option_e79a6ca2::C0 => {
t_251 = v_247.f_0.clone();
t_252 = __nm_cat(&*(t_251), &*(Arc::<str>::from(" declares no publication")));
t_253 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_252)) };
r_271 = Tstd_Tuple2_19b4253f { f_0: t_253, f_1: a0 };
}
__nm_Tstd_Option_e79a6ca2::C1(__f0) => {
v_254 = __f0.clone();
t_255 = v_247.f_0.clone();
t_256 = __nm_cat(&*(Arc::<str>::from("clear publication of ")), &*(t_255));
t_257 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_256)) };
t_258 = v_249.f_0.clone();
t_259 = v_249.f_1.clone();
t_260 = v_249.f_2.clone();
t_261 = v_249.f_3.clone();
t_262 = v_249.f_4.clone();
t_263 = Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) };
t_264 = v_249.f_6.clone();
t_265 = v_249.f_7.clone();
t_266 = v_249.f_8.clone();
t_267 = v_249.f_9.clone();
t_268 = v_249.f_10.clone();
t_269 = Tstrata_types_ObjectTypeDef { f_0: t_258, f_1: t_259, f_2: t_260, f_3: t_261, f_4: t_262, f_5: t_263, f_6: t_264, f_7: t_265, f_8: t_266, f_9: t_267, f_10: t_268 };
t_270 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_247, t_269);
r_271 = Tstd_Tuple2_19b4253f { f_0: t_257, f_1: t_270 };
}
_ => {
__nm_trap();
}
}
}
r_274 = r_271;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_272 = __f0.clone();
t_273 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_272)) };
r_274 = Tstd_Tuple2_19b4253f { f_0: t_273, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_274;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_275 = __f0.clone();
v_276 = __f1.clone();
t_277 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_275.clone());
{ let __nm_s = t_277;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_278 = __f0.clone();
t_279 = v_275.f_0.clone();
t_280 = __nm_cat(&*(Arc::<str>::from("set language field of ")), &*(t_279));
t_281 = __nm_cat(&*(t_280), &*(Arc::<str>::from(" to ")));
t_282 = v_276.f_0.clone();
t_283 = __nm_cat(&*(t_281), &*(t_282));
t_284 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_283)) };
t_285 = v_278.f_0.clone();
t_286 = v_278.f_1.clone();
t_287 = v_278.f_2.clone();
t_288 = v_278.f_3.clone();
t_289 = v_278.f_4.clone();
t_290 = v_278.f_5.clone();
t_291 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_276)) };
t_292 = v_278.f_7.clone();
t_293 = v_278.f_8.clone();
t_294 = v_278.f_9.clone();
t_295 = v_278.f_10.clone();
t_296 = Tstrata_types_ObjectTypeDef { f_0: t_285, f_1: t_286, f_2: t_287, f_3: t_288, f_4: t_289, f_5: t_290, f_6: t_291, f_7: t_292, f_8: t_293, f_9: t_294, f_10: t_295 };
t_297 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_275, t_296);
r_300 = Tstd_Tuple2_19b4253f { f_0: t_284, f_1: t_297 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_298 = __f0.clone();
t_299 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_298)) };
r_300 = Tstd_Tuple2_19b4253f { f_0: t_299, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_300;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_301 = __f0.clone();
t_302 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_301.clone());
{ let __nm_s = t_302;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_303 = __f0.clone();
t_304 = v_303.f_6.clone();
{ let __nm_s = t_304;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_305 = v_301.f_0.clone();
t_306 = __nm_cat(&*(t_305), &*(Arc::<str>::from(" declares no language field")));
t_307 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_306)) };
r_325 = Tstd_Tuple2_19b4253f { f_0: t_307, f_1: a0 };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_308 = __f0.clone();
t_309 = v_301.f_0.clone();
t_310 = __nm_cat(&*(Arc::<str>::from("clear language field of ")), &*(t_309));
t_311 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_310)) };
t_312 = v_303.f_0.clone();
t_313 = v_303.f_1.clone();
t_314 = v_303.f_2.clone();
t_315 = v_303.f_3.clone();
t_316 = v_303.f_4.clone();
t_317 = v_303.f_5.clone();
t_318 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
t_319 = v_303.f_7.clone();
t_320 = v_303.f_8.clone();
t_321 = v_303.f_9.clone();
t_322 = v_303.f_10.clone();
t_323 = Tstrata_types_ObjectTypeDef { f_0: t_312, f_1: t_313, f_2: t_314, f_3: t_315, f_4: t_316, f_5: t_317, f_6: t_318, f_7: t_319, f_8: t_320, f_9: t_321, f_10: t_322 };
t_324 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_301, t_323);
r_325 = Tstd_Tuple2_19b4253f { f_0: t_311, f_1: t_324 };
}
_ => {
__nm_trap();
}
}
}
r_328 = r_325;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_326 = __f0.clone();
t_327 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_326)) };
r_328 = Tstd_Tuple2_19b4253f { f_0: t_327, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_328;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_329 = __f0.clone();
v_330 = __f1.clone();
t_331 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_329.clone());
{ let __nm_s = t_331;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_332 = __f0.clone();
t_333 = v_329.f_0.clone();
t_334 = __nm_cat(&*(Arc::<str>::from("set translation group of ")), &*(t_333));
t_335 = __nm_cat(&*(t_334), &*(Arc::<str>::from(" to ")));
t_336 = v_330.f_0.clone();
t_337 = __nm_cat(&*(t_335), &*(t_336));
t_338 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_337)) };
t_339 = v_332.f_0.clone();
t_340 = v_332.f_1.clone();
t_341 = v_332.f_2.clone();
t_342 = v_332.f_3.clone();
t_343 = v_332.f_4.clone();
t_344 = v_332.f_5.clone();
t_345 = v_332.f_6.clone();
t_346 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_330)) };
t_347 = v_332.f_8.clone();
t_348 = v_332.f_9.clone();
t_349 = v_332.f_10.clone();
t_350 = Tstrata_types_ObjectTypeDef { f_0: t_339, f_1: t_340, f_2: t_341, f_3: t_342, f_4: t_343, f_5: t_344, f_6: t_345, f_7: t_346, f_8: t_347, f_9: t_348, f_10: t_349 };
t_351 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_329, t_350);
r_354 = Tstd_Tuple2_19b4253f { f_0: t_338, f_1: t_351 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_352 = __f0.clone();
t_353 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_352)) };
r_354 = Tstd_Tuple2_19b4253f { f_0: t_353, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_354;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_355 = __f0.clone();
t_356 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_355.clone());
{ let __nm_s = t_356;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_357 = __f0.clone();
t_358 = v_357.f_7.clone();
{ let __nm_s = t_358;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_359 = v_355.f_0.clone();
t_360 = __nm_cat(&*(t_359), &*(Arc::<str>::from(" declares no translation group")));
t_361 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_360)) };
r_379 = Tstd_Tuple2_19b4253f { f_0: t_361, f_1: a0 };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_362 = __f0.clone();
t_363 = v_355.f_0.clone();
t_364 = __nm_cat(&*(Arc::<str>::from("clear translation group of ")), &*(t_363));
t_365 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_364)) };
t_366 = v_357.f_0.clone();
t_367 = v_357.f_1.clone();
t_368 = v_357.f_2.clone();
t_369 = v_357.f_3.clone();
t_370 = v_357.f_4.clone();
t_371 = v_357.f_5.clone();
t_372 = v_357.f_6.clone();
t_373 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
t_374 = v_357.f_8.clone();
t_375 = v_357.f_9.clone();
t_376 = v_357.f_10.clone();
t_377 = Tstrata_types_ObjectTypeDef { f_0: t_366, f_1: t_367, f_2: t_368, f_3: t_369, f_4: t_370, f_5: t_371, f_6: t_372, f_7: t_373, f_8: t_374, f_9: t_375, f_10: t_376 };
t_378 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_355, t_377);
r_379 = Tstd_Tuple2_19b4253f { f_0: t_365, f_1: t_378 };
}
_ => {
__nm_trap();
}
}
}
r_382 = r_379;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_380 = __f0.clone();
t_381 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_380)) };
r_382 = Tstd_Tuple2_19b4253f { f_0: t_381, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_382;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_383 = __f0.clone();
v_384 = __f1.clone();
t_385 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_386 = a0.f_1.clone();
t_387 = k_std_map_has_603daa88_u(t_385, t_386, v_383.clone());
if (t_387) != 0 {
t_388 = v_383.f_0.clone();
t_389 = __nm_cat(&*(Arc::<str>::from("remove object ")), &*(t_388));
t_390 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_389)) };
t_391 = a0.f_0.clone();
t_392 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_393 = a0.f_1.clone();
t_394 = k_std_map_remove_2d915d96_u(t_392, t_393, v_383);
t_395 = a0.f_2.clone();
t_396 = a0.f_3.clone();
t_397 = a0.f_4.clone();
t_398 = a0.f_5.clone();
t_399 = a0.f_6.clone();
t_400 = a0.f_7.clone();
t_401 = a0.f_8.clone();
t_402 = a0.f_9.clone();
t_403 = a0.f_10.clone();
t_404 = a0.f_11.clone();
t_405 = a0.f_12.clone();
t_406 = a0.f_13.clone();
t_407 = a0.f_14.clone();
t_408 = a0.f_15.clone();
t_409 = a0.f_16.clone();
t_410 = a0.f_17.clone();
t_411 = a0.f_18.clone();
t_412 = a0.f_19.clone();
t_413 = a0.f_20.clone();
t_414 = a0.f_21.clone();
t_415 = a0.f_22.clone();
t_416 = a0.f_23.clone();
t_417 = a0.f_24.clone();
t_418 = Tstrata_types_TenantSchema { f_0: t_391, f_1: t_394, f_2: t_395, f_3: t_396, f_4: t_397, f_5: t_398, f_6: t_399, f_7: t_400, f_8: t_401, f_9: t_402, f_10: t_403, f_11: t_404, f_12: t_405, f_13: t_406, f_14: t_407, f_15: t_408, f_16: t_409, f_17: t_410, f_18: t_411, f_19: t_412, f_20: t_413, f_21: t_414, f_22: t_415, f_23: t_416, f_24: t_417 };
r_422 = Tstd_Tuple2_19b4253f { f_0: t_390, f_1: t_418 };
} else {
t_419 = v_383.f_0.clone();
t_420 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_419));
t_421 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_420)) };
r_422 = Tstd_Tuple2_19b4253f { f_0: t_421, f_1: a0 };
}
r_603 = r_422;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_423 = __f0.clone();
t_424 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_425 = k_strata_types_RoleId_eq_72a603d0_u(v_423.clone(), t_424);
t_426 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_427 = k_strata_types_RoleId_eq_72a603d0_u(v_423.clone(), t_426);
x_428 = ((t_425) | (t_427));
if (x_428) != 0 {
t_429 = v_423.f_0.clone();
t_430 = __nm_cat(&*(t_429), &*(Arc::<str>::from(" is built in")));
t_431 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_430)) };
r_472 = Tstd_Tuple2_19b4253f { f_0: t_431, f_1: a0 };
} else {
t_432 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_433 = a0.f_2.clone();
t_434 = k_std_map_has_17017063_u(t_432, t_433, v_423.clone());
if (t_434) != 0 {
t_435 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_436 = a0.f_2.clone();
x_437 = k_std_map_remove_14086a6b_u(t_435, t_436, v_423.clone());
t_438 = a0.f_0.clone();
t_439 = a0.f_1.clone();
t_440 = a0.f_3.clone();
t_441 = a0.f_4.clone();
t_442 = a0.f_5.clone();
t_443 = a0.f_6.clone();
t_444 = a0.f_7.clone();
t_445 = a0.f_8.clone();
t_446 = a0.f_9.clone();
t_447 = a0.f_10.clone();
t_448 = a0.f_11.clone();
t_449 = a0.f_12.clone();
t_450 = a0.f_13.clone();
t_451 = a0.f_14.clone();
t_452 = a0.f_15.clone();
t_453 = a0.f_16.clone();
t_454 = a0.f_17.clone();
t_455 = a0.f_18.clone();
t_456 = a0.f_19.clone();
t_457 = a0.f_20.clone();
t_458 = a0.f_21.clone();
t_459 = a0.f_22.clone();
t_460 = a0.f_23.clone();
t_461 = a0.f_24.clone();
x_462 = Tstrata_types_TenantSchema { f_0: t_438, f_1: t_439, f_2: x_437, f_3: t_440, f_4: t_441, f_5: t_442, f_6: t_443, f_7: t_444, f_8: t_445, f_9: t_446, f_10: t_447, f_11: t_448, f_12: t_449, f_13: t_450, f_14: t_451, f_15: t_452, f_16: t_453, f_17: t_454, f_18: t_455, f_19: t_456, f_20: t_457, f_21: t_458, f_22: t_459, f_23: t_460, f_24: t_461 };
t_463 = Arc::new(Vec::<Tstrata_types_Permission>::new());
x_464 = k_strata_kernel_schema_TenantSchema_set_ro_2ac51eba_u(x_462, v_423.clone(), t_463);
t_465 = v_423.f_0.clone();
t_466 = __nm_cat(&*(Arc::<str>::from("remove role ")), &*(t_465));
t_467 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_466)) };
r_471 = Tstd_Tuple2_19b4253f { f_0: t_467, f_1: x_464 };
} else {
t_468 = v_423.f_0.clone();
t_469 = __nm_cat(&*(Arc::<str>::from("no role ")), &*(t_468));
t_470 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_469)) };
r_471 = Tstd_Tuple2_19b4253f { f_0: t_470, f_1: a0 };
}
r_472 = r_471;
}
r_603 = r_472;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_473 = __f0.clone();
t_474 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C42(v_473)) };
t_475 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_474);
t_476 = __nm_cat(&*(t_475), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_477 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_476)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_477, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_478 = __f0.clone();
t_479 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C43(v_478)) };
t_480 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_479);
t_481 = __nm_cat(&*(t_480), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_482 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_481)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_482, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_483 = __f0.clone();
t_484 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C44(v_483)) };
t_485 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_484);
t_486 = __nm_cat(&*(t_485), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_487 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_486)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_487, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_488 = __f0.clone();
t_489 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C45(v_488)) };
t_490 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_489);
t_491 = __nm_cat(&*(t_490), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_492 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_491)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_492, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_493 = __f0.clone();
t_494 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C46(v_493)) };
t_495 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_494);
t_496 = __nm_cat(&*(t_495), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_497 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_496)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_497, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_498 = __f0.clone();
t_499 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C47(v_498)) };
t_500 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_499);
t_501 = __nm_cat(&*(t_500), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_502 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_501)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_502, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_503 = __f0.clone();
t_504 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_503)) };
t_505 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_504);
t_506 = __nm_cat(&*(t_505), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_507 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_506)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_507, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_508 = __f0.clone();
t_509 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C49(v_508)) };
t_510 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_509);
t_511 = __nm_cat(&*(t_510), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_512 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_511)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_512, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_513 = __f0.clone();
v_514 = __f1.clone();
t_515 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C50(v_513, v_514)) };
t_516 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_515);
t_517 = __nm_cat(&*(t_516), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_518 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_517)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_518, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_519 = __f0.clone();
t_520 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C51(v_519)) };
t_521 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_520);
t_522 = __nm_cat(&*(t_521), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_523 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_522)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_523, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_524 = __f0.clone();
t_525 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_524.clone());
{ let __nm_s = t_525;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_526 = __f0.clone();
t_527 = v_524.f_0.clone();
t_528 = __nm_cat(&*(Arc::<str>::from("declare ")), &*(t_527));
t_529 = __nm_cat(&*(t_528), &*(Arc::<str>::from(" append-only")));
t_530 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_529)) };
t_531 = v_526.f_0.clone();
t_532 = v_526.f_1.clone();
t_533 = v_526.f_2.clone();
t_534 = v_526.f_3.clone();
t_535 = v_526.f_4.clone();
t_536 = v_526.f_5.clone();
t_537 = v_526.f_6.clone();
t_538 = v_526.f_7.clone();
t_539 = v_526.f_8.clone();
t_540 = v_526.f_9.clone();
t_541 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(1u8)) };
t_542 = Tstrata_types_ObjectTypeDef { f_0: t_531, f_1: t_532, f_2: t_533, f_3: t_534, f_4: t_535, f_5: t_536, f_6: t_537, f_7: t_538, f_8: t_539, f_9: t_540, f_10: t_541 };
t_543 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_524, t_542);
r_546 = Tstd_Tuple2_19b4253f { f_0: t_530, f_1: t_543 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_544 = __f0.clone();
t_545 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_544)) };
r_546 = Tstd_Tuple2_19b4253f { f_0: t_545, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_546;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_547 = __f0.clone();
v_548 = __f1.clone();
v_549 = __f2.clone();
t_550 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C53(v_547, v_548, v_549)) };
t_551 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_550);
t_552 = __nm_cat(&*(t_551), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_553 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_552)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_553, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_554 = __f0.clone();
v_555 = __f1.clone();
v_556 = __f2.clone();
v_557 = __f3.clone();
t_558 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C54(v_554, v_555, v_556, v_557)) };
t_559 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_558);
t_560 = __nm_cat(&*(t_559), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_561 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_560)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_561, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_562 = __f0.clone();
v_563 = __f1.clone();
v_564 = __f2.clone();
v_565 = __f3.clone();
v_566 = __f4.clone();
v_567 = __f5.clone();
t_568 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C55(v_562, v_563, v_564, v_565, v_566, v_567)) };
t_569 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_568);
t_570 = __nm_cat(&*(t_569), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_571 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_570)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_571, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_572 = __f0.clone();
v_573 = __f1.clone();
t_574 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C56(v_572, v_573)) };
t_575 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_574);
t_576 = __nm_cat(&*(t_575), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_577 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_576)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_577, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_578 = __f0.clone();
t_579 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C57(v_578)) };
t_580 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_579);
t_581 = __nm_cat(&*(t_580), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_582 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_581)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_582, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_583 = __f0.clone();
t_584 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C58(v_583)) };
t_585 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_584);
t_586 = __nm_cat(&*(t_585), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_587 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_586)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_587, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_588 = __f0.clone();
t_589 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C59(v_588)) };
t_590 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_589);
t_591 = __nm_cat(&*(t_590), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_592 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_591)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_592, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_593 = __f0.clone();
t_594 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C60(v_593)) };
t_595 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_594);
t_596 = __nm_cat(&*(t_595), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_597 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_596)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_597, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_598 = __f0.clone();
t_599 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C61(v_598)) };
t_600 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_599);
t_601 = __nm_cat(&*(t_600), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_602 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_601)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_602, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_603;
}

pub fn k_strata_kernel_object_meta_is_object_meta_e4e3a82f(mut a0: Tstrata_types_SchemaChange) -> u8 {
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
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_47 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_50 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_53 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_56 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_59 = __f0.clone();
r_92 = 1u8;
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
r_92 = 1u8;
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

pub fn k_strata_kernel_object_meta_object_e137fa90_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_e536e12a {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_6: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = k_std_map_get_72d7be2b_u(t_0, t_1, a1.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_3 = a1.f_0.clone();
t_4 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_3));
r_6 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_4)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_5 = __f0.clone();
r_6 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C0(v_5)) };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_object_meta_object_put_948b4a5b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_ObjectTypeDef) -> Tstrata_types_TenantSchema {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_2: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = k_std_map_insert_45005843_u(t_0, t_1, a1, a2);
return Tstrata_types_TenantSchema { f_1: t_2, ..a0 };
}

pub fn k_strata_kernel_object_meta_removal_needs_b74e1e80_u(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>, mut a1: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
let mut t_0: Arc<Vec<Tstd_Tuple2_168a05a7>> = Arc::new(Vec::new());
let mut t_1: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_2: Tstd_Tuple2_168a05a7 = Tstd_Tuple2_168a05a7::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_8: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
t_0 = k_strata_kernel_object_meta_removals_063464d0(a0);
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.object_meta.removal_needs");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_7 = t_2.f_0.clone();
t_8 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_7)) };
t_1 = k_std_set_insert_cc1161f9_u(t_6, t_1, t_8);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_object_meta_removals_063464d0(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstd_Tuple2_168a05a7>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_168a05a7>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_168a05a7>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_15: u8 = 0u8;
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_19: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_21: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_22: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_23: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_24: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_25: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_26: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_27: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_28: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_29: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_30: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_31: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_32: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_33: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_34: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_35: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_36: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_37: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_38: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_39: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_40: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_42: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_43: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_44: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_45: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_46: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_47: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_48: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_49: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_50: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_52: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_62: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: u8 = 0u8;
let mut t_65: Tstd_Tuple2_168a05a7 = Tstd_Tuple2_168a05a7::__nm_zero();
let mut v_66: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_67: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_68: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_69: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_70: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_71: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_72: Arc<str> = Arc::<str>::from("");
let mut v_73: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_74: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_84: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_85: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_87: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_88: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_91: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_92: Arc<str> = Arc::<str>::from("");
let mut v_93: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_94: Arc<str> = Arc::<str>::from("");
let mut v_95: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_96: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_97: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_98: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_99: Arc<Vec<Tstd_Tuple2_168a05a7>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_168a05a7>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.object_meta.removals");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
v_13 = __f3.clone();
v_14 = __f4.clone();
v_15 = __f5.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_22 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_25 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_26 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_27 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_28 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_29 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_30 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_31 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_32 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_33 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_34 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_35 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_36 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_37 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_38 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_43 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_44 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_45 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_46 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_47 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_48 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_49 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_50 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_53 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_56 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_59 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_60 = __f0.clone();
v_61 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_62 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
t_65 = Tstd_Tuple2_168a05a7 { f_0: v_63, f_1: v_64 };
r_99 = { let mut __t = t_1; let __v = t_65; __nm_push("strata.kernel.object_meta.removals", &mut __t, __v); __t };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_66 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_67 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_68 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_69 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_70 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_71 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_72 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_73 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_74 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_77 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_78 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
v_81 = __f2.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
v_84 = __f2.clone();
v_85 = __f3.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
v_88 = __f2.clone();
v_89 = __f3.clone();
v_90 = __f4.clone();
v_91 = __f5.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_94 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_95 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_96 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_97 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_98 = __f0.clone();
r_99 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_99;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

