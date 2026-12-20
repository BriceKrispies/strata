#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_definitions::*;
use nmk_strata_kernel_dependencies::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_rewrite_Read {
C0(Tstd_Tuple2_8f02d251),
C1(Tstd_Tuple2_8f02d251, Tstd_Tuple2_8f02d251),
}
#[derive(Clone)]
pub struct Tstrata_kernel_rewrite_Read { pub v: Arc<__nm_Tstrata_kernel_rewrite_Read> }

impl Tstrata_kernel_rewrite_Read {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(Tstd_Tuple2_8f02d251 { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_FieldId { f_0: Arc::<str>::from("") } })) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_rewrite_Sub {
pub f_0: Tstrata_types_SchemaChange,
pub f_1: Tstrata_types_TenantSchema,
}

impl Tstrata_kernel_rewrite_Sub {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rewrite_Sub { f_0: Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, Arc::<str>::from(""))) }, f_1: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } } } }
}

pub fn k_strata_kernel_rewrite_Sub_cell_e41aa3ff(mut a0: Tstrata_kernel_rewrite_Sub) -> Tstd_Tuple2_8f02d251 {
let mut t_0: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_6: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_12: u8 = 0u8;
let mut r_13: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_16: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut r_19: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_21: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_22: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_23: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut r_24: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_25: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_26: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut r_27: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_28: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut r_29: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_30: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut r_31: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_32: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut r_33: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_34: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_35: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_36: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut r_37: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_38: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_39: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_40: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut r_41: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_42: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut r_43: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_44: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut r_45: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_46: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut r_47: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_48: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut r_49: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_50: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_51: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_52: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut r_53: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_54: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut r_55: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut r_58: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_61: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_62: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_63: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_64: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_65: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_66: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut r_67: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_68: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut r_69: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_70: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut r_71: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_72: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut r_73: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_74: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut r_75: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_76: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut r_77: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut r_80: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_82: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut r_85: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_87: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_90: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_92: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_94: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_95: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_97: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_98: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_99: u8 = 0u8;
let mut r_100: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_101: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_102: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_103: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut r_104: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_105: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_106: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_107: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut r_108: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_109: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_110: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_111: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut r_112: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_113: Arc<str> = Arc::<str>::from("");
let mut r_114: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_115: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut r_116: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_117: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut r_118: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_119: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_120: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_121: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_123: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_124: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_125: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_128: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_129: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_131: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_132: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_133: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_134: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_135: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_136: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_137: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_138: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut r_139: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_140: Arc<str> = Arc::<str>::from("");
let mut v_141: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut r_142: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_143: Arc<str> = Arc::<str>::from("");
let mut r_144: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_145: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut r_146: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_147: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut r_148: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_149: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut r_150: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_151: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_152: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_153: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
t_0 = a0.f_0.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_3;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_6;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
v_10 = __f3.clone();
v_11 = __f4.clone();
v_12 = __f5.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_13;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_16;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_19;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_22;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_23 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_24;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_27;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_28 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_29;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_30 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_31;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_32 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_33;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_34 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_35;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_36 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_37;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_38 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_39;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_40 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_41;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_42 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_43;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_44 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_45;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_46 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_47;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_48 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_49;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_50 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_51;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_52 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_53;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_54 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_55;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_58;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_61;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_62 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_63;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_64 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_65;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_66 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_67;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_68 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_69;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_70 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_71;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_72 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_73;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_74 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_75;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_76 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_77;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_80;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_81 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_82;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_85;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_86 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_87;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_90;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_91 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_92;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_93 = __f0.clone();
v_94 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_95;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_96 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_97;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_98 = __f0.clone();
v_99 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_100;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_101 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_102;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_103 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_104;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_105 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_106;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_107 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_108;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_109 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_110;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_111 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_112;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_113 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_114;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_115 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_116;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_117 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_118;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_119 = __f0.clone();
v_120 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_121;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_122 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_123;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_124 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_125;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_126 = __f0.clone();
v_127 = __f1.clone();
v_128 = __f2.clone();
r_153 = Tstd_Tuple2_8f02d251 { f_0: v_126, f_1: v_127 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_129 = __f0.clone();
v_130 = __f1.clone();
v_131 = __f2.clone();
v_132 = __f3.clone();
r_153 = Tstd_Tuple2_8f02d251 { f_0: v_129, f_1: v_130 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_133 = __f0.clone();
v_134 = __f1.clone();
v_135 = __f2.clone();
v_136 = __f3.clone();
v_137 = __f4.clone();
v_138 = __f5.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_139;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_140 = __f0.clone();
v_141 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_142;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_143 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_144;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_145 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_146;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_147 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_148;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_149 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_150;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_151 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_152;
}
_ => {
__nm_trap();
}
}
}
return r_153;
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut a2: Tstrata_types_Expr) -> Tstrata_types_Result_51e0da99 {
let mut t_0: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_2: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut r_15: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_17: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_18: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_19: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_24: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut v_27: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_28: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_31: Arc<str> = Arc::<str>::from("");
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_34: u8 = 0u8;
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_39: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_40: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_41: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_42: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_43: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_44: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_45: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_46: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_47: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_48: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_49: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_50: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_51: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_52: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_53: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_54: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_55: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_56: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_57: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_62: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_63: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_64: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_65: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_66: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_67: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_68: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_69: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_74: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: u8 = 0u8;
let mut v_84: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_85: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_86: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_87: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_88: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_89: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_90: Arc<str> = Arc::<str>::from("");
let mut v_91: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_92: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_94: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_99: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_100: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_101: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_102: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_103: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_104: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_105: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_106: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_108: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_109: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_110: Arc<str> = Arc::<str>::from("");
let mut v_111: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_112: Arc<str> = Arc::<str>::from("");
let mut v_113: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_114: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_115: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_116: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_117: u8 = 0u8;
let mut t_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_119: u8 = 0u8;
let mut t_120: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: u8 = 0u8;
let mut t_123: u8 = 0u8;
let mut t_124: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Arc<str> = Arc::<str>::from("");
let mut r_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_128: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_129: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_131: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_132: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_133: Arc<str> = Arc::<str>::from("");
let mut v_134: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_135: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_136: u8 = 0u8;
let mut r_137: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_138: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_139: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_140: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_141: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_142: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut r_143: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_144: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_145: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_146: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_147: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut r_148: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_149: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_150: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut r_151: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_152: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut r_153: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_154: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut r_155: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_156: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut r_157: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_158: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_159: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_160: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut r_161: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_162: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_163: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_164: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut r_165: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_166: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut r_167: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_168: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut r_169: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_170: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut r_171: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_172: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut r_173: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_174: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_175: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_176: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut r_177: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_178: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut r_179: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_180: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_181: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut r_182: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_183: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_184: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_185: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_186: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_187: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_188: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_189: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_190: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut r_191: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_192: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut r_193: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_194: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut r_195: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_196: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut r_197: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_198: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut r_199: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_200: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut r_201: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_202: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_203: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut r_204: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_205: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_206: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_207: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_208: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut r_209: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_210: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_211: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_212: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_213: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_214: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_215: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_216: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_217: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_218: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_219: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_220: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_221: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_222: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_223: u8 = 0u8;
let mut r_224: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_225: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_226: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_227: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut r_228: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_229: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_230: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_231: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut r_232: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_233: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_234: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_235: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut r_236: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_237: Arc<str> = Arc::<str>::from("");
let mut r_238: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_239: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut r_240: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_241: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut r_242: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_243: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_244: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_245: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_246: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_247: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_248: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_249: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_250: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_251: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_252: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_253: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_254: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_255: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_256: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_257: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_258: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_259: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_260: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_261: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_262: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_263: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut r_264: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_265: Arc<str> = Arc::<str>::from("");
let mut v_266: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut r_267: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_268: Arc<str> = Arc::<str>::from("");
let mut r_269: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_270: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut r_271: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_272: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut r_273: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_274: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut r_275: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_276: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_277: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_278: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_281: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_282: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_283: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_284: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_285: u8 = 0u8;
let mut t_286: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_287: Arc<str> = Arc::<str>::from("");
let mut t_288: u8 = 0u8;
let mut t_289: u8 = 0u8;
let mut t_290: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_291: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_292: Arc<str> = Arc::<str>::from("");
let mut r_293: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_294: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_295: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_296: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_297: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_298: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_299: Arc<str> = Arc::<str>::from("");
let mut v_300: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_301: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_302: u8 = 0u8;
let mut r_303: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_304: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_305: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_306: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_307: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_308: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut r_309: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_310: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_311: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_312: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_313: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut r_314: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_315: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_316: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut r_317: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_318: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut r_319: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_320: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut r_321: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_322: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut r_323: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_324: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_325: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_326: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut r_327: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_328: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_329: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_330: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut r_331: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_332: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut r_333: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_334: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut r_335: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_336: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut r_337: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_338: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut r_339: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_340: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_341: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_342: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut r_343: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_344: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut r_345: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_346: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_347: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut r_348: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_349: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_350: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_351: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_352: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_353: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_354: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_355: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_356: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut r_357: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_358: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut r_359: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_360: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut r_361: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_362: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut r_363: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_364: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut r_365: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_366: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut r_367: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_368: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_369: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut r_370: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_371: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_372: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_373: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_374: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut r_375: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_376: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_377: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_378: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_379: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_380: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_381: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_382: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_383: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_384: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_385: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_386: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_387: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_388: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_389: u8 = 0u8;
let mut r_390: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_391: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_392: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_393: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut r_394: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_395: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_396: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_397: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut r_398: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_399: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_400: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_401: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut r_402: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_403: Arc<str> = Arc::<str>::from("");
let mut r_404: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_405: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut r_406: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_407: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut r_408: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_409: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_410: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_411: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_412: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_413: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_414: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_415: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_416: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_417: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_418: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_419: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_420: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_421: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_422: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_423: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_424: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_425: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_426: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_427: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_428: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_429: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut r_430: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_431: Arc<str> = Arc::<str>::from("");
let mut v_432: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut r_433: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_434: Arc<str> = Arc::<str>::from("");
let mut r_435: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_436: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut r_437: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_438: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut r_439: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_440: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut r_441: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_442: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_443: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_444: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_445: Arc<str> = Arc::<str>::from("");
let mut t_446: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_447: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_448: u8 = 0u8;
let mut t_449: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_450: Arc<str> = Arc::<str>::from("");
let mut t_451: u8 = 0u8;
let mut t_452: u8 = 0u8;
let mut t_453: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_454: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_455: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_456: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_457: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_458: u8 = 0u8;
let mut t_459: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_460: Arc<str> = Arc::<str>::from("");
let mut t_461: u8 = 0u8;
let mut t_462: u8 = 0u8;
let mut t_463: u8 = 0u8;
let mut t_464: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_465: Arc<str> = Arc::<str>::from("");
let mut t_466: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_467: Arc<str> = Arc::<str>::from("");
let mut t_468: Arc<str> = Arc::<str>::from("");
let mut t_469: Arc<str> = Arc::<str>::from("");
let mut t_470: Arc<str> = Arc::<str>::from("");
let mut t_471: Arc<str> = Arc::<str>::from("");
let mut t_472: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_473: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_474: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_475: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_476: Arc<str> = Arc::<str>::from("");
let mut v_477: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_478: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_479: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_480: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_481: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_482: Arc<str> = Arc::<str>::from("");
let mut r_483: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_484: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_485: Tstrata_types_Result_0cdf51ad = Tstrata_types_Result_0cdf51ad::__nm_zero();
let mut v_486: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_487: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_488: Arc<str> = Arc::<str>::from("");
let mut r_489: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_490: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_491: Tstrata_types_Result_0cdf51ad = Tstrata_types_Result_0cdf51ad::__nm_zero();
let mut v_492: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_493: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_494: Arc<str> = Arc::<str>::from("");
let mut r_495: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_496: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_497: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_498: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_499: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_500: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_501: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_502: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_503: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_504: Arc<str> = Arc::<str>::from("");
let mut r_505: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_506: Arc<str> = Arc::<str>::from("");
let mut r_507: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_508: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_509: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_510: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_511: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_512: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_513: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_514: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_515: Arc<str> = Arc::<str>::from("");
let mut r_516: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_517: Arc<str> = Arc::<str>::from("");
let mut r_518: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_519: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_520: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_521: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_522: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_523: Arc<str> = Arc::<str>::from("");
let mut r_524: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_525: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_526: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_527: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_528: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_529: Arc<str> = Arc::<str>::from("");
let mut r_530: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_531: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_532: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_533: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_534: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_535: Arc<str> = Arc::<str>::from("");
let mut r_536: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_537: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_538: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_539: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_540: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_541: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_542: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_543: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_544: Arc<str> = Arc::<str>::from("");
let mut r_545: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_546: Arc<str> = Arc::<str>::from("");
let mut r_547: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_548: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_549: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_550: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_551: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_552: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_553: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_554: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_555: Arc<str> = Arc::<str>::from("");
let mut r_556: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_557: Arc<str> = Arc::<str>::from("");
let mut r_558: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_559: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_560: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_561: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_562: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_563: Arc<str> = Arc::<str>::from("");
let mut r_564: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_565: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_566: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_567: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_568: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_569: Arc<str> = Arc::<str>::from("");
let mut r_570: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_571: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_572: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_573: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_574: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_575: Arc<str> = Arc::<str>::from("");
let mut r_576: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_577: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_578: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_579: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_580: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_581: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_582: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_583: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_584: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_585: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_586: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_587: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_588: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_589: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_590: Arc<str> = Arc::<str>::from("");
let mut r_591: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_592: Arc<str> = Arc::<str>::from("");
let mut r_593: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_594: Arc<str> = Arc::<str>::from("");
let mut r_595: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_596: Arc<str> = Arc::<str>::from("");
let mut r_597: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_598: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_599: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_600: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_601: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_602: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_603: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_604: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_605: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_606: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_607: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_608: Arc<str> = Arc::<str>::from("");
let mut r_609: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_610: Arc<str> = Arc::<str>::from("");
let mut r_611: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_612: Arc<str> = Arc::<str>::from("");
let mut r_613: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_614: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_615: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_616: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_617: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_618: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_619: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_620: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_621: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_622: Arc<str> = Arc::<str>::from("");
let mut r_623: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_624: Arc<str> = Arc::<str>::from("");
let mut r_625: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_626: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_627: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_628: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_629: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_630: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_631: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_632: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_633: Arc<str> = Arc::<str>::from("");
let mut r_634: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_635: Arc<str> = Arc::<str>::from("");
let mut r_636: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_637: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_638: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_639: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_640: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_641: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_642: Arc<str> = Arc::<str>::from("");
let mut r_643: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_644: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_645: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_646: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_647: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_648: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_649: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_650: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_651: Arc<str> = Arc::<str>::from("");
let mut r_652: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_653: Arc<str> = Arc::<str>::from("");
let mut r_654: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_655: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_656: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_657: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_658: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_659: Arc<str> = Arc::<str>::from("");
let mut r_660: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_661: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
t_0 = k_strata_kernel_rewrite_Sub_cell_e41aa3ff(a0.clone());
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_1 = __f0.clone();
r_661 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a2)) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(v_2, v_3)) };
r_18 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_4)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_5 = __f0.clone();
t_6 = t_0.f_0.clone();
t_7 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_5, t_6);
t_8 = t_0.f_1.clone();
t_9 = t_8.f_0.clone();
t_10 = __nm_seq(&*(v_3.clone()), &*(t_9));
t_11 = ((t_7) & (t_10));
if (t_11) != 0 {
t_12 = k_strata_kernel_rewrite_Sub_var_2c295283_u(a0, v_2, v_3);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_13 = __f0.clone();
r_15 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(v_13)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_14 = __f0.clone();
r_15 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
} else {
t_16 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(v_2, v_3)) };
r_17 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_16)) };
}
r_18 = r_17;
}
_ => {
__nm_trap();
}
}
}
r_661 = r_18;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
v_21 = __f2.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_22 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(v_19, v_20, v_21)) };
r_475 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_22)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_23 = __f0.clone();
t_24 = a0.f_0.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
v_32 = __f3.clone();
v_33 = __f4.clone();
v_34 = __f5.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_41 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_44 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_45 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_46 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_47 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_48 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_49 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_50 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_51 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_52 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_53 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_54 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_55 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_56 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_57 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_60 = __f0.clone();
v_61 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_62 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_63 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_64 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_65 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_66 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_67 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_68 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_69 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_70 = __f0.clone();
v_71 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_72 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_75 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_76 = __f0.clone();
v_77 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_78 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_81 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_84 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_85 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_86 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_87 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_88 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_89 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_90 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_91 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_92 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_93 = __f0.clone();
v_94 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_95 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_96 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
v_99 = __f2.clone();
r_117 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_100 = __f0.clone();
v_101 = __f1.clone();
v_102 = __f2.clone();
v_103 = __f3.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_104 = __f0.clone();
v_105 = __f1.clone();
v_106 = __f2.clone();
v_107 = __f3.clone();
v_108 = __f4.clone();
v_109 = __f5.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_110 = __f0.clone();
v_111 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_112 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_113 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_114 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_115 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_116 = __f0.clone();
r_117 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_117) != 0 {
t_118 = t_0.f_0.clone();
t_119 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_23.clone(), t_118);
t_120 = t_0.f_1.clone();
t_121 = t_120.f_0.clone();
t_122 = __nm_seq(&*(v_20.clone()), &*(t_121));
t_123 = ((t_119) & (t_122));
if (t_123) != 0 {
t_124 = a0.f_0.clone();
{ let __nm_s = t_124;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_125 = __f0.clone();
v_126 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_127;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_128 = __f0.clone();
v_129 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_130;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_131 = __f0.clone();
v_132 = __f1.clone();
v_133 = __f2.clone();
v_134 = __f3.clone();
v_135 = __f4.clone();
v_136 = __f5.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_137;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_138 = __f0.clone();
v_139 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_140;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_143;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_144 = __f0.clone();
v_145 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_146;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_147 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_148;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_149 = __f0.clone();
v_150 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_151;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_152 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_153;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_154 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_155;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_156 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_157;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_158 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_159;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_160 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_161;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_162 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_163;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_164 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_165;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_166 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_167;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_168 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_169;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_170 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_171;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_172 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_173;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_174 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_175;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_176 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_177;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_178 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_179;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_180 = __f0.clone();
v_181 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_182;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_183 = __f0.clone();
v_184 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_185;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_186 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_187;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_188 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_189;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_190 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_191;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_192 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_193;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_194 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_195;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_196 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_197;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_198 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_199;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_200 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_201;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_202 = __f0.clone();
v_203 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_204;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_205 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_206;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_207 = __f0.clone();
v_208 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_209;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_210 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_211;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_212 = __f0.clone();
v_213 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_214;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_215 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_216;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_217 = __f0.clone();
v_218 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_219;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_220 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_221;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_222 = __f0.clone();
v_223 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_224;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_225 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_226;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_227 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_228;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_229 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_230;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_231 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_232;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_233 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_234;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_235 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_236;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_237 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_238;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_239 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_240;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_241 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_242;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_243 = __f0.clone();
v_244 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_245;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_246 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_247;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_248 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_249;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_250 = __f0.clone();
v_251 = __f1.clone();
v_252 = __f2.clone();
r_278 = v_252;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_253 = __f0.clone();
v_254 = __f1.clone();
v_255 = __f2.clone();
v_256 = __f3.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_257;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_258 = __f0.clone();
v_259 = __f1.clone();
v_260 = __f2.clone();
v_261 = __f3.clone();
v_262 = __f4.clone();
v_263 = __f5.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_264;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_265 = __f0.clone();
v_266 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_267;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_268 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_269;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_270 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_271;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_272 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_273;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_274 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_275;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_276 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_277;
}
_ => {
__nm_trap();
}
}
}
r_279 = r_278.f_0.clone();
} else {
r_279 = v_20.clone();
}
t_280 = a0.f_1.clone();
t_281 = Tstrata_types_FieldId { f_0: v_20 };
t_282 = k_strata_kernel_rewrite_reached_63eaa4d7_u(t_280, v_23, t_281);
{ let __nm_s = t_282;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_285 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_283 = __f0.clone();
t_284 = t_0.f_0.clone();
r_285 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_283, t_284);
}
_ => {
__nm_trap();
}
}
}
t_286 = t_0.f_1.clone();
t_287 = t_286.f_0.clone();
t_288 = __nm_seq(&*(v_21.clone()), &*(t_287));
t_289 = ((r_285) & (t_288));
if (t_289) != 0 {
t_290 = a0.f_0.clone();
{ let __nm_s = t_290;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_291 = __f0.clone();
v_292 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_293;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_294 = __f0.clone();
v_295 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_296;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_297 = __f0.clone();
v_298 = __f1.clone();
v_299 = __f2.clone();
v_300 = __f3.clone();
v_301 = __f4.clone();
v_302 = __f5.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_303;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_304 = __f0.clone();
v_305 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_306;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_307 = __f0.clone();
v_308 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_309;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_310 = __f0.clone();
v_311 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_312;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_313 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_314;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_315 = __f0.clone();
v_316 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_317;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_318 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_319;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_320 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_321;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_322 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_323;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_324 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_325;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_326 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_327;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_328 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_329;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_330 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_331;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_332 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_333;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_334 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_335;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_336 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_337;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_338 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_339;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_340 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_341;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_342 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_343;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_344 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_345;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_346 = __f0.clone();
v_347 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_348;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_349 = __f0.clone();
v_350 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_351;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_352 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_353;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_354 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_355;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_356 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_357;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_358 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_359;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_360 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_361;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_362 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_363;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_364 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_365;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_366 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_367;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_368 = __f0.clone();
v_369 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_370;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_371 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_372;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_373 = __f0.clone();
v_374 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_375;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_376 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_377;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_378 = __f0.clone();
v_379 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_380;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_381 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_382;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_383 = __f0.clone();
v_384 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_385;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_386 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_387;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_388 = __f0.clone();
v_389 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_390;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_391 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_392;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_393 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_394;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_395 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_396;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_397 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_398;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_399 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_400;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_401 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_402;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_403 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_404;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_405 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_406;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_407 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_408;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_409 = __f0.clone();
v_410 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_411;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_412 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_413;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_414 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_415;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_416 = __f0.clone();
v_417 = __f1.clone();
v_418 = __f2.clone();
r_444 = v_418;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_419 = __f0.clone();
v_420 = __f1.clone();
v_421 = __f2.clone();
v_422 = __f3.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_423;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_424 = __f0.clone();
v_425 = __f1.clone();
v_426 = __f2.clone();
v_427 = __f3.clone();
v_428 = __f4.clone();
v_429 = __f5.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_430;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_431 = __f0.clone();
v_432 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_433;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_434 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_435;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_436 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_437;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_438 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_439;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_440 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_441;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_442 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_443;
}
_ => {
__nm_trap();
}
}
}
r_445 = r_444.f_0.clone();
} else {
r_445 = v_21;
}
t_446 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(v_19, r_279, r_445)) };
r_474 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_446)) };
} else {
t_447 = t_0.f_0.clone();
t_448 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_23.clone(), t_447);
t_449 = t_0.f_1.clone();
t_450 = t_449.f_0.clone();
t_451 = __nm_seq(&*(v_20.clone()), &*(t_450));
t_452 = ((t_448) & (t_451));
t_453 = a0.f_1.clone();
t_454 = Tstrata_types_FieldId { f_0: v_20.clone() };
t_455 = k_strata_kernel_rewrite_reached_63eaa4d7_u(t_453, v_23, t_454);
{ let __nm_s = t_455;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_458 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_456 = __f0.clone();
t_457 = t_0.f_0.clone();
r_458 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_456, t_457);
}
_ => {
__nm_trap();
}
}
}
t_459 = t_0.f_1.clone();
t_460 = t_459.f_0.clone();
t_461 = __nm_seq(&*(v_21.clone()), &*(t_460));
t_462 = ((r_458) & (t_461));
t_463 = ((t_452) | (t_462));
if (t_463) != 0 {
t_464 = t_0.f_0.clone();
t_465 = t_464.f_0.clone();
t_466 = t_0.f_1.clone();
t_467 = t_466.f_0.clone();
t_468 = __nm_cat(&*(t_467), &*(Arc::<str>::from(" through a reference, which would take two steps after the move")));
t_469 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_468));
t_470 = __nm_cat(&*(t_465), &*(t_469));
t_471 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_470));
r_473 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_471)) };
} else {
t_472 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(v_19, v_20, v_21)) };
r_473 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_472)) };
}
r_474 = r_473;
}
r_475 = r_474;
}
_ => {
__nm_trap();
}
}
}
r_661 = r_475;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_476 = __f0.clone();
r_661 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a2)) };
}
__nm_Tstrata_types_Expr::C4 => {
r_661 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a2)) };
}
__nm_Tstrata_types_Expr::C5 => {
r_661 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a2)) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_477 = __f0.clone();
r_661 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a2)) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_478 = __f0.clone();
t_479 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_478);
{ let __nm_s = t_479;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_480 = __f0.clone();
t_481 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(v_480)) };
r_483 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_481)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_482 = __f0.clone();
r_483 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_482)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_483;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_484 = __f0.clone();
t_485 = k_strata_kernel_rewrite_Sub_exprs_e14eed72_u(a0, a1, v_484);
{ let __nm_s = t_485;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0cdf51ad::C0(__f0) => {
v_486 = __f0.clone();
t_487 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(v_486)) };
r_489 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_487)) };
}
__nm_Tstrata_types_Result_0cdf51ad::C1(__f0) => {
v_488 = __f0.clone();
r_489 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_488)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_489;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_490 = __f0.clone();
t_491 = k_strata_kernel_rewrite_Sub_exprs_e14eed72_u(a0, a1, v_490);
{ let __nm_s = t_491;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0cdf51ad::C0(__f0) => {
v_492 = __f0.clone();
t_493 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C9(v_492)) };
r_495 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_493)) };
}
__nm_Tstrata_types_Result_0cdf51ad::C1(__f0) => {
v_494 = __f0.clone();
r_495 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_494)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_495;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_496 = __f0.clone();
v_497 = __f1.clone();
v_498 = __f2.clone();
t_499 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_497);
{ let __nm_s = t_499;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_500 = __f0.clone();
t_501 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_498);
{ let __nm_s = t_501;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_502 = __f0.clone();
t_503 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(v_496, v_500, v_502)) };
r_505 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_503)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_504 = __f0.clone();
r_505 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_504)) };
}
_ => {
__nm_trap();
}
}
}
r_507 = r_505;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_506 = __f0.clone();
r_507 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_506)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_507;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_508 = __f0.clone();
v_509 = __f1.clone();
t_510 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_508);
{ let __nm_s = t_510;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_511 = __f0.clone();
t_512 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_509);
{ let __nm_s = t_512;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_513 = __f0.clone();
t_514 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(v_511, v_513)) };
r_516 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_514)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_515 = __f0.clone();
r_516 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_515)) };
}
_ => {
__nm_trap();
}
}
}
r_518 = r_516;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_517 = __f0.clone();
r_518 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_517)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_518;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_519 = __f0.clone();
t_520 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_519);
{ let __nm_s = t_520;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_521 = __f0.clone();
t_522 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(v_521)) };
r_524 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_522)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_523 = __f0.clone();
r_524 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_523)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_524;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_525 = __f0.clone();
t_526 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_525);
{ let __nm_s = t_526;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_527 = __f0.clone();
t_528 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C13(v_527)) };
r_530 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_528)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_529 = __f0.clone();
r_530 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_529)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_530;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_531 = __f0.clone();
t_532 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_531);
{ let __nm_s = t_532;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_533 = __f0.clone();
t_534 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C14(v_533)) };
r_536 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_534)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_535 = __f0.clone();
r_536 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_535)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_536;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_537 = __f0.clone();
v_538 = __f1.clone();
t_539 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_537);
{ let __nm_s = t_539;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_540 = __f0.clone();
t_541 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_538);
{ let __nm_s = t_541;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_542 = __f0.clone();
t_543 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C15(v_540, v_542)) };
r_545 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_543)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_544 = __f0.clone();
r_545 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_544)) };
}
_ => {
__nm_trap();
}
}
}
r_547 = r_545;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_546 = __f0.clone();
r_547 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_546)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_547;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_548 = __f0.clone();
v_549 = __f1.clone();
t_550 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_548);
{ let __nm_s = t_550;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_551 = __f0.clone();
t_552 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_549);
{ let __nm_s = t_552;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_553 = __f0.clone();
t_554 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C16(v_551, v_553)) };
r_556 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_554)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_555 = __f0.clone();
r_556 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_555)) };
}
_ => {
__nm_trap();
}
}
}
r_558 = r_556;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_557 = __f0.clone();
r_558 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_557)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_558;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_559 = __f0.clone();
t_560 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_559);
{ let __nm_s = t_560;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_561 = __f0.clone();
t_562 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C17(v_561)) };
r_564 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_562)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_563 = __f0.clone();
r_564 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_563)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_564;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_565 = __f0.clone();
t_566 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_565);
{ let __nm_s = t_566;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_567 = __f0.clone();
t_568 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C18(v_567)) };
r_570 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_568)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_569 = __f0.clone();
r_570 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_569)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_570;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_571 = __f0.clone();
t_572 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_571);
{ let __nm_s = t_572;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_573 = __f0.clone();
t_574 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C19(v_573)) };
r_576 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_574)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_575 = __f0.clone();
r_576 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_575)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_576;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_577 = __f0.clone();
v_578 = __f1.clone();
v_579 = __f2.clone();
v_580 = __f3.clone();
t_581 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_577);
{ let __nm_s = t_581;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_582 = __f0.clone();
t_583 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_578);
{ let __nm_s = t_583;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_584 = __f0.clone();
t_585 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_579);
{ let __nm_s = t_585;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_586 = __f0.clone();
t_587 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_580);
{ let __nm_s = t_587;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_588 = __f0.clone();
t_589 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C20(v_582, v_584, v_586, v_588)) };
r_591 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_589)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_590 = __f0.clone();
r_591 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_590)) };
}
_ => {
__nm_trap();
}
}
}
r_593 = r_591;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_592 = __f0.clone();
r_593 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_592)) };
}
_ => {
__nm_trap();
}
}
}
r_595 = r_593;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_594 = __f0.clone();
r_595 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_594)) };
}
_ => {
__nm_trap();
}
}
}
r_597 = r_595;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_596 = __f0.clone();
r_597 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_596)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_597;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_598 = __f0.clone();
v_599 = __f1.clone();
v_600 = __f2.clone();
t_601 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_598);
{ let __nm_s = t_601;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_602 = __f0.clone();
t_603 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_599);
{ let __nm_s = t_603;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_604 = __f0.clone();
t_605 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_600);
{ let __nm_s = t_605;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_606 = __f0.clone();
t_607 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C21(v_602, v_604, v_606)) };
r_609 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_607)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_608 = __f0.clone();
r_609 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_608)) };
}
_ => {
__nm_trap();
}
}
}
r_611 = r_609;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_610 = __f0.clone();
r_611 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_610)) };
}
_ => {
__nm_trap();
}
}
}
r_613 = r_611;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_612 = __f0.clone();
r_613 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_612)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_613;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_614 = __f0.clone();
v_615 = __f1.clone();
v_616 = __f2.clone();
t_617 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_615);
{ let __nm_s = t_617;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_618 = __f0.clone();
t_619 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_616);
{ let __nm_s = t_619;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_620 = __f0.clone();
t_621 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C22(v_614, v_618, v_620)) };
r_623 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_621)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_622 = __f0.clone();
r_623 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_622)) };
}
_ => {
__nm_trap();
}
}
}
r_625 = r_623;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_624 = __f0.clone();
r_625 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_624)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_625;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_626 = __f0.clone();
v_627 = __f1.clone();
t_628 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_626);
{ let __nm_s = t_628;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_629 = __f0.clone();
t_630 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_627);
{ let __nm_s = t_630;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_631 = __f0.clone();
t_632 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C23(v_629, v_631)) };
r_634 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_632)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_633 = __f0.clone();
r_634 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_633)) };
}
_ => {
__nm_trap();
}
}
}
r_636 = r_634;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_635 = __f0.clone();
r_636 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_635)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_636;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_637 = __f0.clone();
v_638 = __f1.clone();
t_639 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_638);
{ let __nm_s = t_639;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_640 = __f0.clone();
t_641 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(v_637, v_640)) };
r_643 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_641)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_642 = __f0.clone();
r_643 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_642)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_643;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_644 = __f0.clone();
v_645 = __f1.clone();
t_646 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_644);
{ let __nm_s = t_646;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_647 = __f0.clone();
t_648 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_645);
{ let __nm_s = t_648;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_649 = __f0.clone();
t_650 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C25(v_647, v_649)) };
r_652 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_650)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_651 = __f0.clone();
r_652 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_651)) };
}
_ => {
__nm_trap();
}
}
}
r_654 = r_652;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_653 = __f0.clone();
r_654 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_653)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_654;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_655 = __f0.clone();
t_656 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_655);
{ let __nm_s = t_656;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_657 = __f0.clone();
t_658 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C26(v_657)) };
r_660 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_658)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_659 = __f0.clone();
r_660 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_659)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_660;
}
_ => {
__nm_trap();
}
}
}
return r_661;
}

pub fn k_strata_kernel_rewrite_Sub_exprs_e14eed72_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut a2: Arc<Vec<Tstrata_types_Expr>>) -> Tstrata_types_Result_0cdf51ad {
let mut t_0: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Result_0cdf51ad = Tstrata_types_Result_0cdf51ad::__nm_zero();
let mut t_2: Tstrata_types_Result_0cdf51ad = Tstrata_types_Result_0cdf51ad::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Tstrata_types_Result_0cdf51ad = Tstrata_types_Result_0cdf51ad::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut r_14: Tstrata_types_Result_0cdf51ad = Tstrata_types_Result_0cdf51ad::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C0(t_0)) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a2.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.rewrite.Sub.exprs");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a2[__nm_ix(t_4)].clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0cdf51ad::C0(__f0) => {
v_7 = __f0.clone();
t_8 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), t_3);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_9 = __f0.clone();
t_10 = { let mut __t = v_7; let __v = v_9; __nm_push("strata.kernel.rewrite.Sub.exprs", &mut __t, __v); __t };
r_12 = Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C0(t_10)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_11 = __f0.clone();
r_12 = Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C1(v_11)) };
}
_ => {
__nm_trap();
}
}
}
r_14 = r_12;
}
__nm_Tstrata_types_Result_0cdf51ad::C1(__f0) => {
v_13 = __f0.clone();
r_14 = Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C1(v_13)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_14;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_rewrite_Sub_keys_e509b134_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Option_e247e6e2, mut a3: Tstd_Map_43abfc77) -> Tstrata_types_Result_335fe3b6 {
let mut t_0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_2: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut t_3: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut t_4: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_10: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_13: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_15: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_16: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut r_20: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut r_22: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
t_0 = k_std_map_entries_72a575c4(a3);
t_1 = k_std_map_empty_d25071cb();
t_2 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C0(t_1)) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.rewrite.Sub.keys");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_0[__nm_ix(t_5)].clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
v_8 = __f0.clone();
t_9 = t_4.f_0.clone();
t_10 = k_strata_kernel_rewrite_Sub_name_5656b156_u(a0.clone(), a1.clone(), t_9);
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_11 = __f0.clone();
t_12 = t_4.f_1.clone();
t_13 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a2.clone(), t_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_16 = k_std_map_insert_51512a07_u(t_15, v_8, v_11, v_14);
r_18 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C0(t_16)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_17 = __f0.clone();
r_18 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(v_17)) };
}
_ => {
__nm_trap();
}
}
}
r_20 = r_18;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_19 = __f0.clone();
r_20 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(v_19)) };
}
_ => {
__nm_trap();
}
}
}
r_22 = r_20;
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
v_21 = __f0.clone();
r_22 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(v_21)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_22;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_rewrite_Sub_name_5656b156_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId) -> Tstrata_types_Result_fda84735 {
let mut t_0: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_27: Arc<str> = Arc::<str>::from("");
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_30: u8 = 0u8;
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut v_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_46: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut v_61: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut v_68: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_69: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut v_76: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut v_83: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut v_90: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut v_97: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut v_104: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut v_111: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut v_118: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut v_125: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut v_132: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut v_139: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut v_146: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut v_153: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut v_160: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut v_167: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut v_174: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_175: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut v_182: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_183: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut v_190: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_191: Arc<str> = Arc::<str>::from("");
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut v_197: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut t_202: Arc<str> = Arc::<str>::from("");
let mut t_203: Arc<str> = Arc::<str>::from("");
let mut v_204: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_205: Arc<str> = Arc::<str>::from("");
let mut t_206: Arc<str> = Arc::<str>::from("");
let mut t_207: Arc<str> = Arc::<str>::from("");
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut v_211: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Arc<str> = Arc::<str>::from("");
let mut t_214: Arc<str> = Arc::<str>::from("");
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut t_216: Arc<str> = Arc::<str>::from("");
let mut t_217: Arc<str> = Arc::<str>::from("");
let mut v_218: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut v_225: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_226: Arc<str> = Arc::<str>::from("");
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut v_232: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_233: Arc<str> = Arc::<str>::from("");
let mut t_234: Arc<str> = Arc::<str>::from("");
let mut t_235: Arc<str> = Arc::<str>::from("");
let mut t_236: Arc<str> = Arc::<str>::from("");
let mut t_237: Arc<str> = Arc::<str>::from("");
let mut t_238: Arc<str> = Arc::<str>::from("");
let mut v_239: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Arc<str> = Arc::<str>::from("");
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut t_245: Arc<str> = Arc::<str>::from("");
let mut v_246: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_247: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_248: Arc<str> = Arc::<str>::from("");
let mut t_249: Arc<str> = Arc::<str>::from("");
let mut t_250: Arc<str> = Arc::<str>::from("");
let mut t_251: Arc<str> = Arc::<str>::from("");
let mut t_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Arc<str> = Arc::<str>::from("");
let mut v_254: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Arc<str> = Arc::<str>::from("");
let mut t_258: Arc<str> = Arc::<str>::from("");
let mut t_259: Arc<str> = Arc::<str>::from("");
let mut t_260: Arc<str> = Arc::<str>::from("");
let mut v_261: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_262: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_263: Arc<str> = Arc::<str>::from("");
let mut t_264: Arc<str> = Arc::<str>::from("");
let mut t_265: Arc<str> = Arc::<str>::from("");
let mut t_266: Arc<str> = Arc::<str>::from("");
let mut t_267: Arc<str> = Arc::<str>::from("");
let mut t_268: Arc<str> = Arc::<str>::from("");
let mut v_269: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_270: Arc<str> = Arc::<str>::from("");
let mut t_271: Arc<str> = Arc::<str>::from("");
let mut t_272: Arc<str> = Arc::<str>::from("");
let mut t_273: Arc<str> = Arc::<str>::from("");
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut t_275: Arc<str> = Arc::<str>::from("");
let mut v_276: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_277: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_278: Arc<str> = Arc::<str>::from("");
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Arc<str> = Arc::<str>::from("");
let mut t_282: Arc<str> = Arc::<str>::from("");
let mut t_283: Arc<str> = Arc::<str>::from("");
let mut v_284: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_285: Arc<str> = Arc::<str>::from("");
let mut t_286: Arc<str> = Arc::<str>::from("");
let mut t_287: Arc<str> = Arc::<str>::from("");
let mut t_288: Arc<str> = Arc::<str>::from("");
let mut t_289: Arc<str> = Arc::<str>::from("");
let mut t_290: Arc<str> = Arc::<str>::from("");
let mut v_291: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_292: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_293: Arc<str> = Arc::<str>::from("");
let mut t_294: Arc<str> = Arc::<str>::from("");
let mut t_295: Arc<str> = Arc::<str>::from("");
let mut t_296: Arc<str> = Arc::<str>::from("");
let mut t_297: Arc<str> = Arc::<str>::from("");
let mut t_298: Arc<str> = Arc::<str>::from("");
let mut v_299: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_300: Arc<str> = Arc::<str>::from("");
let mut t_301: Arc<str> = Arc::<str>::from("");
let mut t_302: Arc<str> = Arc::<str>::from("");
let mut t_303: Arc<str> = Arc::<str>::from("");
let mut t_304: Arc<str> = Arc::<str>::from("");
let mut t_305: Arc<str> = Arc::<str>::from("");
let mut v_306: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_307: u8 = 0u8;
let mut t_308: Arc<str> = Arc::<str>::from("");
let mut t_309: Arc<str> = Arc::<str>::from("");
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut t_311: Arc<str> = Arc::<str>::from("");
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut v_314: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_315: Arc<str> = Arc::<str>::from("");
let mut t_316: Arc<str> = Arc::<str>::from("");
let mut t_317: Arc<str> = Arc::<str>::from("");
let mut t_318: Arc<str> = Arc::<str>::from("");
let mut t_319: Arc<str> = Arc::<str>::from("");
let mut t_320: Arc<str> = Arc::<str>::from("");
let mut v_321: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_322: Arc<str> = Arc::<str>::from("");
let mut t_323: Arc<str> = Arc::<str>::from("");
let mut t_324: Arc<str> = Arc::<str>::from("");
let mut t_325: Arc<str> = Arc::<str>::from("");
let mut t_326: Arc<str> = Arc::<str>::from("");
let mut t_327: Arc<str> = Arc::<str>::from("");
let mut v_328: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_329: Arc<str> = Arc::<str>::from("");
let mut t_330: Arc<str> = Arc::<str>::from("");
let mut t_331: Arc<str> = Arc::<str>::from("");
let mut t_332: Arc<str> = Arc::<str>::from("");
let mut t_333: Arc<str> = Arc::<str>::from("");
let mut t_334: Arc<str> = Arc::<str>::from("");
let mut v_335: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_336: Arc<str> = Arc::<str>::from("");
let mut t_337: Arc<str> = Arc::<str>::from("");
let mut t_338: Arc<str> = Arc::<str>::from("");
let mut t_339: Arc<str> = Arc::<str>::from("");
let mut t_340: Arc<str> = Arc::<str>::from("");
let mut t_341: Arc<str> = Arc::<str>::from("");
let mut v_342: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_343: Arc<str> = Arc::<str>::from("");
let mut t_344: Arc<str> = Arc::<str>::from("");
let mut t_345: Arc<str> = Arc::<str>::from("");
let mut t_346: Arc<str> = Arc::<str>::from("");
let mut t_347: Arc<str> = Arc::<str>::from("");
let mut t_348: Arc<str> = Arc::<str>::from("");
let mut v_349: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_350: Arc<str> = Arc::<str>::from("");
let mut t_351: Arc<str> = Arc::<str>::from("");
let mut t_352: Arc<str> = Arc::<str>::from("");
let mut t_353: Arc<str> = Arc::<str>::from("");
let mut t_354: Arc<str> = Arc::<str>::from("");
let mut t_355: Arc<str> = Arc::<str>::from("");
let mut v_356: Arc<str> = Arc::<str>::from("");
let mut t_357: Arc<str> = Arc::<str>::from("");
let mut t_358: Arc<str> = Arc::<str>::from("");
let mut t_359: Arc<str> = Arc::<str>::from("");
let mut t_360: Arc<str> = Arc::<str>::from("");
let mut t_361: Arc<str> = Arc::<str>::from("");
let mut t_362: Arc<str> = Arc::<str>::from("");
let mut v_363: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_364: Arc<str> = Arc::<str>::from("");
let mut t_365: Arc<str> = Arc::<str>::from("");
let mut t_366: Arc<str> = Arc::<str>::from("");
let mut t_367: Arc<str> = Arc::<str>::from("");
let mut t_368: Arc<str> = Arc::<str>::from("");
let mut t_369: Arc<str> = Arc::<str>::from("");
let mut v_370: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_371: Arc<str> = Arc::<str>::from("");
let mut t_372: Arc<str> = Arc::<str>::from("");
let mut t_373: Arc<str> = Arc::<str>::from("");
let mut t_374: Arc<str> = Arc::<str>::from("");
let mut t_375: Arc<str> = Arc::<str>::from("");
let mut t_376: Arc<str> = Arc::<str>::from("");
let mut v_377: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_378: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_379: Arc<str> = Arc::<str>::from("");
let mut t_380: Arc<str> = Arc::<str>::from("");
let mut t_381: Arc<str> = Arc::<str>::from("");
let mut t_382: Arc<str> = Arc::<str>::from("");
let mut t_383: Arc<str> = Arc::<str>::from("");
let mut t_384: Arc<str> = Arc::<str>::from("");
let mut v_385: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_386: Arc<str> = Arc::<str>::from("");
let mut t_387: Arc<str> = Arc::<str>::from("");
let mut t_388: Arc<str> = Arc::<str>::from("");
let mut t_389: Arc<str> = Arc::<str>::from("");
let mut t_390: Arc<str> = Arc::<str>::from("");
let mut t_391: Arc<str> = Arc::<str>::from("");
let mut v_392: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_393: Arc<str> = Arc::<str>::from("");
let mut t_394: Arc<str> = Arc::<str>::from("");
let mut t_395: Arc<str> = Arc::<str>::from("");
let mut t_396: Arc<str> = Arc::<str>::from("");
let mut t_397: Arc<str> = Arc::<str>::from("");
let mut t_398: Arc<str> = Arc::<str>::from("");
let mut v_399: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_400: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_401: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_402: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_403: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_404: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_405: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_406: Arc<str> = Arc::<str>::from("");
let mut t_407: Arc<str> = Arc::<str>::from("");
let mut t_408: Arc<str> = Arc::<str>::from("");
let mut t_409: Arc<str> = Arc::<str>::from("");
let mut t_410: Arc<str> = Arc::<str>::from("");
let mut t_411: Arc<str> = Arc::<str>::from("");
let mut v_412: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_413: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_414: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_415: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_416: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_417: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_418: Arc<str> = Arc::<str>::from("");
let mut t_419: Arc<str> = Arc::<str>::from("");
let mut t_420: Arc<str> = Arc::<str>::from("");
let mut t_421: Arc<str> = Arc::<str>::from("");
let mut t_422: Arc<str> = Arc::<str>::from("");
let mut t_423: Arc<str> = Arc::<str>::from("");
let mut v_424: Arc<str> = Arc::<str>::from("");
let mut v_425: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_426: Arc<str> = Arc::<str>::from("");
let mut t_427: Arc<str> = Arc::<str>::from("");
let mut t_428: Arc<str> = Arc::<str>::from("");
let mut t_429: Arc<str> = Arc::<str>::from("");
let mut t_430: Arc<str> = Arc::<str>::from("");
let mut t_431: Arc<str> = Arc::<str>::from("");
let mut v_432: Arc<str> = Arc::<str>::from("");
let mut t_433: Arc<str> = Arc::<str>::from("");
let mut t_434: Arc<str> = Arc::<str>::from("");
let mut t_435: Arc<str> = Arc::<str>::from("");
let mut t_436: Arc<str> = Arc::<str>::from("");
let mut t_437: Arc<str> = Arc::<str>::from("");
let mut t_438: Arc<str> = Arc::<str>::from("");
let mut v_439: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_440: Arc<str> = Arc::<str>::from("");
let mut t_441: Arc<str> = Arc::<str>::from("");
let mut t_442: Arc<str> = Arc::<str>::from("");
let mut t_443: Arc<str> = Arc::<str>::from("");
let mut t_444: Arc<str> = Arc::<str>::from("");
let mut t_445: Arc<str> = Arc::<str>::from("");
let mut v_446: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_447: Arc<str> = Arc::<str>::from("");
let mut t_448: Arc<str> = Arc::<str>::from("");
let mut t_449: Arc<str> = Arc::<str>::from("");
let mut t_450: Arc<str> = Arc::<str>::from("");
let mut t_451: Arc<str> = Arc::<str>::from("");
let mut t_452: Arc<str> = Arc::<str>::from("");
let mut v_453: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_454: Arc<str> = Arc::<str>::from("");
let mut t_455: Arc<str> = Arc::<str>::from("");
let mut t_456: Arc<str> = Arc::<str>::from("");
let mut t_457: Arc<str> = Arc::<str>::from("");
let mut t_458: Arc<str> = Arc::<str>::from("");
let mut t_459: Arc<str> = Arc::<str>::from("");
let mut v_460: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_461: Arc<str> = Arc::<str>::from("");
let mut t_462: Arc<str> = Arc::<str>::from("");
let mut t_463: Arc<str> = Arc::<str>::from("");
let mut t_464: Arc<str> = Arc::<str>::from("");
let mut t_465: Arc<str> = Arc::<str>::from("");
let mut t_466: Arc<str> = Arc::<str>::from("");
let mut r_467: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut r_468: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
t_0 = k_strata_kernel_rewrite_Sub_cell_e41aa3ff(a0.clone());
t_1 = t_0.f_0.clone();
t_2 = k_strata_types_ObjectTypeId_eq_ee014195_u(a1.clone(), t_1);
t_3 = ((t_2) ^ (1u8));
t_4 = t_0.f_1.clone();
t_5 = k_strata_types_FieldId_eq_929a38f5_u(a2.clone(), t_4);
t_6 = ((t_5) ^ (1u8));
t_7 = ((t_3) | (t_6));
if (t_7) != 0 {
r_468 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C0(a2)) };
} else {
t_8 = a0.f_0.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
t_11 = a1.f_0.clone();
t_12 = a2.f_0.clone();
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_14 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_13));
t_15 = __nm_cat(&*(t_11), &*(t_14));
t_16 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_15));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_16)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
t_19 = a1.f_0.clone();
t_20 = a2.f_0.clone();
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_22 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_21));
t_23 = __nm_cat(&*(t_19), &*(t_22));
t_24 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_23));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_24)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
v_27 = __f2.clone();
v_28 = __f3.clone();
v_29 = __f4.clone();
v_30 = __f5.clone();
t_31 = a1.f_0.clone();
t_32 = a2.f_0.clone();
t_33 = __nm_cat(&*(t_32), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_34 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_33));
t_35 = __nm_cat(&*(t_31), &*(t_34));
t_36 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_35));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_36)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
t_39 = a1.f_0.clone();
t_40 = a2.f_0.clone();
t_41 = __nm_cat(&*(t_40), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_42 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_41));
t_43 = __nm_cat(&*(t_39), &*(t_42));
t_44 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_43));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_44)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
t_47 = a1.f_0.clone();
t_48 = a2.f_0.clone();
t_49 = __nm_cat(&*(t_48), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_50 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_49));
t_51 = __nm_cat(&*(t_47), &*(t_50));
t_52 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_51));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_52)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
t_55 = a1.f_0.clone();
t_56 = a2.f_0.clone();
t_57 = __nm_cat(&*(t_56), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_58 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_57));
t_59 = __nm_cat(&*(t_55), &*(t_58));
t_60 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_59));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_60)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_61 = __f0.clone();
t_62 = a1.f_0.clone();
t_63 = a2.f_0.clone();
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_65 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_64));
t_66 = __nm_cat(&*(t_62), &*(t_65));
t_67 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_66));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_67)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
t_70 = a1.f_0.clone();
t_71 = a2.f_0.clone();
t_72 = __nm_cat(&*(t_71), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_73 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_72));
t_74 = __nm_cat(&*(t_70), &*(t_73));
t_75 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_74));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_75)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_76 = __f0.clone();
t_77 = a1.f_0.clone();
t_78 = a2.f_0.clone();
t_79 = __nm_cat(&*(t_78), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_80 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_79));
t_81 = __nm_cat(&*(t_77), &*(t_80));
t_82 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_81));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_82)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_83 = __f0.clone();
t_84 = a1.f_0.clone();
t_85 = a2.f_0.clone();
t_86 = __nm_cat(&*(t_85), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_87 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_86));
t_88 = __nm_cat(&*(t_84), &*(t_87));
t_89 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_88));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_89)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_90 = __f0.clone();
t_91 = a1.f_0.clone();
t_92 = a2.f_0.clone();
t_93 = __nm_cat(&*(t_92), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_94 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_93));
t_95 = __nm_cat(&*(t_91), &*(t_94));
t_96 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_95));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_96)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_97 = __f0.clone();
t_98 = a1.f_0.clone();
t_99 = a2.f_0.clone();
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_101 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_100));
t_102 = __nm_cat(&*(t_98), &*(t_101));
t_103 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_102));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_103)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_104 = __f0.clone();
t_105 = a1.f_0.clone();
t_106 = a2.f_0.clone();
t_107 = __nm_cat(&*(t_106), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_108 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_107));
t_109 = __nm_cat(&*(t_105), &*(t_108));
t_110 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_109));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_110)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_111 = __f0.clone();
t_112 = a1.f_0.clone();
t_113 = a2.f_0.clone();
t_114 = __nm_cat(&*(t_113), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_115 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_114));
t_116 = __nm_cat(&*(t_112), &*(t_115));
t_117 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_116));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_117)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_118 = __f0.clone();
t_119 = a1.f_0.clone();
t_120 = a2.f_0.clone();
t_121 = __nm_cat(&*(t_120), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_122 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_121));
t_123 = __nm_cat(&*(t_119), &*(t_122));
t_124 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_123));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_124)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_125 = __f0.clone();
t_126 = a1.f_0.clone();
t_127 = a2.f_0.clone();
t_128 = __nm_cat(&*(t_127), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_129 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_128));
t_130 = __nm_cat(&*(t_126), &*(t_129));
t_131 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_130));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_131)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_132 = __f0.clone();
t_133 = a1.f_0.clone();
t_134 = a2.f_0.clone();
t_135 = __nm_cat(&*(t_134), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_136 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_135));
t_137 = __nm_cat(&*(t_133), &*(t_136));
t_138 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_137));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_138)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_139 = __f0.clone();
t_140 = a1.f_0.clone();
t_141 = a2.f_0.clone();
t_142 = __nm_cat(&*(t_141), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_143 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_142));
t_144 = __nm_cat(&*(t_140), &*(t_143));
t_145 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_144));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_145)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_146 = __f0.clone();
t_147 = a1.f_0.clone();
t_148 = a2.f_0.clone();
t_149 = __nm_cat(&*(t_148), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_150 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_149));
t_151 = __nm_cat(&*(t_147), &*(t_150));
t_152 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_151));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_152)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_153 = __f0.clone();
t_154 = a1.f_0.clone();
t_155 = a2.f_0.clone();
t_156 = __nm_cat(&*(t_155), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_157 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_156));
t_158 = __nm_cat(&*(t_154), &*(t_157));
t_159 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_158));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_159)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_160 = __f0.clone();
t_161 = a1.f_0.clone();
t_162 = a2.f_0.clone();
t_163 = __nm_cat(&*(t_162), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_164 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_163));
t_165 = __nm_cat(&*(t_161), &*(t_164));
t_166 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_165));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_166)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_167 = __f0.clone();
t_168 = a1.f_0.clone();
t_169 = a2.f_0.clone();
t_170 = __nm_cat(&*(t_169), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_171 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_170));
t_172 = __nm_cat(&*(t_168), &*(t_171));
t_173 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_172));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_173)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_174 = __f0.clone();
v_175 = __f1.clone();
t_176 = a1.f_0.clone();
t_177 = a2.f_0.clone();
t_178 = __nm_cat(&*(t_177), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_179 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_178));
t_180 = __nm_cat(&*(t_176), &*(t_179));
t_181 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_180));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_181)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_182 = __f0.clone();
v_183 = __f1.clone();
t_184 = a1.f_0.clone();
t_185 = a2.f_0.clone();
t_186 = __nm_cat(&*(t_185), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_187 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_186));
t_188 = __nm_cat(&*(t_184), &*(t_187));
t_189 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_188));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_189)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_190 = __f0.clone();
t_191 = a1.f_0.clone();
t_192 = a2.f_0.clone();
t_193 = __nm_cat(&*(t_192), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_194 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_193));
t_195 = __nm_cat(&*(t_191), &*(t_194));
t_196 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_195));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_196)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_197 = __f0.clone();
t_198 = a1.f_0.clone();
t_199 = a2.f_0.clone();
t_200 = __nm_cat(&*(t_199), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_201 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_200));
t_202 = __nm_cat(&*(t_198), &*(t_201));
t_203 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_202));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_203)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_204 = __f0.clone();
t_205 = a1.f_0.clone();
t_206 = a2.f_0.clone();
t_207 = __nm_cat(&*(t_206), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_208 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_207));
t_209 = __nm_cat(&*(t_205), &*(t_208));
t_210 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_209));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_210)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_211 = __f0.clone();
t_212 = a1.f_0.clone();
t_213 = a2.f_0.clone();
t_214 = __nm_cat(&*(t_213), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_215 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_214));
t_216 = __nm_cat(&*(t_212), &*(t_215));
t_217 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_216));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_217)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_218 = __f0.clone();
t_219 = a1.f_0.clone();
t_220 = a2.f_0.clone();
t_221 = __nm_cat(&*(t_220), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_222 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_221));
t_223 = __nm_cat(&*(t_219), &*(t_222));
t_224 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_223));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_224)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_225 = __f0.clone();
t_226 = a1.f_0.clone();
t_227 = a2.f_0.clone();
t_228 = __nm_cat(&*(t_227), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_229 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_228));
t_230 = __nm_cat(&*(t_226), &*(t_229));
t_231 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_230));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_231)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_232 = __f0.clone();
t_233 = a1.f_0.clone();
t_234 = a2.f_0.clone();
t_235 = __nm_cat(&*(t_234), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_236 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_235));
t_237 = __nm_cat(&*(t_233), &*(t_236));
t_238 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_237));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_238)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_239 = __f0.clone();
t_240 = a1.f_0.clone();
t_241 = a2.f_0.clone();
t_242 = __nm_cat(&*(t_241), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_243 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_242));
t_244 = __nm_cat(&*(t_240), &*(t_243));
t_245 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_244));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_245)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_246 = __f0.clone();
v_247 = __f1.clone();
t_248 = a1.f_0.clone();
t_249 = a2.f_0.clone();
t_250 = __nm_cat(&*(t_249), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_251 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_250));
t_252 = __nm_cat(&*(t_248), &*(t_251));
t_253 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_252));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_253)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_254 = __f0.clone();
t_255 = a1.f_0.clone();
t_256 = a2.f_0.clone();
t_257 = __nm_cat(&*(t_256), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_258 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_257));
t_259 = __nm_cat(&*(t_255), &*(t_258));
t_260 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_259));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_260)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_261 = __f0.clone();
v_262 = __f1.clone();
t_263 = a1.f_0.clone();
t_264 = a2.f_0.clone();
t_265 = __nm_cat(&*(t_264), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_266 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_265));
t_267 = __nm_cat(&*(t_263), &*(t_266));
t_268 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_267));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_268)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_269 = __f0.clone();
t_270 = a1.f_0.clone();
t_271 = a2.f_0.clone();
t_272 = __nm_cat(&*(t_271), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_273 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_272));
t_274 = __nm_cat(&*(t_270), &*(t_273));
t_275 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_274));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_275)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_276 = __f0.clone();
v_277 = __f1.clone();
t_278 = a1.f_0.clone();
t_279 = a2.f_0.clone();
t_280 = __nm_cat(&*(t_279), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_281 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_280));
t_282 = __nm_cat(&*(t_278), &*(t_281));
t_283 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_282));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_283)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_284 = __f0.clone();
t_285 = a1.f_0.clone();
t_286 = a2.f_0.clone();
t_287 = __nm_cat(&*(t_286), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_288 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_287));
t_289 = __nm_cat(&*(t_285), &*(t_288));
t_290 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_289));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_290)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_291 = __f0.clone();
v_292 = __f1.clone();
t_293 = a1.f_0.clone();
t_294 = a2.f_0.clone();
t_295 = __nm_cat(&*(t_294), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_296 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_295));
t_297 = __nm_cat(&*(t_293), &*(t_296));
t_298 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_297));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_298)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_299 = __f0.clone();
t_300 = a1.f_0.clone();
t_301 = a2.f_0.clone();
t_302 = __nm_cat(&*(t_301), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_303 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_302));
t_304 = __nm_cat(&*(t_300), &*(t_303));
t_305 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_304));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_305)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_306 = __f0.clone();
v_307 = __f1.clone();
t_308 = a1.f_0.clone();
t_309 = a2.f_0.clone();
t_310 = __nm_cat(&*(t_309), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_311 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_310));
t_312 = __nm_cat(&*(t_308), &*(t_311));
t_313 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_312));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_313)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_314 = __f0.clone();
t_315 = a1.f_0.clone();
t_316 = a2.f_0.clone();
t_317 = __nm_cat(&*(t_316), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_318 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_317));
t_319 = __nm_cat(&*(t_315), &*(t_318));
t_320 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_319));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_320)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_321 = __f0.clone();
t_322 = a1.f_0.clone();
t_323 = a2.f_0.clone();
t_324 = __nm_cat(&*(t_323), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_325 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_324));
t_326 = __nm_cat(&*(t_322), &*(t_325));
t_327 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_326));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_327)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_328 = __f0.clone();
t_329 = a1.f_0.clone();
t_330 = a2.f_0.clone();
t_331 = __nm_cat(&*(t_330), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_332 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_331));
t_333 = __nm_cat(&*(t_329), &*(t_332));
t_334 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_333));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_334)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_335 = __f0.clone();
t_336 = a1.f_0.clone();
t_337 = a2.f_0.clone();
t_338 = __nm_cat(&*(t_337), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_339 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_338));
t_340 = __nm_cat(&*(t_336), &*(t_339));
t_341 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_340));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_341)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_342 = __f0.clone();
t_343 = a1.f_0.clone();
t_344 = a2.f_0.clone();
t_345 = __nm_cat(&*(t_344), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_346 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_345));
t_347 = __nm_cat(&*(t_343), &*(t_346));
t_348 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_347));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_348)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_349 = __f0.clone();
t_350 = a1.f_0.clone();
t_351 = a2.f_0.clone();
t_352 = __nm_cat(&*(t_351), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_353 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_352));
t_354 = __nm_cat(&*(t_350), &*(t_353));
t_355 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_354));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_355)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_356 = __f0.clone();
t_357 = a1.f_0.clone();
t_358 = a2.f_0.clone();
t_359 = __nm_cat(&*(t_358), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_360 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_359));
t_361 = __nm_cat(&*(t_357), &*(t_360));
t_362 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_361));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_362)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_363 = __f0.clone();
t_364 = a1.f_0.clone();
t_365 = a2.f_0.clone();
t_366 = __nm_cat(&*(t_365), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_367 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_366));
t_368 = __nm_cat(&*(t_364), &*(t_367));
t_369 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_368));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_369)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_370 = __f0.clone();
t_371 = a1.f_0.clone();
t_372 = a2.f_0.clone();
t_373 = __nm_cat(&*(t_372), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_374 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_373));
t_375 = __nm_cat(&*(t_371), &*(t_374));
t_376 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_375));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_376)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_377 = __f0.clone();
v_378 = __f1.clone();
t_379 = a1.f_0.clone();
t_380 = a2.f_0.clone();
t_381 = __nm_cat(&*(t_380), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_382 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_381));
t_383 = __nm_cat(&*(t_379), &*(t_382));
t_384 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_383));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_384)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_385 = __f0.clone();
t_386 = a1.f_0.clone();
t_387 = a2.f_0.clone();
t_388 = __nm_cat(&*(t_387), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_389 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_388));
t_390 = __nm_cat(&*(t_386), &*(t_389));
t_391 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_390));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_391)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_392 = __f0.clone();
t_393 = a1.f_0.clone();
t_394 = a2.f_0.clone();
t_395 = __nm_cat(&*(t_394), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_396 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_395));
t_397 = __nm_cat(&*(t_393), &*(t_396));
t_398 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_397));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_398)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_399 = __f0.clone();
v_400 = __f1.clone();
v_401 = __f2.clone();
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C0(v_401)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_402 = __f0.clone();
v_403 = __f1.clone();
v_404 = __f2.clone();
v_405 = __f3.clone();
t_406 = a1.f_0.clone();
t_407 = a2.f_0.clone();
t_408 = __nm_cat(&*(t_407), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_409 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_408));
t_410 = __nm_cat(&*(t_406), &*(t_409));
t_411 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_410));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_411)) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_412 = __f0.clone();
v_413 = __f1.clone();
v_414 = __f2.clone();
v_415 = __f3.clone();
v_416 = __f4.clone();
v_417 = __f5.clone();
t_418 = a1.f_0.clone();
t_419 = a2.f_0.clone();
t_420 = __nm_cat(&*(t_419), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_421 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_420));
t_422 = __nm_cat(&*(t_418), &*(t_421));
t_423 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_422));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_423)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_424 = __f0.clone();
v_425 = __f1.clone();
t_426 = a1.f_0.clone();
t_427 = a2.f_0.clone();
t_428 = __nm_cat(&*(t_427), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_429 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_428));
t_430 = __nm_cat(&*(t_426), &*(t_429));
t_431 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_430));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_431)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_432 = __f0.clone();
t_433 = a1.f_0.clone();
t_434 = a2.f_0.clone();
t_435 = __nm_cat(&*(t_434), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_436 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_435));
t_437 = __nm_cat(&*(t_433), &*(t_436));
t_438 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_437));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_438)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_439 = __f0.clone();
t_440 = a1.f_0.clone();
t_441 = a2.f_0.clone();
t_442 = __nm_cat(&*(t_441), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_443 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_442));
t_444 = __nm_cat(&*(t_440), &*(t_443));
t_445 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_444));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_445)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_446 = __f0.clone();
t_447 = a1.f_0.clone();
t_448 = a2.f_0.clone();
t_449 = __nm_cat(&*(t_448), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_450 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_449));
t_451 = __nm_cat(&*(t_447), &*(t_450));
t_452 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_451));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_452)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_453 = __f0.clone();
t_454 = a1.f_0.clone();
t_455 = a2.f_0.clone();
t_456 = __nm_cat(&*(t_455), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_457 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_456));
t_458 = __nm_cat(&*(t_454), &*(t_457));
t_459 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_458));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_459)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_460 = __f0.clone();
t_461 = a1.f_0.clone();
t_462 = a2.f_0.clone();
t_463 = __nm_cat(&*(t_462), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_464 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_463));
t_465 = __nm_cat(&*(t_461), &*(t_464));
t_466 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_465));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_466)) };
}
_ => {
__nm_trap();
}
}
}
r_468 = r_467;
}
return r_468;
}

pub fn k_strata_kernel_rewrite_Sub_names_354c63c7_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstrata_types_ObjectTypeId, mut a2: Arc<Vec<Tstrata_types_FieldId>>) -> Tstrata_types_Result_45087c4d {
let mut t_0: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut t_2: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut t_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut r_14: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
t_1 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C0(t_0)) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a2.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.rewrite.Sub.names");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a2[__nm_ix(t_4)].clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
v_7 = __f0.clone();
t_8 = k_strata_kernel_rewrite_Sub_name_5656b156_u(a0.clone(), a1.clone(), t_3);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_9 = __f0.clone();
t_10 = { let mut __t = v_7; let __v = v_9; __nm_push("strata.kernel.rewrite.Sub.names", &mut __t, __v); __t };
r_12 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C0(t_10)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_11 = __f0.clone();
r_12 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(v_11)) };
}
_ => {
__nm_trap();
}
}
}
r_14 = r_12;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
v_13 = __f0.clone();
r_14 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(v_13)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_14;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut a2: Tstd_Option_28e54c83) -> Tstrata_types_Result_9f986ba3 {
let mut t_0: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut r_6: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut r_7: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_0 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
r_7 = Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C0(t_0)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_3 = __f0.clone();
t_4 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(v_3)) };
r_6 = Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C0(t_4)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_5 = __f0.clone();
r_6 = Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C1(v_5)) };
}
_ => {
__nm_trap();
}
}
}
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

pub fn k_strata_kernel_rewrite_Sub_text_a353f413_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstrata_types_ObjectTypeId, mut a2: Arc<str>) -> Tstrata_types_Result_bf59562b {
let mut t_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut r_5: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
t_0 = Tstrata_types_FieldId { f_0: a2 };
t_1 = k_strata_kernel_rewrite_Sub_name_5656b156_u(a0, a1, t_0);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_2 = __f0.clone();
t_3 = v_2.f_0.clone();
r_5 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_3)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_4 = __f0.clone();
r_5 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_rewrite_Sub_var_2c295283_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstrata_types_Scope, mut a2: Arc<str>) -> Tstrata_types_Result_51e0da99 {
let mut t_0: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_6: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_12: u8 = 0u8;
let mut t_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_21: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_23: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_25: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_26: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_29: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_30: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_46: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_52: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_54: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_62: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_64: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_66: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_68: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_70: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_72: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_74: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_75: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_76: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_77: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_80: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_82: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_87: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_92: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_94: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_98: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_99: u8 = 0u8;
let mut t_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_101: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_103: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_105: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_108: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_109: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_112: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_115: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_116: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_117: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_118: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_119: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_120: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_121: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_123: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_124: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_125: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_128: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_131: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_132: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_133: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_134: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_135: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_136: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_137: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_138: Tstrata_kernel_rewrite_Read = Tstrata_kernel_rewrite_Read::__nm_zero();
let mut v_139: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_140: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_141: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_142: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_146: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_148: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_149: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_150: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_151: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_152: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_153: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_154: Arc<str> = Arc::<str>::from("");
let mut v_155: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_156: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_159: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_160: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_161: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_162: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_163: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_164: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_165: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_166: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_167: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
t_0 = a0.f_0.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_3)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
t_6 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_6)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
v_10 = __f3.clone();
v_11 = __f4.clone();
v_12 = __f5.clone();
t_13 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_13)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
t_16 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_16)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
t_19 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_19)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
t_22 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_22)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_23 = __f0.clone();
t_24 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_24)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
t_27 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_27)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_28 = __f0.clone();
t_29 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_29)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_30 = __f0.clone();
t_31 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_31)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_32 = __f0.clone();
t_33 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_33)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_34 = __f0.clone();
t_35 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_35)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_36 = __f0.clone();
t_37 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_37)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_38 = __f0.clone();
t_39 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_39)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_40 = __f0.clone();
t_41 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_41)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_42 = __f0.clone();
t_43 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_43)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_44 = __f0.clone();
t_45 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_45)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_46 = __f0.clone();
t_47 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_47)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_48 = __f0.clone();
t_49 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_49)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_50 = __f0.clone();
t_51 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_51)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_52 = __f0.clone();
t_53 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_53)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_54 = __f0.clone();
t_55 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_55)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
t_58 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_58)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
t_61 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_61)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_62 = __f0.clone();
t_63 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_63)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_64 = __f0.clone();
t_65 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_65)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_66 = __f0.clone();
t_67 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_67)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_68 = __f0.clone();
t_69 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_69)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_70 = __f0.clone();
t_71 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_71)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_72 = __f0.clone();
t_73 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_73)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_74 = __f0.clone();
t_75 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_75)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_76 = __f0.clone();
t_77 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_77)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
t_80 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_80)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_81 = __f0.clone();
t_82 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_82)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
t_85 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_85)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_86 = __f0.clone();
t_87 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_87)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
t_90 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_90)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_91 = __f0.clone();
t_92 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_92)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_93 = __f0.clone();
v_94 = __f1.clone();
t_95 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_95)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_96 = __f0.clone();
t_97 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_97)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_98 = __f0.clone();
v_99 = __f1.clone();
t_100 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_100)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_101 = __f0.clone();
t_102 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_102)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_103 = __f0.clone();
t_104 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_104)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_105 = __f0.clone();
t_106 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_106)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_107 = __f0.clone();
t_108 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_108)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_109 = __f0.clone();
t_110 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_110)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_111 = __f0.clone();
t_112 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_112)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_113 = __f0.clone();
t_114 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_114)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_115 = __f0.clone();
t_116 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_116)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_117 = __f0.clone();
t_118 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_118)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_119 = __f0.clone();
v_120 = __f1.clone();
t_121 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_121)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_122 = __f0.clone();
t_123 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_123)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_124 = __f0.clone();
t_125 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_125)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_126 = __f0.clone();
v_127 = __f1.clone();
v_128 = __f2.clone();
t_129 = v_128.f_0.clone();
t_130 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, t_129)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_130)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_131 = __f0.clone();
v_132 = __f1.clone();
v_133 = __f2.clone();
v_134 = __f3.clone();
t_135 = a0.f_0.clone();
t_136 = a0.f_1.clone();
t_137 = Tstrata_types_FieldId { f_0: a2.clone() };
t_138 = k_strata_kernel_rewrite_cell_sub_d8b381f3_u(t_135, t_136, v_131, t_137);
{ let __nm_s = t_138;
match &*__nm_s.v {
__nm_Tstrata_kernel_rewrite_Read::C0(__f0) => {
v_139 = __f0.clone();
t_140 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_146 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_140)) };
}
__nm_Tstrata_kernel_rewrite_Read::C1(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
t_143 = v_133.f_0.clone();
t_144 = v_134.f_0.clone();
t_145 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(a1, t_143, t_144)) };
r_146 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_145)) };
}
_ => {
__nm_trap();
}
}
}
r_167 = r_146;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_147 = __f0.clone();
v_148 = __f1.clone();
v_149 = __f2.clone();
v_150 = __f3.clone();
v_151 = __f4.clone();
v_152 = __f5.clone();
t_153 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_153)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_154 = __f0.clone();
v_155 = __f1.clone();
t_156 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_156)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_157 = __f0.clone();
t_158 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_158)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_159 = __f0.clone();
t_160 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_160)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_161 = __f0.clone();
t_162 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_162)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_163 = __f0.clone();
t_164 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_164)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_165 = __f0.clone();
t_166 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_166)) };
}
_ => {
__nm_trap();
}
}
}
return r_167;
}

pub fn k_strata_kernel_rewrite_automation_base_1bd62740_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_WorkflowId) -> Tstd_Option_e247e6e2 {
let mut t_0: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut v_1: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_2: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_5: Tstd_Tuple2_54c62a41 = Tstd_Tuple2_54c62a41::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_10: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_18: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_19: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_20: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_21: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut v_22: Arc<str> = Arc::<str>::from("");
let mut v_23: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut r_24: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_26: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut r_27: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut r_28: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut x_29: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_30: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_31: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut t_35: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_36: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_37: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_41: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
t_0 = a0.f_10.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_28 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_1 = __f0.clone();
t_2 = k_std_map_entries_df1ad85a(v_1);
t_3 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.rewrite.automation_base");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_9 = t_5.f_1.clone();
t_10 = t_9.f_3.clone();
t_11 = k_strata_types_WorkflowId_eq_48098d37_u(t_10, a1.clone());
if (t_11) != 0 {
t_12 = t_9.f_1.clone();
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_13 = __f0.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_13)) };
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_14)) };
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_16 = __f0.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_16)) };
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_17 = __f0.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_18 = __f0.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_19 = __f0.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_20 = __f0.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_21 = __f0.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_22 = __f0.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_23 = __f0.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_24;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_26 = t_4;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_25 = __f0.clone();
r_26 = { let mut __t = t_4; let __v = v_25; __nm_push("strata.kernel.rewrite.automation_base", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_27 = r_26;
} else {
r_27 = t_4;
}
t_4 = r_27;
t_6 = (t_6).wrapping_add(1u64);
}
r_28 = t_4;
}
_ => {
__nm_trap();
}
}
}
x_29 = r_28;
t_30 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_31 = k_std_set_of_array_d9fc5f50_u(t_30, x_29.clone());
t_32 = k_std_set_size_6b6855a1(t_31);
t_33 = Big::S(1i64);
t_34 = __nm_beq(t_32, t_33);
if (t_34) != 0 {
t_35 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_36 = k_std_set_of_array_d9fc5f50_u(t_35, x_29);
t_37 = k_std_set_elements_f0e6db89(t_36);
t_38 = Big::S(0i64);
t_39 = __nm_bofu((((t_37.len() as u64)) as u128));
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (__nm_ble(t_39, t_38.clone())))) != 0 {
__nm_fail("strata.kernel.rewrite.automation_base", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_40 = t_37[__nm_ix(((__nm_btos(t_38)) as u64))].clone();
r_41 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_40)) };
} else {
r_41 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
return r_41;
}

pub fn k_strata_kernel_rewrite_cell_sub_d8b381f3_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_FieldId) -> Tstrata_kernel_rewrite_Read {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_5: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_11: u8 = 0u8;
let mut t_12: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_15: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_18: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_21: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_22: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_23: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_24: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_26: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_27: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_28: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_29: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_30: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_31: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_32: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_33: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_34: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_35: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_36: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_37: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_38: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_39: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_40: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_41: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_42: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_43: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_44: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_45: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_46: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_47: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_48: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_49: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_50: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_51: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_52: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_53: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_54: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_57: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_60: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_61: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_62: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_63: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_64: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_65: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_66: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_67: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_68: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_69: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_70: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_71: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_72: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_73: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_74: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_75: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_76: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_79: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_81: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_84: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_86: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_88: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_89: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_91: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_94: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_96: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: u8 = 0u8;
let mut t_99: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_100: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_101: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_102: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_103: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_104: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_105: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_106: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_107: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_108: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_109: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_110: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_111: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_114: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_115: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_116: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_117: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_119: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_120: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_121: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_122: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_123: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_124: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_128: u8 = 0u8;
let mut t_129: u8 = 0u8;
let mut t_130: u8 = 0u8;
let mut t_131: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_132: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_133: Tstrata_kernel_rewrite_Read = Tstrata_kernel_rewrite_Read::__nm_zero();
let mut v_134: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_135: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_136: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_137: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_138: u8 = 0u8;
let mut t_139: u8 = 0u8;
let mut t_140: u8 = 0u8;
let mut t_141: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_142: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_144: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_145: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_146: Tstrata_kernel_rewrite_Read = Tstrata_kernel_rewrite_Read::__nm_zero();
let mut t_147: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_148: Tstrata_kernel_rewrite_Read = Tstrata_kernel_rewrite_Read::__nm_zero();
let mut v_149: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_150: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_151: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_152: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_153: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_154: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_155: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_156: Arc<str> = Arc::<str>::from("");
let mut v_157: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_158: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_161: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_162: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_163: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_164: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_165: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_166: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_167: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_168: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_169: Tstrata_kernel_rewrite_Read = Tstrata_kernel_rewrite_Read::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_2)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
t_5 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_5)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
v_9 = __f3.clone();
v_10 = __f4.clone();
v_11 = __f5.clone();
t_12 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_12)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
t_15 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_15)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
t_18 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_18)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
t_21 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_21)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_22 = __f0.clone();
t_23 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_23)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
t_26 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_26)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_27 = __f0.clone();
t_28 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_28)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_29 = __f0.clone();
t_30 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_30)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_31 = __f0.clone();
t_32 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_32)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_33 = __f0.clone();
t_34 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_34)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_35 = __f0.clone();
t_36 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_36)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_37 = __f0.clone();
t_38 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_38)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_39 = __f0.clone();
t_40 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_40)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_41 = __f0.clone();
t_42 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_42)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_43 = __f0.clone();
t_44 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_44)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_45 = __f0.clone();
t_46 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_46)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_47 = __f0.clone();
t_48 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_48)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_49 = __f0.clone();
t_50 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_50)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_51 = __f0.clone();
t_52 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_52)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_53 = __f0.clone();
t_54 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_54)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
t_57 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_57)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
t_60 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_60)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_61 = __f0.clone();
t_62 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_62)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_63 = __f0.clone();
t_64 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_64)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_65 = __f0.clone();
t_66 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_66)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_67 = __f0.clone();
t_68 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_68)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_69 = __f0.clone();
t_70 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_70)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_71 = __f0.clone();
t_72 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_72)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_73 = __f0.clone();
t_74 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_74)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_75 = __f0.clone();
t_76 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_76)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
t_79 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_79)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_80 = __f0.clone();
t_81 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_81)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
t_84 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_84)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_85 = __f0.clone();
t_86 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_86)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_87 = __f0.clone();
v_88 = __f1.clone();
t_89 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_89)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_90 = __f0.clone();
t_91 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_91)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
t_94 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_94)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_95 = __f0.clone();
t_96 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_96)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
t_99 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_99)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_100 = __f0.clone();
t_101 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_101)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_102 = __f0.clone();
t_103 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_103)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_104 = __f0.clone();
t_105 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_105)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_106 = __f0.clone();
t_107 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_107)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_108 = __f0.clone();
t_109 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_109)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_110 = __f0.clone();
t_111 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_111)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_112 = __f0.clone();
t_113 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_113)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_114 = __f0.clone();
t_115 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_115)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_116 = __f0.clone();
t_117 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_117)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_118 = __f0.clone();
v_119 = __f1.clone();
t_120 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_120)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_121 = __f0.clone();
t_122 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_122)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_123 = __f0.clone();
t_124 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_124)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_125 = __f0.clone();
v_126 = __f1.clone();
v_127 = __f2.clone();
t_128 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_125.clone(), a2.clone());
t_129 = k_strata_types_FieldId_eq_929a38f5_u(v_126, a3.clone());
t_130 = ((t_128) & (t_129));
if (t_130) != 0 {
t_131 = Tstd_Tuple2_8f02d251 { f_0: v_125, f_1: v_127 };
r_133 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_131)) };
} else {
t_132 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_133 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_132)) };
}
r_169 = r_133;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
v_136 = __f2.clone();
v_137 = __f3.clone();
t_138 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_134.clone(), a2.clone());
t_139 = k_strata_types_FieldId_eq_929a38f5_u(v_135, a3.clone());
t_140 = ((t_138) & (t_139));
if (t_140) != 0 {
t_141 = k_strata_kernel_rewrite_reached_63eaa4d7_u(a1, v_134.clone(), v_136.clone());
{ let __nm_s = t_141;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_142 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_146 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_142)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_143 = __f0.clone();
t_144 = Tstd_Tuple2_8f02d251 { f_0: v_134, f_1: v_136 };
t_145 = Tstd_Tuple2_8f02d251 { f_0: v_143, f_1: v_137 };
r_146 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C1(t_144, t_145)) };
}
_ => {
__nm_trap();
}
}
}
r_148 = r_146;
} else {
t_147 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_148 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_147)) };
}
r_169 = r_148;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_149 = __f0.clone();
v_150 = __f1.clone();
v_151 = __f2.clone();
v_152 = __f3.clone();
v_153 = __f4.clone();
v_154 = __f5.clone();
t_155 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_155)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_156 = __f0.clone();
v_157 = __f1.clone();
t_158 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_158)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_159 = __f0.clone();
t_160 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_160)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_161 = __f0.clone();
t_162 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_162)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_163 = __f0.clone();
t_164 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_164)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_165 = __f0.clone();
t_166 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_166)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_167 = __f0.clone();
t_168 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_168)) };
}
_ => {
__nm_trap();
}
}
}
return r_169;
}

pub fn k_strata_kernel_rewrite_check_2872f9ec_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Tstrata_types_Result_6525f067 {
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
let mut t_75: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_76: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_77: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut v_80: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_81: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_82: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_83: u8 = 0u8;
let mut t_84: u8 = 0u8;
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: u8 = 0u8;
let mut t_91: u8 = 0u8;
let mut t_92: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_93: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_94: u8 = 0u8;
let mut t_95: u8 = 0u8;
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut r_102: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_103: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_104: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_105: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_106: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_107: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_108: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_109: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_110: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_111: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut v_114: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_115: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_116: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_117: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut v_123: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_124: u8 = 0u8;
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut v_136: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_137: u8 = 0u8;
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_147: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_148: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut v_151: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_152: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_153: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_154: u8 = 0u8;
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_162: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_163: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut r_164: u8 = 0u8;
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut t_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: u8 = 0u8;
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_188: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_189: u8 = 0u8;
let mut t_190: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_191: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut r_192: u8 = 0u8;
let mut t_193: u8 = 0u8;
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut r_201: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_202: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_203: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_204: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_205: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_206: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_207: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_208: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_209: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_210: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_211: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_212: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_213: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_214: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_215: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_216: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_217: Arc<str> = Arc::<str>::from("");
let mut v_218: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_219: Arc<str> = Arc::<str>::from("");
let mut v_220: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_221: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_222: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_223: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_224: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
v_7 = __f3.clone();
v_8 = __f4.clone();
v_9 = __f5.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_16 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_19 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_20 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_21 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_22 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_23 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_24 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_25 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_26 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_27 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_28 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_29 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_30 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_31 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_32 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_37 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_38 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_39 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_40 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_41 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_42 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_43 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_44 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_47 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_50 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_53 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_56 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_59 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_60 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_61 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_62 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_63 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_64 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_65 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_66 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_67 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_70 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_71 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
v_74 = __f2.clone();
t_75 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_76 = a1.f_1.clone();
t_77 = k_std_map_get_72d7be2b_u(t_75, t_76, v_72.clone());
{ let __nm_s = t_77;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_78 = v_72.f_0.clone();
t_79 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_78));
r_104 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_79)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_80 = __f0.clone();
t_81 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_82 = v_80.f_2.clone();
t_83 = k_std_map_has_e02d1ba1_u(t_81, t_82, v_73.clone());
t_84 = ((t_83) ^ (1u8));
if (t_84) != 0 {
t_85 = v_72.f_0.clone();
t_86 = v_73.f_0.clone();
t_87 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_86));
t_88 = __nm_cat(&*(t_85), &*(t_87));
t_89 = __nm_cat(&*(Arc::<str>::from("no field ")), &*(t_88));
r_103 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_89)) };
} else {
t_90 = k_strata_types_FieldId_eq_929a38f5_u(v_73, v_74.clone());
t_91 = ((t_90) ^ (1u8));
t_92 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_93 = v_80.f_2.clone();
t_94 = k_std_map_has_e02d1ba1_u(t_92, t_93, v_74.clone());
t_95 = ((t_91) & (t_94));
if (t_95) != 0 {
t_96 = v_72.f_0.clone();
t_97 = v_74.f_0.clone();
t_98 = __nm_cat(&*(t_97), &*(Arc::<str>::from(" exists")));
t_99 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_98));
t_100 = __nm_cat(&*(t_96), &*(t_99));
t_101 = __nm_cat(&*(Arc::<str>::from("field ")), &*(t_100));
r_102 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_101)) };
} else {
r_102 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
r_103 = r_102;
}
r_104 = r_103;
}
_ => {
__nm_trap();
}
}
}
r_224 = r_104;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_105 = __f0.clone();
v_106 = __f1.clone();
v_107 = __f2.clone();
v_108 = __f3.clone();
t_109 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_110 = a1.f_1.clone();
t_111 = k_std_map_get_72d7be2b_u(t_109, t_110, v_105.clone());
{ let __nm_s = t_111;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_112 = v_105.f_0.clone();
t_113 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_112));
r_210 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_113)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_114 = __f0.clone();
t_115 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_116 = v_114.f_2.clone();
t_117 = k_std_map_get_57f6cd71_u(t_115, t_116, v_106.clone());
{ let __nm_s = t_117;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_118 = v_105.f_0.clone();
t_119 = v_106.f_0.clone();
t_120 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_119));
t_121 = __nm_cat(&*(t_118), &*(t_120));
t_122 = __nm_cat(&*(Arc::<str>::from("no field ")), &*(t_121));
r_209 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_122)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_123 = __f0.clone();
t_124 = k_strata_types_FieldId_eq_929a38f5_u(v_106.clone(), v_107.clone());
if (t_124) != 0 {
t_125 = v_105.f_0.clone();
t_126 = v_106.f_0.clone();
t_127 = __nm_cat(&*(t_126), &*(Arc::<str>::from(" cannot move along itself")));
t_128 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_127));
t_129 = __nm_cat(&*(t_125), &*(t_128));
r_208 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_129)) };
} else {
t_130 = k_strata_kernel_rewrite_reached_63eaa4d7_u(a1.clone(), v_105.clone(), v_107.clone());
{ let __nm_s = t_130;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_131 = v_105.f_0.clone();
t_132 = v_107.f_0.clone();
t_133 = __nm_cat(&*(t_132), &*(Arc::<str>::from(" is not a reference to one record of another object type")));
t_134 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_133));
t_135 = __nm_cat(&*(t_131), &*(t_134));
r_207 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_135)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_136 = __f0.clone();
t_137 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_136.clone(), v_105.clone());
if (t_137) != 0 {
t_138 = v_105.f_0.clone();
t_139 = v_107.f_0.clone();
t_140 = v_105.f_0.clone();
t_141 = __nm_cat(&*(t_140), &*(Arc::<str>::from(", the type it moves from")));
t_142 = __nm_cat(&*(Arc::<str>::from(" points at ")), &*(t_141));
t_143 = __nm_cat(&*(t_139), &*(t_142));
t_144 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_143));
t_145 = __nm_cat(&*(t_138), &*(t_144));
r_206 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_145)) };
} else {
t_146 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_147 = a1.f_1.clone();
t_148 = k_std_map_get_72d7be2b_u(t_146, t_147, v_136.clone());
{ let __nm_s = t_148;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_149 = v_136.f_0.clone();
t_150 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_149));
r_205 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_150)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_151 = __f0.clone();
t_152 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_153 = v_151.f_2.clone();
t_154 = k_std_map_has_e02d1ba1_u(t_152, t_153, v_108.clone());
if (t_154) != 0 {
t_155 = v_136.f_0.clone();
t_156 = v_108.f_0.clone();
t_157 = __nm_cat(&*(t_156), &*(Arc::<str>::from(" exists")));
t_158 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_157));
t_159 = __nm_cat(&*(t_155), &*(t_158));
t_160 = __nm_cat(&*(Arc::<str>::from("field ")), &*(t_159));
r_204 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_160)) };
} else {
t_161 = v_123.f_2.clone();
t_162 = k_strata_kernel_types_FieldType_ref_target_01044950(t_161);
{ let __nm_s = t_162;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_164 = 0u8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_163 = __f0.clone();
r_164 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_164) != 0 {
t_165 = v_105.f_0.clone();
t_166 = v_106.f_0.clone();
t_167 = v_136.f_0.clone();
t_168 = v_108.f_0.clone();
t_169 = __nm_cat(&*(t_168), &*(Arc::<str>::from(" in one step")));
t_170 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_169));
t_171 = __nm_cat(&*(t_167), &*(t_170));
t_172 = __nm_cat(&*(Arc::<str>::from(" is a reference; a read through it cannot be followed to ")), &*(t_171));
t_173 = __nm_cat(&*(t_166), &*(t_172));
t_174 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_173));
t_175 = __nm_cat(&*(t_165), &*(t_174));
r_203 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_175)) };
} else {
t_176 = v_123.f_4.clone();
if (t_176) != 0 {
t_177 = v_105.f_0.clone();
t_178 = v_106.f_0.clone();
t_179 = v_105.f_0.clone();
t_180 = v_136.f_0.clone();
t_181 = __nm_cat(&*(Arc::<str>::from(", which it is not among the records of ")), &*(t_180));
t_182 = __nm_cat(&*(t_179), &*(t_181));
t_183 = __nm_cat(&*(Arc::<str>::from(" is unique among the records of ")), &*(t_182));
t_184 = __nm_cat(&*(t_178), &*(t_183));
t_185 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_184));
t_186 = __nm_cat(&*(t_177), &*(t_185));
r_202 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_186)) };
} else {
t_187 = v_123.f_6.clone();
{ let __nm_s = t_187;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_189 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_188 = __f0.clone();
r_189 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_190 = v_123.f_7.clone();
{ let __nm_s = t_190;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_192 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_191 = __f0.clone();
r_192 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_193 = ((r_189) | (r_192));
if (t_193) != 0 {
t_194 = v_105.f_0.clone();
t_195 = v_106.f_0.clone();
t_196 = v_105.f_0.clone();
t_197 = __nm_cat(&*(Arc::<str>::from(" carries a read rule or personal data declared over ")), &*(t_196));
t_198 = __nm_cat(&*(t_195), &*(t_197));
t_199 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_198));
t_200 = __nm_cat(&*(t_194), &*(t_199));
r_201 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_200)) };
} else {
r_201 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
r_202 = r_201;
}
r_203 = r_202;
}
r_204 = r_203;
}
r_205 = r_204;
}
_ => {
__nm_trap();
}
}
}
r_206 = r_205;
}
r_207 = r_206;
}
_ => {
__nm_trap();
}
}
}
r_208 = r_207;
}
r_209 = r_208;
}
_ => {
__nm_trap();
}
}
}
r_210 = r_209;
}
_ => {
__nm_trap();
}
}
}
r_224 = r_210;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_211 = __f0.clone();
v_212 = __f1.clone();
v_213 = __f2.clone();
v_214 = __f3.clone();
v_215 = __f4.clone();
v_216 = __f5.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_217 = __f0.clone();
v_218 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_219 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_220 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_221 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_222 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_223 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
_ => {
__nm_trap();
}
}
}
return r_224;
}

pub fn k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Set_af8caed9) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut x_0: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_52: Arc<dyn Fn(Tstd_Tuple2_be592a6f) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>>> = (Arc::new(|_p0: Tstd_Tuple2_be592a6f| -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_be592a6f) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>>>);
let mut t_53: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_54: Tstd_Tuple2_be592a6f = Tstd_Tuple2_be592a6f::__nm_zero();
x_0 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a0);
t_52 = { let __c0 = x_0; (Arc::new(move |_a0: Tstd_Tuple2_be592a6f| -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> { k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_be592a6f) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>>>) };
t_53 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
t_54 = Tstd_Tuple2_be592a6f { f_0: a1, f_1: t_53 };
return (&*(t_52))(t_54);
}

pub fn k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u_l_1(mut cp_2: Tstrata_kernel_dependencies_DependencyGraph, mut a0: Tstd_Tuple2_be592a6f) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut t_3: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_24: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_25: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_27: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut t_31: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut r_32: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_33: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_34: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_35: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_36: Tstd_Tuple2_be592a6f = Tstd_Tuple2_be592a6f::__nm_zero();
let mut t_37: Tstd_Tuple2_be592a6f = Tstd_Tuple2_be592a6f::__nm_zero();
let mut t_38: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut t_42: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_43: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_44: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_45: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_47: Tstd_Tuple2_be592a6f = Tstd_Tuple2_be592a6f::__nm_zero();
let mut t_48: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_49: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_50: Tstd_Tuple2_be592a6f = Tstd_Tuple2_be592a6f::__nm_zero();
let mut r_51: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut slf: Arc<dyn Fn(Tstd_Tuple2_be592a6f) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>>> = (Arc::new(|_p0: Tstd_Tuple2_be592a6f| -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_be592a6f) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>>>);
slf = { let __c0 = cp_2.clone(); (Arc::new(move |_a0: Tstd_Tuple2_be592a6f| -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> { k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_be592a6f) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>>>) };
t_3 = a0.f_0.clone();
t_4 = k_std_set_size_103f45ab(t_3);
t_5 = Big::S(0i64);
t_6 = __nm_beq(t_4, t_5);
if (t_6) != 0 {
r_51 = a0.f_1.clone();
} else {
t_24 = { let __c0 = cp_2.f_0.clone(); let __c1 = a0.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u_l_7(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_25 = a0.f_0.clone();
t_26 = k_std_set_elements_1e0e2f82(t_25);
x_27 = k_std_array_filter_c2822460_u(t_24, t_26);
t_28 = __nm_bofu((((x_27.len() as u64)) as u128));
t_29 = Big::S(0i64);
t_30 = __nm_beq(t_28, t_29);
if (t_30) != 0 {
t_31 = a0.f_0.clone();
r_32 = k_std_set_elements_1e0e2f82(t_31);
} else {
r_32 = x_27;
}
x_33 = r_32;
t_34 = a0.f_0.clone();
t_35 = a0.f_1.clone();
t_36 = Tstd_Tuple2_be592a6f { f_0: t_34, f_1: t_35 };
t_37 = t_36;
t_39 = 0u64;
t_40 = (x_33.len() as u64);
'l_L_41: loop {
__nm_tick("strata.kernel.rewrite.in_dependency_order");
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = x_33[__nm_ix(t_39)].clone();
t_42 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_43 = t_37.f_0.clone();
t_44 = k_std_set_remove_878118dc_u(t_42, t_43, t_38.clone());
t_45 = t_37.f_1.clone();
t_46 = { let mut __t = t_45; let __v = t_38; __nm_push("strata.kernel.rewrite.in_dependency_order", &mut __t, __v); __t };
t_37 = Tstd_Tuple2_be592a6f { f_0: t_44, f_1: t_46 };
t_39 = (t_39).wrapping_add(1u64);
}
x_47 = t_37;
t_48 = x_47.f_0.clone();
t_49 = x_47.f_1.clone();
t_50 = Tstd_Tuple2_be592a6f { f_0: t_48, f_1: t_49 };
r_51 = (&*(slf))(t_50);
}
return r_51;
}

pub fn k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u_l_12(mut cp_14: Tstd_Set_af8caed9, mut cp_17: Tstrata_kernel_dependencies_DependentId, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_13: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_18: u8 = 0u8;
t_13 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_15 = k_std_set_has_e18df56a_u(t_13, cp_14, a0.clone());
t_16 = ((t_15) ^ (1u8));
t_18 = k_strata_kernel_dependencies_DependentId_e_fda2d344_u(a0, cp_17);
return ((t_16) | (t_18));
}

pub fn k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u_l_7(mut cp_9: Tstd_Map_b4bd2290, mut cp_19: Tstd_Set_af8caed9, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_8: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_10: Tstd_Option_4c40ffcd = Tstd_Option_4c40ffcd::__nm_zero();
let mut v_11: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_20: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_21: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut r_23: u8 = 0u8;
t_8 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_10 = k_std_map_get_38f59e90_u(t_8, cp_9, a0.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_4c40ffcd::C0 => {
r_23 = 1u8;
}
__nm_Tstd_Option_4c40ffcd::C1(__f0) => {
v_11 = __f0.clone();
t_20 = { let __c0 = cp_19; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u_l_12(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_21 = v_11.f_2.clone();
t_22 = k_std_set_elements_1e0e2f82(t_21);
r_23 = k_std_array_all_30c02516_u(t_20, t_22);
}
_ => {
__nm_trap();
}
}
}
return r_23;
}

pub fn k_strata_kernel_rewrite_is_rewriting_185c9bca(mut a0: Tstrata_types_SchemaChange) -> u8 {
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
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
v_77 = __f2.clone();
v_78 = __f3.clone();
r_92 = 1u8;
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

pub fn k_strata_kernel_rewrite_moved_def_4230bcf2_u(mut a0: Tstrata_types_FieldDef, mut a1: Tstrata_types_FieldId) -> Tstrata_types_FieldDef {
return Tstrata_types_FieldDef { f_0: a1, ..a0 };
}

pub fn k_strata_kernel_rewrite_new_cells_04ff42d5(mut a0: Tstrata_types_SchemaChange) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Tstd_Tuple2_8f02d251>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<Vec<Tstd_Tuple2_8f02d251>> { k_strata_kernel_rewrite_new_cells_04ff42d5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Tstd_Tuple2_8f02d251>>>) };
}

pub fn k_strata_kernel_rewrite_new_cells_04ff42d5_l_0(mut cp_1: Tstrata_types_SchemaChange, mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstd_Tuple2_8f02d251>> {
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_11: u8 = 0u8;
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_18: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_19: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_20: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_21: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_22: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_23: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_24: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_25: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_26: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_27: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_28: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_29: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_30: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_31: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_32: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_33: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_34: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_39: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_40: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_41: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_42: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_43: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_44: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_45: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_46: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_47: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_48: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: u8 = 0u8;
let mut v_61: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_62: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_63: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_64: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_65: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_66: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_67: Arc<str> = Arc::<str>::from("");
let mut v_68: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_69: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_75: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_76: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_77: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_78: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_82: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_83: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_85: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_86: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_87: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_90: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_92: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_93: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_94: Arc<str> = Arc::<str>::from("");
let mut v_95: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_96: Arc<str> = Arc::<str>::from("");
let mut v_97: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_98: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_99: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_100: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_101: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
v_9 = __f3.clone();
v_10 = __f4.clone();
v_11 = __f5.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_18 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_21 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_22 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_23 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_24 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_25 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_26 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_27 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_28 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_29 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_30 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_31 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_32 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_33 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_34 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_39 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_40 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_41 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_42 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_43 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_44 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_45 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_46 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_49 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_52 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_55 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_58 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_61 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_62 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_63 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_64 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_65 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_66 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_67 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_68 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_69 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_70 = __f0.clone();
v_71 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_72 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_73 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
v_76 = __f2.clone();
t_77 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_78 = Tstd_Tuple2_8f02d251 { f_0: v_74, f_1: v_76 };
r_101 = { let mut __t = t_77; let __v = t_78; __nm_push("strata.kernel.rewrite.new_cells", &mut __t, __v); __t };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
v_81 = __f2.clone();
v_82 = __f3.clone();
t_83 = k_strata_kernel_rewrite_reached_63eaa4d7_u(a0, v_79, v_81);
{ let __nm_s = t_83;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_87 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_84 = __f0.clone();
t_85 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_86 = Tstd_Tuple2_8f02d251 { f_0: v_84, f_1: v_82 };
r_87 = { let mut __t = t_85; let __v = t_86; __nm_push("strata.kernel.rewrite.new_cells", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_87;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
v_90 = __f2.clone();
v_91 = __f3.clone();
v_92 = __f4.clone();
v_93 = __f5.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_94 = __f0.clone();
v_95 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_96 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_97 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_98 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_99 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_100 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
_ => {
__nm_trap();
}
}
}
return r_101;
}

pub fn k_strata_kernel_rewrite_new_cells_04ff42d5_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Arc<Vec<Tstd_Tuple2_8f02d251>> {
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
let mut t_75: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_76: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_81: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_83: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_84: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_85: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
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
let mut r_99: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
v_7 = __f3.clone();
v_8 = __f4.clone();
v_9 = __f5.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_16 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_19 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_20 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_21 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_22 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_23 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_24 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_25 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_26 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_27 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_28 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_29 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_30 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_31 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_32 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_37 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_38 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_39 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_40 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_41 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_42 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_43 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_44 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_47 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_50 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_53 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_56 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_59 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_60 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_61 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_62 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_63 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_64 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_65 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_66 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_67 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_70 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_71 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
v_74 = __f2.clone();
t_75 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_76 = Tstd_Tuple2_8f02d251 { f_0: v_72, f_1: v_74 };
r_99 = { let mut __t = t_75; let __v = t_76; __nm_push("strata.kernel.rewrite.new_cells", &mut __t, __v); __t };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
v_79 = __f2.clone();
v_80 = __f3.clone();
t_81 = k_strata_kernel_rewrite_reached_63eaa4d7_u(a1, v_77, v_79);
{ let __nm_s = t_81;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_85 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_82 = __f0.clone();
t_83 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_84 = Tstd_Tuple2_8f02d251 { f_0: v_82, f_1: v_80 };
r_85 = { let mut __t = t_83; let __v = t_84; __nm_push("strata.kernel.rewrite.new_cells", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_99 = r_85;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
v_88 = __f2.clone();
v_89 = __f3.clone();
v_90 = __f4.clone();
v_91 = __f5.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_94 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_95 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_96 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_97 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_98 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
_ => {
__nm_trap();
}
}
}
return r_99;
}

pub fn k_strata_kernel_rewrite_reached_63eaa4d7_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId) -> Tstd_Option_e247e6e2 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_6: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_7: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_8: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_9: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_10: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_13: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_14: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_15: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_16: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = k_std_map_get_72d7be2b_u(t_0, t_1, a1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_16 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_3 = __f0.clone();
t_4 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_5 = v_3.f_2.clone();
t_6 = k_std_map_get_57f6cd71_u(t_4, t_5, a2);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_15 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_7 = __f0.clone();
t_8 = v_7.f_2.clone();
t_9 = k_strata_kernel_types_FieldType_ref_target_01044950(t_8);
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_14 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_10 = __f0.clone();
t_11 = v_10.f_2.clone();
if (t_11) != 0 {
r_13 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
} else {
t_12 = v_10.f_0.clone();
r_13 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_12)) };
}
r_14 = r_13;
}
_ => {
__nm_trap();
}
}
}
r_15 = r_14;
}
_ => {
__nm_trap();
}
}
}
r_16 = r_15;
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Tstd_Tuple2_5af82ece {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Result_af8d8444 = Tstrata_types_Result_af8d8444::__nm_zero();
let mut t_4: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_5: u8 = 0u8;
let mut x_6: Tstrata_kernel_rewrite_Sub = Tstrata_kernel_rewrite_Sub::__nm_zero();
let mut t_7: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_ViewDef>> = Arc::new(Vec::new());
let mut t_9: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_QueryDef>> = Arc::new(Vec::new());
let mut t_11: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_13: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_15: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_16: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_17: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_18: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_19: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_20: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_21: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_25: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_types_ConstraintDef>> = Arc::new(Vec::new());
let mut t_27: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_29: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_30: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_31: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_32: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut v_36: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_37: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_39: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_40: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_41: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut t_45: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_46: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_47: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_49: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_53: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_54: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_55: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_56: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_57: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_58: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_59: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_60: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_61: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_62: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_63: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_64: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_65: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_66: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_67: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_69: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_70: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_71: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_72: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_73: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_74: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_75: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_76: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_80: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut r_84: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut r_85: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_86: Arc<str> = Arc::<str>::from("");
let mut r_87: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_88: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_89: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_90: u64 = 0u64;
let mut t_91: u64 = 0u64;
let mut v_93: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_94: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_97: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_98: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_100: u8 = 0u8;
let mut t_101: u8 = 0u8;
let mut t_102: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_103: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_104: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_105: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_106: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_107: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_108: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_109: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_110: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_111: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_112: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_113: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_114: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_115: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_116: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_117: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_118: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_119: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_120: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_121: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_122: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_123: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_124: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_126: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_127: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_128: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_129: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_130: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_131: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_132: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_133: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_136: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_137: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut r_141: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut r_142: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_143: Arc<str> = Arc::<str>::from("");
let mut r_144: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_145: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_146: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_147: u64 = 0u64;
let mut t_148: u64 = 0u64;
let mut v_150: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_151: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_152: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_153: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_154: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_155: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_156: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_157: u8 = 0u8;
let mut t_158: u8 = 0u8;
let mut t_159: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_160: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_161: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_162: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_163: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_164: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_165: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_166: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_167: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_168: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_169: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_170: Tstd_Option_67697896 = Tstd_Option_67697896::__nm_zero();
let mut v_171: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_172: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_173: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_174: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut r_175: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_176: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_177: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_178: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_179: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_180: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_181: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_182: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_183: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_184: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_185: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_186: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_187: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_188: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_189: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_190: Arc<str> = Arc::<str>::from("");
let mut t_191: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_192: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_193: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut r_197: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_198: Arc<str> = Arc::<str>::from("");
let mut r_199: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut x_200: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_201: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut v_202: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_203: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
let mut t_204: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_205: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_206: u64 = 0u64;
let mut t_207: u64 = 0u64;
let mut v_209: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_210: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_211: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_212: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut v_213: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_214: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_215: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_216: u8 = 0u8;
let mut t_217: u8 = 0u8;
let mut t_218: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_219: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_220: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_221: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_222: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_223: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_224: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_225: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_226: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut v_227: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut x_228: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_229: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_230: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_231: Tstd_Option_6ec737ea = Tstd_Option_6ec737ea::__nm_zero();
let mut v_232: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_233: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_234: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_235: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut r_236: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut r_237: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_238: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_239: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_240: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_241: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_242: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_243: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_244: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_245: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_246: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_247: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_248: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_249: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_250: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_251: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_254: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_255: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Arc<str> = Arc::<str>::from("");
let mut t_258: Arc<str> = Arc::<str>::from("");
let mut r_259: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_260: Arc<str> = Arc::<str>::from("");
let mut r_261: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut r_262: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_263: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_264: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_265: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_266: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_267: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_268: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_269: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_270: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_271: Arc<str> = Arc::<str>::from("");
let mut r_272: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_273: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_274: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_275: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_276: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_277: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_278: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_279: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_280: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_281: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_282: Arc<str> = Arc::<str>::from("");
let mut r_283: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_284: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_285: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_286: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_287: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_288: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_289: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_290: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut v_291: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_292: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_293: Arc<str> = Arc::<str>::from("");
let mut r_294: Tstrata_types_Result_b0cdcc13 = Tstrata_types_Result_b0cdcc13::__nm_zero();
let mut r_295: Tstrata_types_Result_b0cdcc13 = Tstrata_types_Result_b0cdcc13::__nm_zero();
let mut v_296: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_297: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_298: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut v_299: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_300: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_301: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_302: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_303: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_304: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_305: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_306: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_307: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_308: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_309: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_310: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_311: Arc<str> = Arc::<str>::from("");
let mut r_312: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_313: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_314: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_315: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_316: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_317: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_318: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_319: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_320: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_321: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_322: Arc<str> = Arc::<str>::from("");
let mut r_323: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_324: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_325: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_326: Arc<str> = Arc::<str>::from("");
let mut t_327: Arc<str> = Arc::<str>::from("");
let mut t_328: Arc<str> = Arc::<str>::from("");
let mut t_329: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_330: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_331: Tstd_Option_95a49c0d = Tstd_Option_95a49c0d::__nm_zero();
let mut t_332: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_333: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut v_334: Arc<str> = Arc::<str>::from("");
let mut r_335: Tstrata_types_Result_af4f4cf7 = Tstrata_types_Result_af4f4cf7::__nm_zero();
let mut v_336: Arc<str> = Arc::<str>::from("");
let mut r_337: Tstrata_types_Result_af4f4cf7 = Tstrata_types_Result_af4f4cf7::__nm_zero();
let mut v_338: Arc<str> = Arc::<str>::from("");
let mut r_339: Tstrata_types_Result_af4f4cf7 = Tstrata_types_Result_af4f4cf7::__nm_zero();
let mut r_340: Tstrata_types_Result_af4f4cf7 = Tstrata_types_Result_af4f4cf7::__nm_zero();
let mut v_341: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_342: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_343: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_344: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_345: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut t_346: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_347: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_348: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_349: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_350: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_351: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_352: u32 = 0u32;
let mut t_353: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut t_354: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_355: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_356: Arc<str> = Arc::<str>::from("");
let mut r_357: Tstrata_types_Result_a483b3ec = Tstrata_types_Result_a483b3ec::__nm_zero();
let mut r_358: Tstrata_types_Result_a483b3ec = Tstrata_types_Result_a483b3ec::__nm_zero();
let mut r_359: Tstrata_types_Result_a483b3ec = Tstrata_types_Result_a483b3ec::__nm_zero();
let mut v_360: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_361: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_362: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_363: u8 = 0u8;
let mut t_364: u8 = 0u8;
let mut t_365: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_366: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_367: u8 = 0u8;
let mut t_368: u8 = 0u8;
let mut t_369: u8 = 0u8;
let mut t_370: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_371: Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_FieldId>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8>>);
let mut t_372: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_373: u8 = 0u8;
let mut t_374: u8 = 0u8;
let mut t_375: u8 = 0u8;
let mut t_376: Arc<dyn Fn(Tstrata_types_PublicationDef) -> Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8>> = (Arc::new(|_p0: Tstrata_types_PublicationDef| -> Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PublicationDef) -> Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8>>);
let mut t_377: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_378: u8 = 0u8;
let mut t_379: u8 = 0u8;
let mut t_380: u8 = 0u8;
let mut t_381: Arc<dyn Fn(Tstrata_types_RetentionRule) -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8>> = (Arc::new(|_p0: Tstrata_types_RetentionRule| -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RetentionRule) -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8>>);
let mut t_382: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_383: u8 = 0u8;
let mut t_384: u8 = 0u8;
let mut t_385: u8 = 0u8;
let mut t_386: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_387: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_388: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_389: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_390: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_391: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_392: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_393: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_394: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_395: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_396: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_397: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_398: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_399: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_400: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_401: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_402: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_403: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_404: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_405: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_406: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_407: Arc<str> = Arc::<str>::from("");
let mut t_408: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_409: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_410: Arc<str> = Arc::<str>::from("");
let mut t_411: Arc<str> = Arc::<str>::from("");
let mut t_412: Arc<str> = Arc::<str>::from("");
let mut r_413: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_414: Arc<str> = Arc::<str>::from("");
let mut t_415: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_416: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_417: Arc<str> = Arc::<str>::from("");
let mut t_418: Arc<str> = Arc::<str>::from("");
let mut t_419: Arc<str> = Arc::<str>::from("");
let mut r_420: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_421: Arc<str> = Arc::<str>::from("");
let mut t_422: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_423: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_424: Arc<str> = Arc::<str>::from("");
let mut t_425: Arc<str> = Arc::<str>::from("");
let mut t_426: Arc<str> = Arc::<str>::from("");
let mut r_427: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_428: Arc<str> = Arc::<str>::from("");
let mut t_429: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_430: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_431: Arc<str> = Arc::<str>::from("");
let mut t_432: Arc<str> = Arc::<str>::from("");
let mut t_433: Arc<str> = Arc::<str>::from("");
let mut r_434: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_435: Arc<str> = Arc::<str>::from("");
let mut t_436: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_437: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_438: Arc<str> = Arc::<str>::from("");
let mut t_439: Arc<str> = Arc::<str>::from("");
let mut t_440: Arc<str> = Arc::<str>::from("");
let mut r_441: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_442: Arc<str> = Arc::<str>::from("");
let mut r_443: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_444: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_445: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_446: u64 = 0u64;
let mut t_447: u64 = 0u64;
let mut v_449: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_450: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_451: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_452: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_453: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_454: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut v_455: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_456: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_457: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_458: u8 = 0u8;
let mut t_459: u8 = 0u8;
let mut t_460: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_461: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_462: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_463: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_464: Tstd_Option_827ff9e5 = Tstd_Option_827ff9e5::__nm_zero();
let mut v_465: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_466: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_467: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_468: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut r_469: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_470: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_471: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_472: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_473: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_474: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_475: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_476: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_477: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_478: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_479: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_480: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_481: Arc<str> = Arc::<str>::from("");
let mut t_482: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_483: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_484: Arc<str> = Arc::<str>::from("");
let mut t_485: Arc<str> = Arc::<str>::from("");
let mut t_486: Arc<str> = Arc::<str>::from("");
let mut r_487: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_488: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_489: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_490: Arc<str> = Arc::<str>::from("");
let mut r_491: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_492: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_493: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_494: u64 = 0u64;
let mut t_495: u64 = 0u64;
let mut v_497: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_498: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_499: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_500: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_501: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_502: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_503: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_504: Tstrata_types_Result_68a988c6 = Tstrata_types_Result_68a988c6::__nm_zero();
let mut t_505: Tstrata_types_Result_68a988c6 = Tstrata_types_Result_68a988c6::__nm_zero();
let mut t_506: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_507: u64 = 0u64;
let mut t_508: u64 = 0u64;
let mut v_510: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_511: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_512: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_513: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_514: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut v_515: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_516: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_517: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_518: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_519: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_520: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut v_521: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_522: Arc<str> = Arc::<str>::from("");
let mut t_523: Arc<str> = Arc::<str>::from("");
let mut t_524: Arc<str> = Arc::<str>::from("");
let mut t_525: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_526: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut v_527: Arc<str> = Arc::<str>::from("");
let mut r_528: Tstrata_types_Result_68a988c6 = Tstrata_types_Result_68a988c6::__nm_zero();
let mut v_529: Arc<str> = Arc::<str>::from("");
let mut r_530: Tstrata_types_Result_68a988c6 = Tstrata_types_Result_68a988c6::__nm_zero();
let mut v_531: Arc<str> = Arc::<str>::from("");
let mut r_532: Tstrata_types_Result_68a988c6 = Tstrata_types_Result_68a988c6::__nm_zero();
let mut v_533: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_534: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_535: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_536: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_537: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_538: u8 = 0u8;
let mut t_539: u8 = 0u8;
let mut t_540: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_541: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_542: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_543: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_544: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_545: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_546: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_547: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_548: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_549: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_550: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_551: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_552: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_553: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_554: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_555: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_556: Arc<str> = Arc::<str>::from("");
let mut t_557: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_558: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_559: Arc<str> = Arc::<str>::from("");
let mut t_560: Arc<str> = Arc::<str>::from("");
let mut t_561: Arc<str> = Arc::<str>::from("");
let mut r_562: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_563: Arc<str> = Arc::<str>::from("");
let mut t_564: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_565: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_566: Arc<str> = Arc::<str>::from("");
let mut t_567: Arc<str> = Arc::<str>::from("");
let mut t_568: Arc<str> = Arc::<str>::from("");
let mut r_569: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_570: Arc<str> = Arc::<str>::from("");
let mut r_571: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_572: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_573: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_574: u64 = 0u64;
let mut t_575: u64 = 0u64;
let mut v_577: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_578: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_579: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_580: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_581: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut v_582: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_583: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_584: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_585: Tstrata_types_Result_0debdeea = Tstrata_types_Result_0debdeea::__nm_zero();
let mut t_586: Tstrata_types_Result_0debdeea = Tstrata_types_Result_0debdeea::__nm_zero();
let mut t_587: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_588: u64 = 0u64;
let mut t_589: u64 = 0u64;
let mut v_591: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_592: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_593: Arc<str> = Arc::<str>::from("");
let mut t_594: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_595: Arc<str> = Arc::<str>::from("");
let mut t_596: u8 = 0u8;
let mut t_597: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_598: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut v_599: Arc<str> = Arc::<str>::from("");
let mut r_600: Tstrata_types_Result_0debdeea = Tstrata_types_Result_0debdeea::__nm_zero();
let mut v_601: Arc<str> = Arc::<str>::from("");
let mut r_602: Tstrata_types_Result_0debdeea = Tstrata_types_Result_0debdeea::__nm_zero();
let mut v_603: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_604: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_605: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut v_606: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_607: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_608: Tstrata_types_Result_5a91c367 = Tstrata_types_Result_5a91c367::__nm_zero();
let mut t_609: Tstrata_types_Result_5a91c367 = Tstrata_types_Result_5a91c367::__nm_zero();
let mut t_610: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_611: u64 = 0u64;
let mut t_612: u64 = 0u64;
let mut v_614: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_615: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_616: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_617: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_618: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_619: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_620: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_621: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_622: Arc<str> = Arc::<str>::from("");
let mut r_623: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_624: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_625: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_626: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_627: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_628: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_629: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_630: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_631: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_632: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_633: Arc<str> = Arc::<str>::from("");
let mut r_634: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_635: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_636: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_637: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_638: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_639: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_640: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_641: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_642: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_643: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_644: Arc<str> = Arc::<str>::from("");
let mut r_645: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_646: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_647: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_648: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_649: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_650: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_651: u8 = 0u8;
let mut t_652: u32 = 0u32;
let mut t_653: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_654: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut t_655: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_656: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut v_657: Arc<str> = Arc::<str>::from("");
let mut r_658: Tstrata_types_Result_5a91c367 = Tstrata_types_Result_5a91c367::__nm_zero();
let mut v_659: Arc<str> = Arc::<str>::from("");
let mut r_660: Tstrata_types_Result_5a91c367 = Tstrata_types_Result_5a91c367::__nm_zero();
let mut v_661: Arc<str> = Arc::<str>::from("");
let mut r_662: Tstrata_types_Result_5a91c367 = Tstrata_types_Result_5a91c367::__nm_zero();
let mut v_663: Arc<str> = Arc::<str>::from("");
let mut r_664: Tstrata_types_Result_5a91c367 = Tstrata_types_Result_5a91c367::__nm_zero();
let mut v_665: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_666: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut v_667: Arc<str> = Arc::<str>::from("");
let mut r_668: Tstrata_types_Result_358e0e88 = Tstrata_types_Result_358e0e88::__nm_zero();
let mut r_669: Tstrata_types_Result_358e0e88 = Tstrata_types_Result_358e0e88::__nm_zero();
let mut v_670: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_671: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_672: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_673: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_674: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_675: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut v_676: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_677: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_678: Arc<str> = Arc::<str>::from("");
let mut r_679: Tstrata_types_Result_b0cdcc13 = Tstrata_types_Result_b0cdcc13::__nm_zero();
let mut r_680: Tstrata_types_Result_b0cdcc13 = Tstrata_types_Result_b0cdcc13::__nm_zero();
let mut v_681: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_682: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_683: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_684: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_685: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_686: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut x_687: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_688: u8 = 0u8;
let mut t_689: u8 = 0u8;
let mut t_690: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_691: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_692: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_693: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_694: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_695: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_696: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_697: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_698: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_699: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_700: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_701: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_702: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_703: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_704: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_705: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_706: Arc<str> = Arc::<str>::from("");
let mut t_707: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_708: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_709: Arc<str> = Arc::<str>::from("");
let mut t_710: Arc<str> = Arc::<str>::from("");
let mut t_711: Arc<str> = Arc::<str>::from("");
let mut r_712: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_713: Arc<str> = Arc::<str>::from("");
let mut t_714: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_715: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_716: Arc<str> = Arc::<str>::from("");
let mut t_717: Arc<str> = Arc::<str>::from("");
let mut t_718: Arc<str> = Arc::<str>::from("");
let mut r_719: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_720: Arc<str> = Arc::<str>::from("");
let mut t_721: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_722: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_723: Arc<str> = Arc::<str>::from("");
let mut t_724: Arc<str> = Arc::<str>::from("");
let mut t_725: Arc<str> = Arc::<str>::from("");
let mut r_726: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_727: Arc<str> = Arc::<str>::from("");
let mut t_728: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_729: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_730: Arc<str> = Arc::<str>::from("");
let mut t_731: Arc<str> = Arc::<str>::from("");
let mut t_732: Arc<str> = Arc::<str>::from("");
let mut r_733: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_734: Arc<str> = Arc::<str>::from("");
let mut r_735: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_736: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_737: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_738: u64 = 0u64;
let mut t_739: u64 = 0u64;
let mut v_741: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_742: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_743: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_744: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_745: Tstrata_types_Result_9fde56c7 = Tstrata_types_Result_9fde56c7::__nm_zero();
let mut t_746: Tstrata_types_Result_9fde56c7 = Tstrata_types_Result_9fde56c7::__nm_zero();
let mut t_747: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_748: u64 = 0u64;
let mut t_749: u64 = 0u64;
let mut v_751: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_752: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_753: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_754: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_755: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_756: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_757: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut v_758: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_759: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_760: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_761: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut v_762: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_763: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_764: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_765: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut v_766: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_767: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_768: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_769: u8 = 0u8;
let mut t_770: Tstd_Option_b8b0810d = Tstd_Option_b8b0810d::__nm_zero();
let mut t_771: Tstd_Option_cc8dbedf = Tstd_Option_cc8dbedf::__nm_zero();
let mut t_772: Tstd_Option_6e9b9f74 = Tstd_Option_6e9b9f74::__nm_zero();
let mut t_773: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut v_774: Arc<str> = Arc::<str>::from("");
let mut r_775: Tstrata_types_Result_ef75d7ff = Tstrata_types_Result_ef75d7ff::__nm_zero();
let mut v_776: Arc<str> = Arc::<str>::from("");
let mut r_777: Tstrata_types_Result_ef75d7ff = Tstrata_types_Result_ef75d7ff::__nm_zero();
let mut r_778: Tstrata_types_Result_ef75d7ff = Tstrata_types_Result_ef75d7ff::__nm_zero();
let mut v_779: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_780: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_781: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_782: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_783: Tstrata_types_Result_ac914ddd = Tstrata_types_Result_ac914ddd::__nm_zero();
let mut t_784: Tstrata_types_Result_ac914ddd = Tstrata_types_Result_ac914ddd::__nm_zero();
let mut t_785: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_786: u64 = 0u64;
let mut t_787: u64 = 0u64;
let mut v_789: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_790: Tstrata_types_ArgSource = Tstrata_types_ArgSource::__nm_zero();
let mut v_791: Arc<str> = Arc::<str>::from("");
let mut v_792: Arc<str> = Arc::<str>::from("");
let mut v_793: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_794: Arc<str> = Arc::<str>::from("");
let mut v_795: Arc<str> = Arc::<str>::from("");
let mut t_796: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_797: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_798: Tstd_Option_52fe7aae = Tstd_Option_52fe7aae::__nm_zero();
let mut v_799: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_800: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_801: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_802: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_803: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_804: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_805: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_806: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_807: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_808: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_809: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_810: Arc<str> = Arc::<str>::from("");
let mut t_811: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_812: Arc<str> = Arc::<str>::from("");
let mut t_813: Tstrata_types_ArgSource = Tstrata_types_ArgSource::__nm_zero();
let mut t_814: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut v_815: Arc<str> = Arc::<str>::from("");
let mut r_816: Tstrata_types_Result_ac914ddd = Tstrata_types_Result_ac914ddd::__nm_zero();
let mut r_817: Tstrata_types_Result_ac914ddd = Tstrata_types_Result_ac914ddd::__nm_zero();
let mut v_818: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_819: Tstrata_types_Result_ac914ddd = Tstrata_types_Result_ac914ddd::__nm_zero();
let mut v_820: Arc<str> = Arc::<str>::from("");
let mut r_821: Tstrata_types_Result_ac914ddd = Tstrata_types_Result_ac914ddd::__nm_zero();
let mut v_822: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_823: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_824: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_825: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_826: u8 = 0u8;
let mut t_827: Tstd_Option_b8b0810d = Tstd_Option_b8b0810d::__nm_zero();
let mut t_828: Tstd_Option_cc8dbedf = Tstd_Option_cc8dbedf::__nm_zero();
let mut t_829: Tstd_Option_6e9b9f74 = Tstd_Option_6e9b9f74::__nm_zero();
let mut t_830: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut v_831: Arc<str> = Arc::<str>::from("");
let mut r_832: Tstrata_types_Result_ef75d7ff = Tstrata_types_Result_ef75d7ff::__nm_zero();
let mut v_833: Arc<str> = Arc::<str>::from("");
let mut r_834: Tstrata_types_Result_ef75d7ff = Tstrata_types_Result_ef75d7ff::__nm_zero();
let mut v_835: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_836: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_837: Arc<str> = Arc::<str>::from("");
let mut t_838: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut v_839: Arc<str> = Arc::<str>::from("");
let mut r_840: Tstrata_types_Result_9fde56c7 = Tstrata_types_Result_9fde56c7::__nm_zero();
let mut v_841: Arc<str> = Arc::<str>::from("");
let mut r_842: Tstrata_types_Result_9fde56c7 = Tstrata_types_Result_9fde56c7::__nm_zero();
let mut v_843: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_844: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_845: Arc<str> = Arc::<str>::from("");
let mut t_846: Arc<str> = Arc::<str>::from("");
let mut t_847: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_848: Arc<str> = Arc::<str>::from("");
let mut r_849: Tstrata_types_Result_cc5ebdc6 = Tstrata_types_Result_cc5ebdc6::__nm_zero();
let mut v_850: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_851: u8 = 0u8;
let mut t_852: u8 = 0u8;
let mut t_853: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_854: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_855: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_856: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_857: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_858: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_859: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_860: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_861: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_862: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_863: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_864: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_865: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_866: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_867: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_868: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_869: Arc<str> = Arc::<str>::from("");
let mut t_870: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_871: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_872: Arc<str> = Arc::<str>::from("");
let mut t_873: Arc<str> = Arc::<str>::from("");
let mut t_874: Arc<str> = Arc::<str>::from("");
let mut r_875: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_876: Arc<str> = Arc::<str>::from("");
let mut r_877: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut x_878: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_879: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut v_880: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_881: Arc<Vec<Tstrata_types_TriggerDef>> = Arc::new(Vec::new());
let mut t_882: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_883: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_884: u64 = 0u64;
let mut t_885: u64 = 0u64;
let mut v_887: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_888: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut v_889: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_890: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_891: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_892: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_893: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_894: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_895: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_896: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_897: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut v_898: Arc<str> = Arc::<str>::from("");
let mut v_899: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut r_900: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_901: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_902: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut v_903: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_904: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_905: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_906: u8 = 0u8;
let mut t_907: u8 = 0u8;
let mut t_908: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_909: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut v_910: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut x_911: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_912: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut t_913: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_914: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut v_915: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_916: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut t_917: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_918: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut r_919: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut r_920: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_921: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_922: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_923: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_924: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_925: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_926: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_927: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_928: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_929: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_930: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_931: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_932: Arc<str> = Arc::<str>::from("");
let mut t_933: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_934: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_935: Arc<str> = Arc::<str>::from("");
let mut t_936: Arc<str> = Arc::<str>::from("");
let mut t_937: Arc<str> = Arc::<str>::from("");
let mut r_938: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_939: Arc<str> = Arc::<str>::from("");
let mut r_940: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut r_941: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut x_942: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_943: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_944: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_945: Arc<Vec<Tstrata_types_AutomationDef>> = Arc::new(Vec::new());
let mut t_946: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_947: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_948: u64 = 0u64;
let mut t_949: u64 = 0u64;
let mut v_951: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_952: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_953: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_954: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_955: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut v_956: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_957: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_958: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut t_959: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_960: Tstrata_types_Result_db3949fc = Tstrata_types_Result_db3949fc::__nm_zero();
let mut t_961: Tstrata_types_Result_db3949fc = Tstrata_types_Result_db3949fc::__nm_zero();
let mut t_962: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut t_963: u64 = 0u64;
let mut t_964: u64 = 0u64;
let mut v_966: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_967: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_968: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_969: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_970: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_971: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_972: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_973: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut v_974: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_975: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_976: Arc<str> = Arc::<str>::from("");
let mut r_977: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_978: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_979: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_980: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_981: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_982: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_983: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_984: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_985: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_986: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_987: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut v_988: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_989: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_990: Arc<str> = Arc::<str>::from("");
let mut r_991: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_992: Arc<str> = Arc::<str>::from("");
let mut r_993: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_994: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_995: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_996: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_997: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_998: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_999: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_1000: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1001: Arc<str> = Arc::<str>::from("");
let mut r_1002: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_1003: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_1004: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_1005: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_1006: Arc<str> = Arc::<str>::from("");
let mut t_1007: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1008: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_1009: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_1010: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_1011: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_1012: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1013: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1014: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_1015: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_1016: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_1017: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_1018: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1019: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_1020: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_1021: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_1022: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_1023: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_1024: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_1025: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1026: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1027: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_1028: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_1029: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1030: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_1031: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1032: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_1033: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1034: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_1035: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_1036: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_1037: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_1038: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_1039: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1040: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1041: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_1042: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_1043: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_1044: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_1045: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_1046: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut v_1047: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_1048: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_1049: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1050: Arc<str> = Arc::<str>::from("");
let mut r_1051: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_1052: Arc<str> = Arc::<str>::from("");
let mut r_1053: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut r_1054: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_1055: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_1056: u32 = 0u32;
let mut v_1057: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_1058: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1059: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_1060: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_1061: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_1062: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_1063: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut t_1064: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1065: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_1066: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_1067: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut r_1068: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_1069: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut t_1070: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_1071: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_1072: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut t_1073: Tstd_Option_8bec8ae4 = Tstd_Option_8bec8ae4::__nm_zero();
let mut t_1074: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut t_1075: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut t_1076: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_1077: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut v_1078: Arc<str> = Arc::<str>::from("");
let mut r_1079: Tstrata_types_Result_db3949fc = Tstrata_types_Result_db3949fc::__nm_zero();
let mut v_1080: Arc<str> = Arc::<str>::from("");
let mut r_1081: Tstrata_types_Result_db3949fc = Tstrata_types_Result_db3949fc::__nm_zero();
let mut v_1082: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_1083: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_1084: Arc<str> = Arc::<str>::from("");
let mut t_1085: Tstrata_types_RunAs = Tstrata_types_RunAs::__nm_zero();
let mut t_1086: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_1087: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_1088: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_1089: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_1090: Tstd_Option_7689685b = Tstd_Option_7689685b::__nm_zero();
let mut x_1091: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_1092: u8 = 0u8;
let mut t_1093: u8 = 0u8;
let mut t_1094: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1095: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_1096: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_1097: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_1098: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_1099: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut r_1100: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_1101: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1102: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_1103: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_1104: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_1105: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_1106: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_1107: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_1108: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1109: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_1110: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_1111: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_1112: Arc<str> = Arc::<str>::from("");
let mut t_1113: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_1114: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_1115: Arc<str> = Arc::<str>::from("");
let mut t_1116: Arc<str> = Arc::<str>::from("");
let mut t_1117: Arc<str> = Arc::<str>::from("");
let mut r_1118: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_1119: Arc<str> = Arc::<str>::from("");
let mut t_1120: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_1121: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_1122: Arc<str> = Arc::<str>::from("");
let mut t_1123: Arc<str> = Arc::<str>::from("");
let mut t_1124: Arc<str> = Arc::<str>::from("");
let mut r_1125: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_1126: Arc<str> = Arc::<str>::from("");
let mut r_1127: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut r_1128: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_1129: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_1130: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_1131: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_1132: Tstrata_types_Result_af8d8444 = Tstrata_types_Result_af8d8444::__nm_zero();
let mut t_1133: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1134: Arc<str> = Arc::<str>::from("");
let mut t_1135: Tstrata_types_Result_af8d8444 = Tstrata_types_Result_af8d8444::__nm_zero();
let mut r_1136: Tstd_Tuple2_5af82ece = Tstd_Tuple2_5af82ece::__nm_zero();
let mut v_1137: Arc<str> = Arc::<str>::from("");
let mut t_1138: Tstrata_types_Result_af8d8444 = Tstrata_types_Result_af8d8444::__nm_zero();
let mut r_1139: Tstd_Tuple2_5af82ece = Tstd_Tuple2_5af82ece::__nm_zero();
let mut r_1140: Tstd_Tuple2_5af82ece = Tstd_Tuple2_5af82ece::__nm_zero();
t_0 = k_strata_kernel_rewrite_is_rewriting_185c9bca(a0.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
t_2 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
t_3 = Tstrata_types_Result_af8d8444 { v: Arc::new(__nm_Tstrata_types_Result_af8d8444::C0(t_2)) };
r_1140 = Tstd_Tuple2_5af82ece { f_0: t_3, f_1: a1 };
} else {
t_4 = k_strata_kernel_rewrite_check_2872f9ec_u(a0.clone(), a1.clone());
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_5 = __f0.clone();
x_6 = Tstrata_kernel_rewrite_Sub { f_0: a0, f_1: a1.clone() };
t_7 = a1.f_9.clone();
t_8 = k_std_map_values_24f5f66b(t_7);
t_9 = a1.f_8.clone();
t_10 = k_std_map_values_2725ca6a(t_9);
t_11 = a1.f_7.clone();
t_12 = k_std_map_values_c92b1204(t_11);
t_13 = a1.f_6.clone();
t_14 = k_std_map_values_8f64977d(t_13);
t_15 = a1.f_1.clone();
t_16 = k_std_map_values_0e7cc881(t_15);
t_17 = k_std_set_empty_d71be67b();
t_18 = Tstd_Tuple2_4e5103a2 { f_0: a1.clone(), f_1: t_17 };
t_19 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_18)) };
t_20 = t_19;
t_22 = 0u64;
t_23 = (t_16.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = t_16[__nm_ix(t_22)].clone();
t_25 = t_21.f_3.clone();
t_26 = k_std_map_values_8ee93d36(t_25);
t_27 = t_21.f_2.clone();
t_28 = k_std_map_values_e3472a93(t_27);
t_29 = t_21.f_2.clone();
t_30 = k_std_map_values_e3472a93(t_29);
t_31 = t_20;
t_33 = 0u64;
t_34 = (t_30.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = t_30[__nm_ix(t_33)].clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_36 = __f0.clone();
t_37 = t_32.f_6.clone();
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_85 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_36)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_38 = __f0.clone();
t_39 = t_21.f_0.clone();
t_40 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_39)) };
t_41 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_6.clone(), t_40, v_38.clone());
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_42 = __f0.clone();
t_43 = k_strata_types_Expr_eq_d8adcf0d_u(v_42.clone(), v_38);
t_44 = ((t_43) ^ (1u8));
if (t_44) != 0 {
t_45 = v_36.f_0.clone();
x_46 = t_45.f_1.clone();
t_47 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_48 = t_21.f_0.clone();
t_49 = k_std_map_get_72d7be2b_u(t_47, x_46.clone(), t_48);
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_64 = x_46;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_50 = __f0.clone();
t_51 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_52 = t_21.f_0.clone();
x_53 = v_50.f_2.clone();
t_54 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_55 = t_32.f_0.clone();
t_56 = k_std_map_get_57f6cd71_u(t_54, x_53.clone(), t_55);
{ let __nm_s = t_56;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_62 = x_53;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_57 = __f0.clone();
t_58 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_59 = t_32.f_0.clone();
t_60 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(v_42)) };
t_61 = Tstrata_types_FieldDef { f_6: t_60, ..v_57 };
r_62 = k_std_map_insert_26864234_u(t_58, x_53, t_59, t_61);
}
_ => {
__nm_trap();
}
}
}
t_63 = Tstrata_types_ObjectTypeDef { f_2: r_62, ..v_50 };
r_64 = k_std_map_insert_45005843_u(t_51, x_46, t_52, t_63);
}
_ => {
__nm_trap();
}
}
}
t_65 = Tstrata_types_TenantSchema { f_1: r_64, ..t_45 };
t_66 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_67 = v_36.f_1.clone();
t_68 = t_21.f_0.clone();
t_69 = t_32.f_0.clone();
t_70 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C8(t_68, t_69)) };
t_71 = k_std_set_insert_a9d5ad60_u(t_66, t_67, t_70);
t_72 = Tstd_Tuple2_4e5103a2 { f_0: t_65, f_1: t_71 };
r_76 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_72)) };
} else {
t_73 = v_36.f_0.clone();
t_74 = v_36.f_1.clone();
t_75 = Tstd_Tuple2_4e5103a2 { f_0: t_73, f_1: t_74 };
r_76 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_75)) };
}
r_84 = r_76;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_77 = __f0.clone();
t_78 = t_21.f_0.clone();
t_79 = t_32.f_0.clone();
t_80 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C8(t_78, t_79)) };
t_81 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_80);
t_82 = __nm_cat(&*(t_81), &*(Arc::<str>::from(": ")));
t_83 = __nm_cat(&*(t_82), &*(v_77));
r_84 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_83)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_84;
}
_ => {
__nm_trap();
}
}
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_86 = __f0.clone();
r_87 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_86)) };
}
_ => {
__nm_trap();
}
}
}
t_31 = r_87;
t_33 = (t_33).wrapping_add(1u64);
}
t_88 = t_31;
t_90 = 0u64;
t_91 = (t_28.len() as u64);
'l_L_92: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_90) >= (t_91)) as u8)) != 0 {
break 'l_L_92;
} else {
}
t_89 = t_28[__nm_ix(t_90)].clone();
{ let __nm_s = t_88;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_93 = __f0.clone();
t_94 = t_89.f_9.clone();
{ let __nm_s = t_94;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_142 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_93)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_95 = __f0.clone();
t_96 = t_21.f_0.clone();
t_97 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_96)) };
t_98 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_6.clone(), t_97, v_95.clone());
{ let __nm_s = t_98;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_99 = __f0.clone();
t_100 = k_strata_types_Expr_eq_d8adcf0d_u(v_99.clone(), v_95);
t_101 = ((t_100) ^ (1u8));
if (t_101) != 0 {
t_102 = v_93.f_0.clone();
x_103 = t_102.f_1.clone();
t_104 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_105 = t_21.f_0.clone();
t_106 = k_std_map_get_72d7be2b_u(t_104, x_103.clone(), t_105);
{ let __nm_s = t_106;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_121 = x_103;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_107 = __f0.clone();
t_108 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_109 = t_21.f_0.clone();
x_110 = v_107.f_2.clone();
t_111 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_112 = t_89.f_0.clone();
t_113 = k_std_map_get_57f6cd71_u(t_111, x_110.clone(), t_112);
{ let __nm_s = t_113;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_119 = x_110;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_114 = __f0.clone();
t_115 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_116 = t_89.f_0.clone();
t_117 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(v_99)) };
t_118 = Tstrata_types_FieldDef { f_9: t_117, ..v_114 };
r_119 = k_std_map_insert_26864234_u(t_115, x_110, t_116, t_118);
}
_ => {
__nm_trap();
}
}
}
t_120 = Tstrata_types_ObjectTypeDef { f_2: r_119, ..v_107 };
r_121 = k_std_map_insert_45005843_u(t_108, x_103, t_109, t_120);
}
_ => {
__nm_trap();
}
}
}
t_122 = Tstrata_types_TenantSchema { f_1: r_121, ..t_102 };
t_123 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_124 = v_93.f_1.clone();
t_125 = t_21.f_0.clone();
t_126 = t_89.f_0.clone();
t_127 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C9(t_125, t_126)) };
t_128 = k_std_set_insert_a9d5ad60_u(t_123, t_124, t_127);
t_129 = Tstd_Tuple2_4e5103a2 { f_0: t_122, f_1: t_128 };
r_133 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_129)) };
} else {
t_130 = v_93.f_0.clone();
t_131 = v_93.f_1.clone();
t_132 = Tstd_Tuple2_4e5103a2 { f_0: t_130, f_1: t_131 };
r_133 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_132)) };
}
r_141 = r_133;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_134 = __f0.clone();
t_135 = t_21.f_0.clone();
t_136 = t_89.f_0.clone();
t_137 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C9(t_135, t_136)) };
t_138 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_137);
t_139 = __nm_cat(&*(t_138), &*(Arc::<str>::from(": ")));
t_140 = __nm_cat(&*(t_139), &*(v_134));
r_141 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_140)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_141;
}
_ => {
__nm_trap();
}
}
}
r_144 = r_142;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_143 = __f0.clone();
r_144 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_143)) };
}
_ => {
__nm_trap();
}
}
}
t_88 = r_144;
t_90 = (t_90).wrapping_add(1u64);
}
t_145 = t_88;
t_147 = 0u64;
t_148 = (t_26.len() as u64);
'l_L_149: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_147) >= (t_148)) as u8)) != 0 {
break 'l_L_149;
} else {
}
t_146 = t_26[__nm_ix(t_147)].clone();
{ let __nm_s = t_145;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_150 = __f0.clone();
t_151 = t_21.f_0.clone();
t_152 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_151)) };
t_153 = t_146.f_1.clone();
t_154 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_6.clone(), t_152, t_153);
{ let __nm_s = t_154;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_155 = __f0.clone();
t_156 = t_146.f_1.clone();
t_157 = k_strata_types_Expr_eq_d8adcf0d_u(v_155.clone(), t_156);
t_158 = ((t_157) ^ (1u8));
if (t_158) != 0 {
t_159 = v_150.f_0.clone();
x_160 = t_159.f_1.clone();
t_161 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_162 = t_21.f_0.clone();
t_163 = k_std_map_get_72d7be2b_u(t_161, x_160.clone(), t_162);
{ let __nm_s = t_163;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_177 = x_160;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_164 = __f0.clone();
t_165 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_166 = t_21.f_0.clone();
x_167 = v_164.f_3.clone();
t_168 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_169 = t_146.f_0.clone();
t_170 = k_std_map_get_6fda1a24_u(t_168, x_167.clone(), t_169);
{ let __nm_s = t_170;
match &*__nm_s.v {
__nm_Tstd_Option_67697896::C0 => {
r_175 = x_167;
}
__nm_Tstd_Option_67697896::C1(__f0) => {
v_171 = __f0.clone();
t_172 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_173 = t_146.f_0.clone();
t_174 = Tstrata_types_ConstraintDef { f_1: v_155, ..v_171 };
r_175 = k_std_map_insert_80dcbb37_u(t_172, x_167, t_173, t_174);
}
_ => {
__nm_trap();
}
}
}
t_176 = Tstrata_types_ObjectTypeDef { f_3: r_175, ..v_164 };
r_177 = k_std_map_insert_45005843_u(t_165, x_160, t_166, t_176);
}
_ => {
__nm_trap();
}
}
}
t_178 = Tstrata_types_TenantSchema { f_1: r_177, ..t_159 };
t_179 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_180 = v_150.f_1.clone();
t_181 = t_21.f_0.clone();
t_182 = t_146.f_0.clone();
t_183 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C6(t_181, t_182)) };
t_184 = k_std_set_insert_a9d5ad60_u(t_179, t_180, t_183);
t_185 = Tstd_Tuple2_4e5103a2 { f_0: t_178, f_1: t_184 };
r_189 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_185)) };
} else {
t_186 = v_150.f_0.clone();
t_187 = v_150.f_1.clone();
t_188 = Tstd_Tuple2_4e5103a2 { f_0: t_186, f_1: t_187 };
r_189 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_188)) };
}
r_197 = r_189;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_190 = __f0.clone();
t_191 = t_21.f_0.clone();
t_192 = t_146.f_0.clone();
t_193 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C6(t_191, t_192)) };
t_194 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_193);
t_195 = __nm_cat(&*(t_194), &*(Arc::<str>::from(": ")));
t_196 = __nm_cat(&*(t_195), &*(v_190));
r_197 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_196)) };
}
_ => {
__nm_trap();
}
}
}
r_199 = r_197;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_198 = __f0.clone();
r_199 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_198)) };
}
_ => {
__nm_trap();
}
}
}
t_145 = r_199;
t_147 = (t_147).wrapping_add(1u64);
}
x_200 = t_145;
t_201 = t_21.f_8.clone();
{ let __nm_s = t_201;
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
r_262 = x_200;
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_202 = __f0.clone();
t_203 = k_std_map_values_1c697a39(v_202);
t_204 = x_200;
t_206 = 0u64;
t_207 = (t_203.len() as u64);
'l_L_208: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_206) >= (t_207)) as u8)) != 0 {
break 'l_L_208;
} else {
}
t_205 = t_203[__nm_ix(t_206)].clone();
{ let __nm_s = t_204;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_209 = __f0.clone();
t_210 = t_21.f_0.clone();
t_211 = t_205.f_1.clone();
t_212 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_6.clone(), t_210, t_211);
{ let __nm_s = t_212;
match &*__nm_s.v {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
v_213 = __f0.clone();
t_214 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_215 = t_205.f_1.clone();
t_216 = k_std_eq_array_2a1b7027_u(t_214, v_213.clone(), t_215);
t_217 = ((t_216) ^ (1u8));
if (t_217) != 0 {
t_218 = v_209.f_0.clone();
x_219 = t_218.f_1.clone();
t_220 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_221 = t_21.f_0.clone();
t_222 = k_std_map_get_72d7be2b_u(t_220, x_219.clone(), t_221);
{ let __nm_s = t_222;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_239 = x_219;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_223 = __f0.clone();
t_224 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_225 = t_21.f_0.clone();
t_226 = v_223.f_8.clone();
{ let __nm_s = t_226;
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
r_237 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) };
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_227 = __f0.clone();
x_228 = v_227;
t_229 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_230 = t_205.f_0.clone();
t_231 = k_std_map_get_ef65bc55_u(t_229, x_228.clone(), t_230);
{ let __nm_s = t_231;
match &*__nm_s.v {
__nm_Tstd_Option_6ec737ea::C0 => {
r_236 = x_228;
}
__nm_Tstd_Option_6ec737ea::C1(__f0) => {
v_232 = __f0.clone();
t_233 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_234 = t_205.f_0.clone();
t_235 = Tstrata_types_UniqueDef { f_1: v_213, ..v_232 };
r_236 = k_std_map_insert_15326956_u(t_233, x_228, t_234, t_235);
}
_ => {
__nm_trap();
}
}
}
r_237 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C1(r_236)) };
}
_ => {
__nm_trap();
}
}
}
t_238 = Tstrata_types_ObjectTypeDef { f_8: r_237, ..v_223 };
r_239 = k_std_map_insert_45005843_u(t_224, x_219, t_225, t_238);
}
_ => {
__nm_trap();
}
}
}
t_240 = Tstrata_types_TenantSchema { f_1: r_239, ..t_218 };
t_241 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_242 = v_209.f_1.clone();
t_243 = t_21.f_0.clone();
t_244 = t_205.f_0.clone();
t_245 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C7(t_243, t_244)) };
t_246 = k_std_set_insert_a9d5ad60_u(t_241, t_242, t_245);
t_247 = Tstd_Tuple2_4e5103a2 { f_0: t_240, f_1: t_246 };
r_251 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_247)) };
} else {
t_248 = v_209.f_0.clone();
t_249 = v_209.f_1.clone();
t_250 = Tstd_Tuple2_4e5103a2 { f_0: t_248, f_1: t_249 };
r_251 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_250)) };
}
r_259 = r_251;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
v_252 = __f0.clone();
t_253 = t_21.f_0.clone();
t_254 = t_205.f_0.clone();
t_255 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C7(t_253, t_254)) };
t_256 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_255);
t_257 = __nm_cat(&*(t_256), &*(Arc::<str>::from(": ")));
t_258 = __nm_cat(&*(t_257), &*(v_252));
r_259 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_258)) };
}
_ => {
__nm_trap();
}
}
}
r_261 = r_259;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_260 = __f0.clone();
r_261 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_260)) };
}
_ => {
__nm_trap();
}
}
}
t_204 = r_261;
t_206 = (t_206).wrapping_add(1u64);
}
r_262 = t_204;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_262;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_263 = __f0.clone();
t_264 = t_21.f_6.clone();
{ let __nm_s = t_264;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_265 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
r_273 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_265)) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_266 = __f0.clone();
t_267 = t_21.f_0.clone();
t_268 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_267, v_266);
{ let __nm_s = t_268;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_269 = __f0.clone();
t_270 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_269)) };
r_272 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_270)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_271 = __f0.clone();
r_272 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_271)) };
}
_ => {
__nm_trap();
}
}
}
r_273 = r_272;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_273;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_274 = __f0.clone();
t_275 = t_21.f_7.clone();
{ let __nm_s = t_275;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_276 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
r_284 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_276)) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_277 = __f0.clone();
t_278 = t_21.f_0.clone();
t_279 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_278, v_277);
{ let __nm_s = t_279;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_280 = __f0.clone();
t_281 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_280)) };
r_283 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_281)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_282 = __f0.clone();
r_283 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_282)) };
}
_ => {
__nm_trap();
}
}
}
r_284 = r_283;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_284;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_285 = __f0.clone();
t_286 = t_21.f_9.clone();
{ let __nm_s = t_286;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
t_287 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) };
r_295 = Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C0(t_287)) };
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_288 = __f0.clone();
t_289 = t_21.f_0.clone();
t_290 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_6.clone(), t_289, v_288);
{ let __nm_s = t_290;
match &*__nm_s.v {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
v_291 = __f0.clone();
t_292 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C1(v_291)) };
r_294 = Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C0(t_292)) };
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
v_293 = __f0.clone();
r_294 = Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C1(v_293)) };
}
_ => {
__nm_trap();
}
}
}
r_295 = r_294;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_295;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b0cdcc13::C0(__f0) => {
v_296 = __f0.clone();
t_297 = t_21.f_5.clone();
{ let __nm_s = t_297;
match &*__nm_s.v {
__nm_Tstd_Option_e79a6ca2::C0 => {
t_298 = Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) };
r_340 = Tstrata_types_Result_af4f4cf7 { v: Arc::new(__nm_Tstrata_types_Result_af4f4cf7::C0(t_298)) };
}
__nm_Tstd_Option_e79a6ca2::C1(__f0) => {
v_299 = __f0.clone();
t_300 = t_21.f_0.clone();
t_301 = v_299.f_0.clone();
t_302 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_300, t_301);
{ let __nm_s = t_302;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_303 = __f0.clone();
t_304 = v_299.f_6.clone();
{ let __nm_s = t_304;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_305 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
r_313 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_305)) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_306 = __f0.clone();
t_307 = t_21.f_0.clone();
t_308 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_307, v_306);
{ let __nm_s = t_308;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_309 = __f0.clone();
t_310 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_309)) };
r_312 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_310)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_311 = __f0.clone();
r_312 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_311)) };
}
_ => {
__nm_trap();
}
}
}
r_313 = r_312;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_313;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_314 = __f0.clone();
t_315 = v_299.f_8.clone();
{ let __nm_s = t_315;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_316 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
r_324 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_316)) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_317 = __f0.clone();
t_318 = t_21.f_0.clone();
t_319 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_318, v_317);
{ let __nm_s = t_319;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_320 = __f0.clone();
t_321 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_320)) };
r_323 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_321)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_322 = __f0.clone();
r_323 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_322)) };
}
_ => {
__nm_trap();
}
}
}
r_324 = r_323;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_324;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_325 = __f0.clone();
t_326 = v_299.f_1.clone();
t_327 = v_299.f_2.clone();
t_328 = v_299.f_3.clone();
t_329 = v_299.f_4.clone();
t_330 = v_299.f_5.clone();
t_331 = v_299.f_7.clone();
t_332 = Tstrata_types_PublicationDef { f_0: v_303, f_1: t_326, f_2: t_327, f_3: t_328, f_4: t_329, f_5: t_330, f_6: v_314, f_7: t_331, f_8: v_325 };
t_333 = Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C1(t_332)) };
r_335 = Tstrata_types_Result_af4f4cf7 { v: Arc::new(__nm_Tstrata_types_Result_af4f4cf7::C0(t_333)) };
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_334 = __f0.clone();
r_335 = Tstrata_types_Result_af4f4cf7 { v: Arc::new(__nm_Tstrata_types_Result_af4f4cf7::C1(v_334)) };
}
_ => {
__nm_trap();
}
}
}
r_337 = r_335;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_336 = __f0.clone();
r_337 = Tstrata_types_Result_af4f4cf7 { v: Arc::new(__nm_Tstrata_types_Result_af4f4cf7::C1(v_336)) };
}
_ => {
__nm_trap();
}
}
}
r_339 = r_337;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_338 = __f0.clone();
r_339 = Tstrata_types_Result_af4f4cf7 { v: Arc::new(__nm_Tstrata_types_Result_af4f4cf7::C1(v_338)) };
}
_ => {
__nm_trap();
}
}
}
r_340 = r_339;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_340;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af4f4cf7::C0(__f0) => {
v_341 = __f0.clone();
t_342 = t_21.f_4.clone();
{ let __nm_s = t_342;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
t_343 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) };
r_359 = Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C0(t_343)) };
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_344 = __f0.clone();
t_345 = v_344.f_1.clone();
{ let __nm_s = t_345;
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
t_346 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C1(v_344)) };
r_358 = Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C0(t_346)) };
}
__nm_Tstrata_types_RetentionStart::C1 => {
t_347 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C1(v_344)) };
r_358 = Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C0(t_347)) };
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_348 = __f0.clone();
t_349 = t_21.f_0.clone();
t_350 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_349, v_348);
{ let __nm_s = t_350;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_351 = __f0.clone();
t_352 = v_344.f_0.clone();
t_353 = Tstrata_types_RetentionStart { v: Arc::new(__nm_Tstrata_types_RetentionStart::C2(v_351)) };
t_354 = Tstrata_types_RetentionRule { f_0: t_352, f_1: t_353 };
t_355 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C1(t_354)) };
r_357 = Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C0(t_355)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_356 = __f0.clone();
r_357 = Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C1(v_356)) };
}
_ => {
__nm_trap();
}
}
}
r_358 = r_357;
}
_ => {
__nm_trap();
}
}
}
r_359 = r_358;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_359;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a483b3ec::C0(__f0) => {
v_360 = __f0.clone();
t_361 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_362 = t_21.f_6.clone();
t_363 = k_std_Option_eq_b3ca4b85_u(t_361, v_274.clone(), t_362);
t_364 = ((t_363) ^ (1u8));
t_365 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_366 = t_21.f_7.clone();
t_367 = k_std_Option_eq_b3ca4b85_u(t_365, v_285.clone(), t_366);
t_368 = ((t_367) ^ (1u8));
t_369 = ((t_364) | (t_368));
t_370 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_371 = k_std_eq_array_2a1b7027(t_370);
t_372 = t_21.f_9.clone();
t_373 = k_std_Option_eq_58e64cba_u(t_371, v_296.clone(), t_372);
t_374 = ((t_373) ^ (1u8));
t_375 = ((t_369) | (t_374));
t_376 = { (Arc::new(move |_a0: Tstrata_types_PublicationDef| -> Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8> { k_strata_types_PublicationDef_eq_026cc2e1(_a0) }) as Arc<dyn Fn(Tstrata_types_PublicationDef) -> Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8>>) };
t_377 = t_21.f_5.clone();
t_378 = k_std_Option_eq_ee7e3575_u(t_376, v_341.clone(), t_377);
t_379 = ((t_378) ^ (1u8));
t_380 = ((t_375) | (t_379));
t_381 = { (Arc::new(move |_a0: Tstrata_types_RetentionRule| -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8> { k_strata_types_RetentionRule_eq_1598f730(_a0) }) as Arc<dyn Fn(Tstrata_types_RetentionRule) -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8>>) };
t_382 = t_21.f_4.clone();
t_383 = k_std_Option_eq_fdf739c5_u(t_381, v_360.clone(), t_382);
t_384 = ((t_383) ^ (1u8));
t_385 = ((t_380) | (t_384));
if (t_385) != 0 {
t_386 = v_263.f_0.clone();
x_387 = t_386.f_1.clone();
t_388 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_389 = t_21.f_0.clone();
t_390 = k_std_map_get_72d7be2b_u(t_388, x_387.clone(), t_389);
{ let __nm_s = t_390;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_395 = x_387;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_391 = __f0.clone();
t_392 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_393 = t_21.f_0.clone();
t_394 = Tstrata_types_ObjectTypeDef { f_4: v_360, f_5: v_341, f_6: v_274, f_7: v_285, f_9: v_296, ..v_391 };
r_395 = k_std_map_insert_45005843_u(t_392, x_387, t_393, t_394);
}
_ => {
__nm_trap();
}
}
}
t_396 = Tstrata_types_TenantSchema { f_1: r_395, ..t_386 };
t_397 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_398 = v_263.f_1.clone();
t_399 = t_21.f_0.clone();
t_400 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_399)) };
t_401 = k_std_set_insert_a9d5ad60_u(t_397, t_398, t_400);
t_402 = Tstd_Tuple2_4e5103a2 { f_0: t_396, f_1: t_401 };
r_406 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_402)) };
} else {
t_403 = v_263.f_0.clone();
t_404 = v_263.f_1.clone();
t_405 = Tstd_Tuple2_4e5103a2 { f_0: t_403, f_1: t_404 };
r_406 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_405)) };
}
r_413 = r_406;
}
__nm_Tstrata_types_Result_a483b3ec::C1(__f0) => {
v_407 = __f0.clone();
t_408 = t_21.f_0.clone();
t_409 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_408)) };
t_410 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_409);
t_411 = __nm_cat(&*(t_410), &*(Arc::<str>::from(": ")));
t_412 = __nm_cat(&*(t_411), &*(v_407));
r_413 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_412)) };
}
_ => {
__nm_trap();
}
}
}
r_420 = r_413;
}
__nm_Tstrata_types_Result_af4f4cf7::C1(__f0) => {
v_414 = __f0.clone();
t_415 = t_21.f_0.clone();
t_416 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_415)) };
t_417 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_416);
t_418 = __nm_cat(&*(t_417), &*(Arc::<str>::from(": ")));
t_419 = __nm_cat(&*(t_418), &*(v_414));
r_420 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_419)) };
}
_ => {
__nm_trap();
}
}
}
r_427 = r_420;
}
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
v_421 = __f0.clone();
t_422 = t_21.f_0.clone();
t_423 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_422)) };
t_424 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_423);
t_425 = __nm_cat(&*(t_424), &*(Arc::<str>::from(": ")));
t_426 = __nm_cat(&*(t_425), &*(v_421));
r_427 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_426)) };
}
_ => {
__nm_trap();
}
}
}
r_434 = r_427;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_428 = __f0.clone();
t_429 = t_21.f_0.clone();
t_430 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_429)) };
t_431 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_430);
t_432 = __nm_cat(&*(t_431), &*(Arc::<str>::from(": ")));
t_433 = __nm_cat(&*(t_432), &*(v_428));
r_434 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_433)) };
}
_ => {
__nm_trap();
}
}
}
r_441 = r_434;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_435 = __f0.clone();
t_436 = t_21.f_0.clone();
t_437 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_436)) };
t_438 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_437);
t_439 = __nm_cat(&*(t_438), &*(Arc::<str>::from(": ")));
t_440 = __nm_cat(&*(t_439), &*(v_435));
r_441 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_440)) };
}
_ => {
__nm_trap();
}
}
}
r_443 = r_441;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_442 = __f0.clone();
r_443 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_442)) };
}
_ => {
__nm_trap();
}
}
}
t_20 = r_443;
t_22 = (t_22).wrapping_add(1u64);
}
t_444 = t_20;
t_446 = 0u64;
t_447 = (t_14.len() as u64);
'l_L_448: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_446) >= (t_447)) as u8)) != 0 {
break 'l_L_448;
} else {
}
t_445 = t_14[__nm_ix(t_446)].clone();
{ let __nm_s = t_444;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_449 = __f0.clone();
t_450 = t_445.f_2.clone();
{ let __nm_s = t_450;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_451 = __f0.clone();
t_452 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_451)) };
t_453 = t_445.f_4.clone();
t_454 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_6.clone(), t_452, t_453);
{ let __nm_s = t_454;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
v_455 = __f0.clone();
t_456 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_457 = t_445.f_4.clone();
t_458 = k_std_Option_eq_bcc6a724_u(t_456, v_455.clone(), t_457);
t_459 = ((t_458) ^ (1u8));
if (t_459) != 0 {
t_460 = v_449.f_0.clone();
x_461 = t_460.f_6.clone();
t_462 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_463 = t_445.f_0.clone();
t_464 = k_std_map_get_6d22c7d4_u(t_462, x_461.clone(), t_463);
{ let __nm_s = t_464;
match &*__nm_s.v {
__nm_Tstd_Option_827ff9e5::C0 => {
r_469 = x_461;
}
__nm_Tstd_Option_827ff9e5::C1(__f0) => {
v_465 = __f0.clone();
t_466 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_467 = t_445.f_0.clone();
t_468 = Tstrata_types_PolicyDef { f_4: v_455, ..v_465 };
r_469 = k_std_map_insert_aa836071_u(t_466, x_461, t_467, t_468);
}
_ => {
__nm_trap();
}
}
}
t_470 = Tstrata_types_TenantSchema { f_6: r_469, ..t_460 };
t_471 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_472 = v_449.f_1.clone();
t_473 = t_445.f_0.clone();
t_474 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C1(t_473)) };
t_475 = k_std_set_insert_a9d5ad60_u(t_471, t_472, t_474);
t_476 = Tstd_Tuple2_4e5103a2 { f_0: t_470, f_1: t_475 };
r_480 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_476)) };
} else {
t_477 = v_449.f_0.clone();
t_478 = v_449.f_1.clone();
t_479 = Tstd_Tuple2_4e5103a2 { f_0: t_477, f_1: t_478 };
r_480 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_479)) };
}
r_487 = r_480;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
v_481 = __f0.clone();
t_482 = t_445.f_0.clone();
t_483 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C1(t_482)) };
t_484 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_483);
t_485 = __nm_cat(&*(t_484), &*(Arc::<str>::from(": ")));
t_486 = __nm_cat(&*(t_485), &*(v_481));
r_487 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_486)) };
}
_ => {
__nm_trap();
}
}
}
r_489 = r_487;
}
__nm_Tstrata_types_Resource::C1 => {
r_489 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_449)) };
}
__nm_Tstrata_types_Resource::C2 => {
r_489 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_449)) };
}
__nm_Tstrata_types_Resource::C3 => {
r_489 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_449)) };
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_488 = __f0.clone();
r_489 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_449)) };
}
_ => {
__nm_trap();
}
}
}
r_491 = r_489;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_490 = __f0.clone();
r_491 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_490)) };
}
_ => {
__nm_trap();
}
}
}
t_444 = r_491;
t_446 = (t_446).wrapping_add(1u64);
}
t_492 = t_444;
t_494 = 0u64;
t_495 = (t_12.len() as u64);
'l_L_496: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_494) >= (t_495)) as u8)) != 0 {
break 'l_L_496;
} else {
}
t_493 = t_12[__nm_ix(t_494)].clone();
{ let __nm_s = t_492;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_497 = __f0.clone();
t_498 = t_493.f_1.clone();
t_499 = t_493.f_2.clone();
t_500 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_498, t_499);
{ let __nm_s = t_500;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_501 = __f0.clone();
t_502 = t_493.f_4.clone();
t_503 = Arc::new(Vec::<Tstrata_types_WorkflowTransition>::new());
t_504 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C0(t_503)) };
t_505 = t_504;
t_507 = 0u64;
t_508 = (t_502.len() as u64);
'l_L_509: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_507) >= (t_508)) as u8)) != 0 {
break 'l_L_509;
} else {
}
t_506 = t_502[__nm_ix(t_507)].clone();
{ let __nm_s = t_505;
match &*__nm_s.v {
__nm_Tstrata_types_Result_68a988c6::C0(__f0) => {
v_510 = __f0.clone();
t_511 = t_493.f_1.clone();
t_512 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_511)) };
t_513 = t_506.f_3.clone();
t_514 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_6.clone(), t_512, t_513);
{ let __nm_s = t_514;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
v_515 = __f0.clone();
t_516 = t_493.f_1.clone();
t_517 = t_493.f_1.clone();
t_518 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_517)) };
t_519 = t_506.f_4.clone();
t_520 = k_strata_kernel_rewrite_Sub_keys_e509b134_u(x_6.clone(), t_516, t_518, t_519);
{ let __nm_s = t_520;
match &*__nm_s.v {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
v_521 = __f0.clone();
t_522 = t_506.f_0.clone();
t_523 = t_506.f_1.clone();
t_524 = t_506.f_2.clone();
t_525 = Tstrata_types_WorkflowTransition { f_0: t_522, f_1: t_523, f_2: t_524, f_3: v_515, f_4: v_521 };
t_526 = { let mut __t = v_510; let __v = t_525; __nm_push("strata.kernel.rewrite.rewrite_schema", &mut __t, __v); __t };
r_528 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C0(t_526)) };
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
v_527 = __f0.clone();
r_528 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C1(v_527)) };
}
_ => {
__nm_trap();
}
}
}
r_530 = r_528;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
v_529 = __f0.clone();
r_530 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C1(v_529)) };
}
_ => {
__nm_trap();
}
}
}
r_532 = r_530;
}
__nm_Tstrata_types_Result_68a988c6::C1(__f0) => {
v_531 = __f0.clone();
r_532 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C1(v_531)) };
}
_ => {
__nm_trap();
}
}
}
t_505 = r_532;
t_507 = (t_507).wrapping_add(1u64);
}
{ let __nm_s = t_505;
match &*__nm_s.v {
__nm_Tstrata_types_Result_68a988c6::C0(__f0) => {
v_533 = __f0.clone();
t_534 = t_493.f_0.clone();
t_535 = t_493.f_1.clone();
t_536 = t_493.f_3.clone();
x_537 = Tstrata_types_WorkflowDef { f_0: t_534, f_1: t_535, f_2: v_501, f_3: t_536, f_4: v_533 };
t_538 = k_strata_types_WorkflowDef_eq_55e65b68_u(x_537.clone(), t_493.clone());
t_539 = ((t_538) ^ (1u8));
if (t_539) != 0 {
t_540 = v_497.f_0.clone();
t_541 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_542 = t_540.f_7.clone();
t_543 = t_493.f_0.clone();
t_544 = k_std_map_insert_55485417_u(t_541, t_542, t_543, x_537);
t_545 = Tstrata_types_TenantSchema { f_7: t_544, ..t_540 };
t_546 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_547 = v_497.f_1.clone();
t_548 = t_493.f_0.clone();
t_549 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C2(t_548)) };
t_550 = k_std_set_insert_a9d5ad60_u(t_546, t_547, t_549);
t_551 = Tstd_Tuple2_4e5103a2 { f_0: t_545, f_1: t_550 };
r_555 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_551)) };
} else {
t_552 = v_497.f_0.clone();
t_553 = v_497.f_1.clone();
t_554 = Tstd_Tuple2_4e5103a2 { f_0: t_552, f_1: t_553 };
r_555 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_554)) };
}
r_562 = r_555;
}
__nm_Tstrata_types_Result_68a988c6::C1(__f0) => {
v_556 = __f0.clone();
t_557 = t_493.f_0.clone();
t_558 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C2(t_557)) };
t_559 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_558);
t_560 = __nm_cat(&*(t_559), &*(Arc::<str>::from(": ")));
t_561 = __nm_cat(&*(t_560), &*(v_556));
r_562 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_561)) };
}
_ => {
__nm_trap();
}
}
}
r_569 = r_562;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_563 = __f0.clone();
t_564 = t_493.f_0.clone();
t_565 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C2(t_564)) };
t_566 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_565);
t_567 = __nm_cat(&*(t_566), &*(Arc::<str>::from(": ")));
t_568 = __nm_cat(&*(t_567), &*(v_563));
r_569 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_568)) };
}
_ => {
__nm_trap();
}
}
}
r_571 = r_569;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_570 = __f0.clone();
r_571 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_570)) };
}
_ => {
__nm_trap();
}
}
}
t_492 = r_571;
t_494 = (t_494).wrapping_add(1u64);
}
t_572 = t_492;
t_574 = 0u64;
t_575 = (t_10.len() as u64);
'l_L_576: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_574) >= (t_575)) as u8)) != 0 {
break 'l_L_576;
} else {
}
t_573 = t_10[__nm_ix(t_574)].clone();
{ let __nm_s = t_572;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_577 = __f0.clone();
t_578 = t_573.f_1.clone();
t_579 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_578)) };
t_580 = t_573.f_2.clone();
t_581 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_6.clone(), t_579, t_580);
{ let __nm_s = t_581;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
v_582 = __f0.clone();
t_583 = t_573.f_4.clone();
t_584 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
t_585 = Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C0(t_584)) };
t_586 = t_585;
t_588 = 0u64;
t_589 = (t_583.len() as u64);
'l_L_590: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_588) >= (t_589)) as u8)) != 0 {
break 'l_L_590;
} else {
}
t_587 = t_583[__nm_ix(t_588)].clone();
{ let __nm_s = t_586;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0debdeea::C0(__f0) => {
v_591 = __f0.clone();
t_592 = t_573.f_1.clone();
t_593 = t_587.f_0.clone();
t_594 = k_strata_kernel_rewrite_Sub_text_a353f413_u(x_6.clone(), t_592, t_593);
{ let __nm_s = t_594;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_595 = __f0.clone();
t_596 = t_587.f_1.clone();
t_597 = Tstrata_types_OrderKey { f_0: v_595, f_1: t_596 };
t_598 = { let mut __t = v_591; let __v = t_597; __nm_push("strata.kernel.rewrite.rewrite_schema", &mut __t, __v); __t };
r_600 = Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C0(t_598)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_599 = __f0.clone();
r_600 = Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C1(v_599)) };
}
_ => {
__nm_trap();
}
}
}
r_602 = r_600;
}
__nm_Tstrata_types_Result_0debdeea::C1(__f0) => {
v_601 = __f0.clone();
r_602 = Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C1(v_601)) };
}
_ => {
__nm_trap();
}
}
}
t_586 = r_602;
t_588 = (t_588).wrapping_add(1u64);
}
{ let __nm_s = t_586;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0debdeea::C0(__f0) => {
v_603 = __f0.clone();
t_604 = t_573.f_6.clone();
{ let __nm_s = t_604;
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
t_605 = Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C0) };
r_669 = Tstrata_types_Result_358e0e88 { v: Arc::new(__nm_Tstrata_types_Result_358e0e88::C0(t_605)) };
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_606 = __f0.clone();
t_607 = Arc::new(Vec::<Tstrata_types_AggregateDef>::new());
t_608 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C0(t_607)) };
t_609 = t_608;
t_611 = 0u64;
t_612 = (v_606.len() as u64);
'l_L_613: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_611) >= (t_612)) as u8)) != 0 {
break 'l_L_613;
} else {
}
t_610 = v_606[__nm_ix(t_611)].clone();
{ let __nm_s = t_609;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5a91c367::C0(__f0) => {
v_614 = __f0.clone();
t_615 = t_610.f_2.clone();
{ let __nm_s = t_615;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_616 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
r_624 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_616)) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_617 = __f0.clone();
t_618 = t_573.f_1.clone();
t_619 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_618, v_617);
{ let __nm_s = t_619;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_620 = __f0.clone();
t_621 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_620)) };
r_623 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_621)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_622 = __f0.clone();
r_623 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_622)) };
}
_ => {
__nm_trap();
}
}
}
r_624 = r_623;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_624;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_625 = __f0.clone();
t_626 = t_610.f_3.clone();
{ let __nm_s = t_626;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_627 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
r_635 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_627)) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_628 = __f0.clone();
t_629 = t_573.f_1.clone();
t_630 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_629, v_628);
{ let __nm_s = t_630;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_631 = __f0.clone();
t_632 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_631)) };
r_634 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_632)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_633 = __f0.clone();
r_634 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_633)) };
}
_ => {
__nm_trap();
}
}
}
r_635 = r_634;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_635;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_636 = __f0.clone();
t_637 = t_610.f_4.clone();
{ let __nm_s = t_637;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_638 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
r_646 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_638)) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_639 = __f0.clone();
t_640 = t_573.f_1.clone();
t_641 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_640, v_639);
{ let __nm_s = t_641;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_642 = __f0.clone();
t_643 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_642)) };
r_645 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_643)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_644 = __f0.clone();
r_645 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_644)) };
}
_ => {
__nm_trap();
}
}
}
r_646 = r_645;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_646;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_647 = __f0.clone();
t_648 = t_610.f_0.clone();
t_649 = t_610.f_1.clone();
t_650 = t_610.f_5.clone();
t_651 = t_610.f_6.clone();
t_652 = t_610.f_7.clone();
t_653 = t_610.f_8.clone();
t_654 = t_610.f_9.clone();
t_655 = Tstrata_types_AggregateDef { f_0: t_648, f_1: t_649, f_2: v_625, f_3: v_636, f_4: v_647, f_5: t_650, f_6: t_651, f_7: t_652, f_8: t_653, f_9: t_654 };
t_656 = { let mut __t = v_614; let __v = t_655; __nm_push("strata.kernel.rewrite.rewrite_schema", &mut __t, __v); __t };
r_658 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C0(t_656)) };
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_657 = __f0.clone();
r_658 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C1(v_657)) };
}
_ => {
__nm_trap();
}
}
}
r_660 = r_658;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_659 = __f0.clone();
r_660 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C1(v_659)) };
}
_ => {
__nm_trap();
}
}
}
r_662 = r_660;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_661 = __f0.clone();
r_662 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C1(v_661)) };
}
_ => {
__nm_trap();
}
}
}
r_664 = r_662;
}
__nm_Tstrata_types_Result_5a91c367::C1(__f0) => {
v_663 = __f0.clone();
r_664 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C1(v_663)) };
}
_ => {
__nm_trap();
}
}
}
t_609 = r_664;
t_611 = (t_611).wrapping_add(1u64);
}
{ let __nm_s = t_609;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5a91c367::C0(__f0) => {
v_665 = __f0.clone();
t_666 = Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C1(v_665)) };
r_668 = Tstrata_types_Result_358e0e88 { v: Arc::new(__nm_Tstrata_types_Result_358e0e88::C0(t_666)) };
}
__nm_Tstrata_types_Result_5a91c367::C1(__f0) => {
v_667 = __f0.clone();
r_668 = Tstrata_types_Result_358e0e88 { v: Arc::new(__nm_Tstrata_types_Result_358e0e88::C1(v_667)) };
}
_ => {
__nm_trap();
}
}
}
r_669 = r_668;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_669;
match &*__nm_s.v {
__nm_Tstrata_types_Result_358e0e88::C0(__f0) => {
v_670 = __f0.clone();
t_671 = t_573.f_7.clone();
{ let __nm_s = t_671;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
t_672 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) };
r_680 = Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C0(t_672)) };
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_673 = __f0.clone();
t_674 = t_573.f_1.clone();
t_675 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_6.clone(), t_674, v_673);
{ let __nm_s = t_675;
match &*__nm_s.v {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
v_676 = __f0.clone();
t_677 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C1(v_676)) };
r_679 = Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C0(t_677)) };
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
v_678 = __f0.clone();
r_679 = Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C1(v_678)) };
}
_ => {
__nm_trap();
}
}
}
r_680 = r_679;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_680;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b0cdcc13::C0(__f0) => {
v_681 = __f0.clone();
t_682 = t_573.f_0.clone();
t_683 = t_573.f_1.clone();
t_684 = t_573.f_3.clone();
t_685 = t_573.f_5.clone();
t_686 = t_573.f_8.clone();
x_687 = Tstrata_types_QueryDef { f_0: t_682, f_1: t_683, f_2: v_582, f_3: t_684, f_4: v_603, f_5: t_685, f_6: v_670, f_7: v_681, f_8: t_686 };
t_688 = k_strata_types_QueryDef_eq_7e1e37d1_u(x_687.clone(), t_573.clone());
t_689 = ((t_688) ^ (1u8));
if (t_689) != 0 {
t_690 = v_577.f_0.clone();
t_691 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_692 = t_690.f_8.clone();
t_693 = t_573.f_0.clone();
t_694 = k_std_map_insert_484331b6_u(t_691, t_692, t_693, x_687);
t_695 = Tstrata_types_TenantSchema { f_8: t_694, ..t_690 };
t_696 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_697 = v_577.f_1.clone();
t_698 = t_573.f_0.clone();
t_699 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_698)) };
t_700 = k_std_set_insert_a9d5ad60_u(t_696, t_697, t_699);
t_701 = Tstd_Tuple2_4e5103a2 { f_0: t_695, f_1: t_700 };
r_705 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_701)) };
} else {
t_702 = v_577.f_0.clone();
t_703 = v_577.f_1.clone();
t_704 = Tstd_Tuple2_4e5103a2 { f_0: t_702, f_1: t_703 };
r_705 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_704)) };
}
r_712 = r_705;
}
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
v_706 = __f0.clone();
t_707 = t_573.f_0.clone();
t_708 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_707)) };
t_709 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_708);
t_710 = __nm_cat(&*(t_709), &*(Arc::<str>::from(": ")));
t_711 = __nm_cat(&*(t_710), &*(v_706));
r_712 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_711)) };
}
_ => {
__nm_trap();
}
}
}
r_719 = r_712;
}
__nm_Tstrata_types_Result_358e0e88::C1(__f0) => {
v_713 = __f0.clone();
t_714 = t_573.f_0.clone();
t_715 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_714)) };
t_716 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_715);
t_717 = __nm_cat(&*(t_716), &*(Arc::<str>::from(": ")));
t_718 = __nm_cat(&*(t_717), &*(v_713));
r_719 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_718)) };
}
_ => {
__nm_trap();
}
}
}
r_726 = r_719;
}
__nm_Tstrata_types_Result_0debdeea::C1(__f0) => {
v_720 = __f0.clone();
t_721 = t_573.f_0.clone();
t_722 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_721)) };
t_723 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_722);
t_724 = __nm_cat(&*(t_723), &*(Arc::<str>::from(": ")));
t_725 = __nm_cat(&*(t_724), &*(v_720));
r_726 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_725)) };
}
_ => {
__nm_trap();
}
}
}
r_733 = r_726;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
v_727 = __f0.clone();
t_728 = t_573.f_0.clone();
t_729 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_728)) };
t_730 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_729);
t_731 = __nm_cat(&*(t_730), &*(Arc::<str>::from(": ")));
t_732 = __nm_cat(&*(t_731), &*(v_727));
r_733 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_732)) };
}
_ => {
__nm_trap();
}
}
}
r_735 = r_733;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_734 = __f0.clone();
r_735 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_734)) };
}
_ => {
__nm_trap();
}
}
}
t_572 = r_735;
t_574 = (t_574).wrapping_add(1u64);
}
t_736 = t_572;
t_738 = 0u64;
t_739 = (t_8.len() as u64);
'l_L_740: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_738) >= (t_739)) as u8)) != 0 {
break 'l_L_740;
} else {
}
t_737 = t_8[__nm_ix(t_738)].clone();
{ let __nm_s = t_736;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_741 = __f0.clone();
t_742 = t_737.f_3.clone();
t_743 = k_std_map_entries_c42aab45(t_742);
t_744 = k_std_map_empty_2f84ad61();
t_745 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C0(t_744)) };
t_746 = t_745;
t_748 = 0u64;
t_749 = (t_743.len() as u64);
'l_L_750: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_748) >= (t_749)) as u8)) != 0 {
break 'l_L_750;
} else {
}
t_747 = t_743[__nm_ix(t_748)].clone();
{ let __nm_s = t_746;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9fde56c7::C0(__f0) => {
v_751 = __f0.clone();
t_752 = t_747.f_1.clone();
t_753 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_754 = a1.f_8.clone();
t_755 = t_752.f_0.clone();
t_756 = k_std_map_get_44a7418e_u(t_753, t_754, t_755);
{ let __nm_s = t_756;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
t_757 = t_747.f_1.clone();
r_778 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C0(t_757)) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_758 = __f0.clone();
t_759 = v_758.f_1.clone();
t_760 = t_752.f_2.clone();
t_761 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_6.clone(), t_759, t_760);
{ let __nm_s = t_761;
match &*__nm_s.v {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
v_762 = __f0.clone();
t_763 = v_758.f_1.clone();
t_764 = t_752.f_3.clone();
t_765 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_6.clone(), t_763, t_764);
{ let __nm_s = t_765;
match &*__nm_s.v {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
v_766 = __f0.clone();
t_767 = t_752.f_0.clone();
t_768 = t_752.f_1.clone();
t_769 = t_752.f_4.clone();
t_770 = t_752.f_5.clone();
t_771 = t_752.f_6.clone();
t_772 = t_752.f_7.clone();
t_773 = Tstrata_types_ViewSection { f_0: t_767, f_1: t_768, f_2: v_762, f_3: v_766, f_4: t_769, f_5: t_770, f_6: t_771, f_7: t_772 };
r_775 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C0(t_773)) };
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
v_774 = __f0.clone();
r_775 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_774)) };
}
_ => {
__nm_trap();
}
}
}
r_777 = r_775;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
v_776 = __f0.clone();
r_777 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_776)) };
}
_ => {
__nm_trap();
}
}
}
r_778 = r_777;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_778;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ef75d7ff::C0(__f0) => {
v_779 = __f0.clone();
t_780 = v_779.f_1.clone();
t_781 = k_std_map_entries_1d1ceaac(t_780);
t_782 = v_779.f_1.clone();
t_783 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(t_782)) };
t_784 = t_783;
t_786 = 0u64;
t_787 = (t_781.len() as u64);
'l_L_788: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_786) >= (t_787)) as u8)) != 0 {
break 'l_L_788;
} else {
}
t_785 = t_781[__nm_ix(t_786)].clone();
{ let __nm_s = t_784;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ac914ddd::C0(__f0) => {
v_789 = __f0.clone();
t_790 = t_785.f_1.clone();
{ let __nm_s = t_790;
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_791 = __f0.clone();
r_819 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_789)) };
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_792 = __f0.clone();
r_819 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_789)) };
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_793 = __f0.clone();
r_819 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_789)) };
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_794 = __f0.clone();
v_795 = __f1.clone();
t_796 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_797 = t_737.f_3.clone();
t_798 = k_std_map_get_ab55f9eb_u(t_796, t_797, v_794.clone());
{ let __nm_s = t_798;
match &*__nm_s.v {
__nm_Tstd_Option_52fe7aae::C0 => {
r_807 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_52fe7aae::C1(__f0) => {
v_799 = __f0.clone();
t_800 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_801 = a1.f_8.clone();
t_802 = v_799.f_0.clone();
t_803 = k_std_map_get_44a7418e_u(t_800, t_801, t_802);
{ let __nm_s = t_803;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_806 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_804 = __f0.clone();
t_805 = v_804.f_1.clone();
r_806 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_805)) };
}
_ => {
__nm_trap();
}
}
}
r_807 = r_806;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_807;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_817 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_789)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_808 = __f0.clone();
t_809 = k_strata_kernel_rewrite_Sub_text_a353f413_u(x_6.clone(), v_808, v_795);
{ let __nm_s = t_809;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_810 = __f0.clone();
t_811 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_812 = t_785.f_0.clone();
t_813 = Tstrata_types_ArgSource { v: Arc::new(__nm_Tstrata_types_ArgSource::C3(v_794, v_810)) };
t_814 = k_std_map_insert_7d730fc7_u(t_811, v_789, t_812, t_813);
r_816 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(t_814)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_815 = __f0.clone();
r_816 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(v_815)) };
}
_ => {
__nm_trap();
}
}
}
r_817 = r_816;
}
_ => {
__nm_trap();
}
}
}
r_819 = r_817;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_818 = __f0.clone();
r_819 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_789)) };
}
__nm_Tstrata_types_ArgSource::C5 => {
r_819 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_789)) };
}
_ => {
__nm_trap();
}
}
}
r_821 = r_819;
}
__nm_Tstrata_types_Result_ac914ddd::C1(__f0) => {
v_820 = __f0.clone();
r_821 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(v_820)) };
}
_ => {
__nm_trap();
}
}
}
t_784 = r_821;
t_786 = (t_786).wrapping_add(1u64);
}
{ let __nm_s = t_784;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ac914ddd::C0(__f0) => {
v_822 = __f0.clone();
t_823 = v_779.f_0.clone();
t_824 = v_779.f_2.clone();
t_825 = v_779.f_3.clone();
t_826 = v_779.f_4.clone();
t_827 = v_779.f_5.clone();
t_828 = v_779.f_6.clone();
t_829 = v_779.f_7.clone();
t_830 = Tstrata_types_ViewSection { f_0: t_823, f_1: v_822, f_2: t_824, f_3: t_825, f_4: t_826, f_5: t_827, f_6: t_828, f_7: t_829 };
r_832 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C0(t_830)) };
}
__nm_Tstrata_types_Result_ac914ddd::C1(__f0) => {
v_831 = __f0.clone();
r_832 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_831)) };
}
_ => {
__nm_trap();
}
}
}
r_834 = r_832;
}
__nm_Tstrata_types_Result_ef75d7ff::C1(__f0) => {
v_833 = __f0.clone();
r_834 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_833)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_834;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ef75d7ff::C0(__f0) => {
v_835 = __f0.clone();
t_836 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_837 = t_747.f_0.clone();
t_838 = k_std_map_insert_0e6b8331_u(t_836, v_751, t_837, v_835);
r_840 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C0(t_838)) };
}
__nm_Tstrata_types_Result_ef75d7ff::C1(__f0) => {
v_839 = __f0.clone();
r_840 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C1(v_839)) };
}
_ => {
__nm_trap();
}
}
}
r_842 = r_840;
}
__nm_Tstrata_types_Result_9fde56c7::C1(__f0) => {
v_841 = __f0.clone();
r_842 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C1(v_841)) };
}
_ => {
__nm_trap();
}
}
}
t_746 = r_842;
t_748 = (t_748).wrapping_add(1u64);
}
{ let __nm_s = t_746;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9fde56c7::C0(__f0) => {
v_843 = __f0.clone();
t_844 = t_737.f_0.clone();
t_845 = t_737.f_1.clone();
t_846 = t_737.f_2.clone();
t_847 = Tstrata_types_ViewDef { f_0: t_844, f_1: t_845, f_2: t_846, f_3: v_843 };
r_849 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C0(t_847)) };
}
__nm_Tstrata_types_Result_9fde56c7::C1(__f0) => {
v_848 = __f0.clone();
r_849 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_848)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_849;
match &*__nm_s.v {
__nm_Tstrata_types_Result_cc5ebdc6::C0(__f0) => {
v_850 = __f0.clone();
t_851 = k_strata_types_ViewDef_eq_a25380da_u(v_850.clone(), t_737.clone());
t_852 = ((t_851) ^ (1u8));
if (t_852) != 0 {
t_853 = v_741.f_0.clone();
t_854 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_855 = t_853.f_9.clone();
t_856 = t_737.f_0.clone();
t_857 = k_std_map_insert_7a2e7165_u(t_854, t_855, t_856, v_850);
t_858 = Tstrata_types_TenantSchema { f_9: t_857, ..t_853 };
t_859 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_860 = v_741.f_1.clone();
t_861 = t_737.f_0.clone();
t_862 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C5(t_861)) };
t_863 = k_std_set_insert_a9d5ad60_u(t_859, t_860, t_862);
t_864 = Tstd_Tuple2_4e5103a2 { f_0: t_858, f_1: t_863 };
r_868 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_864)) };
} else {
t_865 = v_741.f_0.clone();
t_866 = v_741.f_1.clone();
t_867 = Tstd_Tuple2_4e5103a2 { f_0: t_865, f_1: t_866 };
r_868 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_867)) };
}
r_875 = r_868;
}
__nm_Tstrata_types_Result_cc5ebdc6::C1(__f0) => {
v_869 = __f0.clone();
t_870 = t_737.f_0.clone();
t_871 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C5(t_870)) };
t_872 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_871);
t_873 = __nm_cat(&*(t_872), &*(Arc::<str>::from(": ")));
t_874 = __nm_cat(&*(t_873), &*(v_869));
r_875 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_874)) };
}
_ => {
__nm_trap();
}
}
}
r_877 = r_875;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_876 = __f0.clone();
r_877 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_876)) };
}
_ => {
__nm_trap();
}
}
}
t_736 = r_877;
t_738 = (t_738).wrapping_add(1u64);
}
x_878 = t_736;
t_879 = a1.f_10.clone();
{ let __nm_s = t_879;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_941 = x_878;
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_880 = __f0.clone();
t_881 = k_std_map_values_bef05adb(v_880);
t_882 = x_878;
t_884 = 0u64;
t_885 = (t_881.len() as u64);
'l_L_886: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_884) >= (t_885)) as u8)) != 0 {
break 'l_L_886;
} else {
}
t_883 = t_881[__nm_ix(t_884)].clone();
{ let __nm_s = t_882;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_887 = __f0.clone();
t_888 = t_883.f_1.clone();
{ let __nm_s = t_888;
match &*__nm_s.v {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_889 = __f0.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_889)) };
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_890 = __f0.clone();
v_891 = __f1.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_890)) };
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_892 = __f0.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_892)) };
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_893 = __f0.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_894 = __f0.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_895 = __f0.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_896 = __f0.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_897 = __f0.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_898 = __f0.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_899 = __f0.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
_ => {
__nm_trap();
}
}
}
t_901 = t_883.f_2.clone();
t_902 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_6.clone(), r_900, t_901);
{ let __nm_s = t_902;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
v_903 = __f0.clone();
t_904 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_905 = t_883.f_2.clone();
t_906 = k_std_Option_eq_bcc6a724_u(t_904, v_903.clone(), t_905);
t_907 = ((t_906) ^ (1u8));
if (t_907) != 0 {
t_908 = v_887.f_0.clone();
t_909 = t_908.f_10.clone();
{ let __nm_s = t_909;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_920 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) };
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_910 = __f0.clone();
x_911 = v_910;
t_912 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
t_913 = t_883.f_0.clone();
t_914 = k_std_map_get_09e8d271_u(t_912, x_911.clone(), t_913);
{ let __nm_s = t_914;
match &*__nm_s.v {
__nm_Tstd_Option_39bada3f::C0 => {
r_919 = x_911;
}
__nm_Tstd_Option_39bada3f::C1(__f0) => {
v_915 = __f0.clone();
t_916 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
t_917 = t_883.f_0.clone();
t_918 = Tstrata_types_TriggerDef { f_2: v_903, ..v_915 };
r_919 = k_std_map_insert_c0c5a642_u(t_916, x_911, t_917, t_918);
}
_ => {
__nm_trap();
}
}
}
r_920 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C1(r_919)) };
}
_ => {
__nm_trap();
}
}
}
t_921 = Tstrata_types_TenantSchema { f_10: r_920, ..t_908 };
t_922 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_923 = v_887.f_1.clone();
t_924 = t_883.f_0.clone();
t_925 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C3(t_924)) };
t_926 = k_std_set_insert_a9d5ad60_u(t_922, t_923, t_925);
t_927 = Tstd_Tuple2_4e5103a2 { f_0: t_921, f_1: t_926 };
r_931 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_927)) };
} else {
t_928 = v_887.f_0.clone();
t_929 = v_887.f_1.clone();
t_930 = Tstd_Tuple2_4e5103a2 { f_0: t_928, f_1: t_929 };
r_931 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_930)) };
}
r_938 = r_931;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
v_932 = __f0.clone();
t_933 = t_883.f_0.clone();
t_934 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C3(t_933)) };
t_935 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_934);
t_936 = __nm_cat(&*(t_935), &*(Arc::<str>::from(": ")));
t_937 = __nm_cat(&*(t_936), &*(v_932));
r_938 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_937)) };
}
_ => {
__nm_trap();
}
}
}
r_940 = r_938;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_939 = __f0.clone();
r_940 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_939)) };
}
_ => {
__nm_trap();
}
}
}
t_882 = r_940;
t_884 = (t_884).wrapping_add(1u64);
}
r_941 = t_882;
}
_ => {
__nm_trap();
}
}
}
x_942 = r_941;
t_943 = a1.f_11.clone();
{ let __nm_s = t_943;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_1128 = x_942;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_944 = __f0.clone();
t_945 = k_std_map_values_e7ba4442(v_944);
t_946 = x_942;
t_948 = 0u64;
t_949 = (t_945.len() as u64);
'l_L_950: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_948) >= (t_949)) as u8)) != 0 {
break 'l_L_950;
} else {
}
t_947 = t_945[__nm_ix(t_948)].clone();
{ let __nm_s = t_946;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_951 = __f0.clone();
t_952 = t_947.f_0.clone();
t_953 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_952);
t_954 = t_947.f_3.clone();
t_955 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_6.clone(), t_953, t_954);
{ let __nm_s = t_955;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
v_956 = __f0.clone();
t_957 = t_947.f_5.clone();
t_958 = k_std_map_entries_34121954(t_957);
t_959 = t_947.f_5.clone();
t_960 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C0(t_959)) };
t_961 = t_960;
t_963 = 0u64;
t_964 = (t_958.len() as u64);
'l_L_965: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_963) >= (t_964)) as u8)) != 0 {
break 'l_L_965;
} else {
}
t_962 = t_958[__nm_ix(t_963)].clone();
{ let __nm_s = t_961;
match &*__nm_s.v {
__nm_Tstrata_types_Result_db3949fc::C0(__f0) => {
v_966 = __f0.clone();
t_967 = t_962.f_1.clone();
t_968 = t_967.f_0.clone();
{ let __nm_s = t_968;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_969 = __f0.clone();
v_970 = __f1.clone();
t_971 = t_947.f_0.clone();
t_972 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_971);
t_973 = k_strata_kernel_rewrite_Sub_keys_e509b134_u(x_6.clone(), v_969.clone(), t_972, v_970);
{ let __nm_s = t_973;
match &*__nm_s.v {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
v_974 = __f0.clone();
t_975 = Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C0(v_969, v_974)) };
r_977 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_975)) };
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
v_976 = __f0.clone();
r_977 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(v_976)) };
}
_ => {
__nm_trap();
}
}
}
r_1068 = r_977;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_978 = __f0.clone();
v_979 = __f1.clone();
v_980 = __f2.clone();
t_981 = t_947.f_0.clone();
t_982 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_981);
t_983 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_6.clone(), t_982, v_979);
{ let __nm_s = t_983;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_984 = __f0.clone();
t_985 = t_947.f_0.clone();
t_986 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_985);
t_987 = k_strata_kernel_rewrite_Sub_keys_e509b134_u(x_6.clone(), v_978.clone(), t_986, v_980);
{ let __nm_s = t_987;
match &*__nm_s.v {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
v_988 = __f0.clone();
t_989 = Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C1(v_978, v_984, v_988)) };
r_991 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_989)) };
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
v_990 = __f0.clone();
r_991 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(v_990)) };
}
_ => {
__nm_trap();
}
}
}
r_993 = r_991;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_992 = __f0.clone();
r_993 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(v_992)) };
}
_ => {
__nm_trap();
}
}
}
r_1068 = r_993;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_994 = __f0.clone();
v_995 = __f1.clone();
t_996 = t_947.f_0.clone();
t_997 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_996);
t_998 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_6.clone(), t_997, v_995);
{ let __nm_s = t_998;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_999 = __f0.clone();
t_1000 = Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C2(v_994, v_999)) };
r_1002 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1000)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_1001 = __f0.clone();
r_1002 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(v_1001)) };
}
_ => {
__nm_trap();
}
}
}
r_1068 = r_1002;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_1003 = __f0.clone();
v_1004 = __f1.clone();
v_1005 = __f2.clone();
v_1006 = __f3.clone();
t_1007 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1007)) };
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_1008 = __f0.clone();
v_1009 = __f1.clone();
v_1010 = __f2.clone();
v_1011 = __f3.clone();
v_1012 = __f4.clone();
t_1013 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1013)) };
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_1014 = __f0.clone();
v_1015 = __f1.clone();
v_1016 = __f2.clone();
v_1017 = __f3.clone();
t_1018 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1018)) };
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_1019 = __f0.clone();
v_1020 = __f1.clone();
v_1021 = __f2.clone();
v_1022 = __f3.clone();
v_1023 = __f4.clone();
v_1024 = __f5.clone();
v_1025 = __f6.clone();
t_1026 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1026)) };
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_1027 = __f0.clone();
v_1028 = __f1.clone();
t_1029 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1029)) };
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_1030 = __f0.clone();
t_1031 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1031)) };
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_1032 = __f0.clone();
t_1033 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1033)) };
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_1034 = __f0.clone();
v_1035 = __f1.clone();
v_1036 = __f2.clone();
v_1037 = __f3.clone();
v_1038 = __f4.clone();
{ let __nm_s = v_1035;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_1039 = t_967.f_0.clone();
r_1054 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1039)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_1040 = __f0.clone();
t_1041 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_1040.clone())) };
t_1042 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_6.clone(), t_1041, v_1034);
{ let __nm_s = t_1042;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_1043 = __f0.clone();
t_1044 = t_947.f_0.clone();
t_1045 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_1044);
t_1046 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_6.clone(), t_1045, v_1036);
{ let __nm_s = t_1046;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
v_1047 = __f0.clone();
t_1048 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_1040)) };
t_1049 = Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C10(v_1043, t_1048, v_1047, v_1037, v_1038)) };
r_1051 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1049)) };
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
v_1050 = __f0.clone();
r_1051 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(v_1050)) };
}
_ => {
__nm_trap();
}
}
}
r_1053 = r_1051;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_1052 = __f0.clone();
r_1053 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(v_1052)) };
}
_ => {
__nm_trap();
}
}
}
r_1054 = r_1053;
}
_ => {
__nm_trap();
}
}
}
r_1068 = r_1054;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_1055 = __f0.clone();
v_1056 = __f1.clone();
v_1057 = __f2.clone();
t_1058 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1058)) };
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_1059 = __f0.clone();
v_1060 = __f1.clone();
v_1061 = __f2.clone();
v_1062 = __f3.clone();
t_1063 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1063)) };
}
__nm_Tstrata_types_AutomationStep::C13 => {
t_1064 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1064)) };
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_1065 = __f0.clone();
v_1066 = __f1.clone();
t_1067 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1067)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1068;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11cfdfbe::C0(__f0) => {
v_1069 = __f0.clone();
t_1070 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_1071 = t_962.f_0.clone();
t_1072 = t_967.f_1.clone();
t_1073 = t_967.f_2.clone();
t_1074 = t_967.f_3.clone();
t_1075 = t_967.f_4.clone();
t_1076 = Tstrata_types_AutomationStepDef { f_0: v_1069, f_1: t_1072, f_2: t_1073, f_3: t_1074, f_4: t_1075 };
t_1077 = k_std_map_insert_98859d7c_u(t_1070, v_966, t_1071, t_1076);
r_1079 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C0(t_1077)) };
}
__nm_Tstrata_types_Result_11cfdfbe::C1(__f0) => {
v_1078 = __f0.clone();
r_1079 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C1(v_1078)) };
}
_ => {
__nm_trap();
}
}
}
r_1081 = r_1079;
}
__nm_Tstrata_types_Result_db3949fc::C1(__f0) => {
v_1080 = __f0.clone();
r_1081 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C1(v_1080)) };
}
_ => {
__nm_trap();
}
}
}
t_961 = r_1081;
t_963 = (t_963).wrapping_add(1u64);
}
{ let __nm_s = t_961;
match &*__nm_s.v {
__nm_Tstrata_types_Result_db3949fc::C0(__f0) => {
v_1082 = __f0.clone();
t_1083 = t_947.f_0.clone();
t_1084 = t_947.f_1.clone();
t_1085 = t_947.f_2.clone();
t_1086 = t_947.f_4.clone();
t_1087 = t_947.f_6.clone();
t_1088 = t_947.f_7.clone();
t_1089 = t_947.f_8.clone();
t_1090 = t_947.f_9.clone();
x_1091 = Tstrata_types_AutomationDef { f_0: t_1083, f_1: t_1084, f_2: t_1085, f_3: v_956, f_4: t_1086, f_5: v_1082, f_6: t_1087, f_7: t_1088, f_8: t_1089, f_9: t_1090 };
t_1092 = k_strata_types_AutomationDef_eq_f187706c_u(x_1091.clone(), t_947.clone());
t_1093 = ((t_1092) ^ (1u8));
if (t_1093) != 0 {
t_1094 = v_951.f_0.clone();
t_1095 = t_1094.f_11.clone();
{ let __nm_s = t_1095;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_1100 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) };
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_1096 = __f0.clone();
t_1097 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_1098 = t_947.f_0.clone();
t_1099 = k_std_map_insert_7e1520b1_u(t_1097, v_1096, t_1098, x_1091);
r_1100 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C1(t_1099)) };
}
_ => {
__nm_trap();
}
}
}
t_1101 = Tstrata_types_TenantSchema { f_11: r_1100, ..t_1094 };
t_1102 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_1103 = v_951.f_1.clone();
t_1104 = t_947.f_0.clone();
t_1105 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C4(t_1104)) };
t_1106 = k_std_set_insert_a9d5ad60_u(t_1102, t_1103, t_1105);
t_1107 = Tstd_Tuple2_4e5103a2 { f_0: t_1101, f_1: t_1106 };
r_1111 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_1107)) };
} else {
t_1108 = v_951.f_0.clone();
t_1109 = v_951.f_1.clone();
t_1110 = Tstd_Tuple2_4e5103a2 { f_0: t_1108, f_1: t_1109 };
r_1111 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_1110)) };
}
r_1118 = r_1111;
}
__nm_Tstrata_types_Result_db3949fc::C1(__f0) => {
v_1112 = __f0.clone();
t_1113 = t_947.f_0.clone();
t_1114 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C4(t_1113)) };
t_1115 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_1114);
t_1116 = __nm_cat(&*(t_1115), &*(Arc::<str>::from(": ")));
t_1117 = __nm_cat(&*(t_1116), &*(v_1112));
r_1118 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_1117)) };
}
_ => {
__nm_trap();
}
}
}
r_1125 = r_1118;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
v_1119 = __f0.clone();
t_1120 = t_947.f_0.clone();
t_1121 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C4(t_1120)) };
t_1122 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_1121);
t_1123 = __nm_cat(&*(t_1122), &*(Arc::<str>::from(": ")));
t_1124 = __nm_cat(&*(t_1123), &*(v_1119));
r_1125 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_1124)) };
}
_ => {
__nm_trap();
}
}
}
r_1127 = r_1125;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_1126 = __f0.clone();
r_1127 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_1126)) };
}
_ => {
__nm_trap();
}
}
}
t_946 = r_1127;
t_948 = (t_948).wrapping_add(1u64);
}
r_1128 = t_946;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1128;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_1129 = __f0.clone();
t_1130 = v_1129.f_1.clone();
t_1131 = k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u(a1, t_1130);
t_1132 = Tstrata_types_Result_af8d8444 { v: Arc::new(__nm_Tstrata_types_Result_af8d8444::C0(t_1131)) };
t_1133 = v_1129.f_0.clone();
r_1136 = Tstd_Tuple2_5af82ece { f_0: t_1132, f_1: t_1133 };
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_1134 = __f0.clone();
t_1135 = Tstrata_types_Result_af8d8444 { v: Arc::new(__nm_Tstrata_types_Result_af8d8444::C1(v_1134)) };
r_1136 = Tstd_Tuple2_5af82ece { f_0: t_1135, f_1: a1 };
}
_ => {
__nm_trap();
}
}
}
r_1139 = r_1136;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_1137 = __f0.clone();
t_1138 = Tstrata_types_Result_af8d8444 { v: Arc::new(__nm_Tstrata_types_Result_af8d8444::C1(v_1137)) };
r_1139 = Tstd_Tuple2_5af82ece { f_0: t_1138, f_1: a1 };
}
_ => {
__nm_trap();
}
}
}
r_1140 = r_1139;
}
return r_1140;
}

