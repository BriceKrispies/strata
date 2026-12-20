#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;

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

