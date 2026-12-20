#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_append_only_declared_38ed2018(mut a0: Tstrata_types_TenantSchema) -> Tstd_Set_ea0251ef {
let mut t_0: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_2: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_3: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_4: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_9: u8 = 0u8;
let mut t_10: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_12: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_13: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
t_0 = a0.f_1.clone();
t_1 = k_std_map_values_0e7cc881(t_0);
t_2 = k_std_set_empty_a40026b3();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.append_only.declared");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = t_4.f_10.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_13 = t_3;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_9 = __f0.clone();
if (v_9) != 0 {
t_10 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_11 = t_4.f_0.clone();
r_12 = k_std_set_insert_05310601_u(t_10, t_3, t_11);
} else {
r_12 = t_3;
}
r_13 = r_12;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_13;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_append_only_guard_35a2ce08_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_TransitionResult) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_4: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_6: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_7: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_13: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_14: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_15: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_16: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_17: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_19: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_20: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_21: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_22: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_23: Arc<str> = Arc::<str>::from("");
let mut v_24: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_25: u64 = 0u64;
let mut v_26: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_27: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_28: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut x_29: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut x_32: u8 = 0u8;
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut v_34: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_35: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_36: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_37: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_38: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_39: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_40: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_41: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_45: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_46: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_47: Arc<str> = Arc::<str>::from("");
let mut v_48: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_49: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_50: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_51: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_52: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_53: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_54: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_55: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_56: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_57: Arc<str> = Arc::<str>::from("");
let mut v_58: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_59: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_60: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_65: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_66: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_68: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_69: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_70: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_71: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_72: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_73: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_74: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_75: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_76: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_77: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_78: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_79: u64 = 0u64;
let mut v_80: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_81: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_82: Arc<str> = Arc::<str>::from("");
let mut v_83: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_84: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_85: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_86: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_88: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_89: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_90: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_91: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_92: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_93: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_94: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_95: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_96: u64 = 0u64;
let mut v_97: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_98: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_99: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_100: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_101: u8 = 0u8;
let mut x_102: u8 = 0u8;
let mut t_103: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_104: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_105: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_106: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_107: u64 = 0u64;
let mut t_108: u64 = 0u64;
let mut v_110: Arc<str> = Arc::<str>::from("");
let mut v_111: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_112: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_113: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_114: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_115: u64 = 0u64;
let mut t_116: u8 = 0u8;
let mut t_117: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_119: u8 = 0u8;
let mut t_120: u8 = 0u8;
let mut t_121: u8 = 0u8;
let mut t_122: u8 = 0u8;
let mut t_123: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_126: u64 = 0u64;
let mut t_127: Big = Big::default();
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_133: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_134: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_135: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_136: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_137: u8 = 0u8;
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: u64 = 0u64;
let mut t_140: Big = Big::default();
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_146: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_147: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_148: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_149: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_150: Arc<str> = Arc::<str>::from("");
let mut v_151: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_152: u64 = 0u64;
let mut v_153: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_154: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_155: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_156: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_157: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut x_158: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_159: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_160: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_161: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_162: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_162 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_1 = __f0.clone();
t_2 = a2.f_0.clone();
t_3 = v_1.f_5.clone();
x_4 = k_strata_kernel_append_only_declared_38ed2018(t_3);
t_5 = t_2.f_5.clone();
t_6 = x_4;
t_8 = 0u64;
t_9 = (t_5.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.append_only.guard");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_5[__nm_ix(t_8)].clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_11 = __f0.clone();
r_28 = t_6;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_append_only_declared_38ed2018(v_12);
r_28 = k_std_set_union_60885a0e_u(t_13, t_6, t_14);
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_28 = t_6;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_17 = __f0.clone();
r_28 = t_6;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
r_28 = t_6;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_20 = __f0.clone();
r_28 = t_6;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
v_23 = __f2.clone();
r_28 = t_6;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
r_28 = t_6;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_26 = __f0.clone();
r_28 = t_6;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_27 = __f0.clone();
r_28 = t_6;
}
_ => {
__nm_trap();
}
}
}
t_6 = r_28;
t_8 = (t_8).wrapping_add(1u64);
}
x_29 = t_6;
t_30 = k_std_set_size_6b6855a1(x_29.clone());
t_31 = Big::S(0i64);
x_32 = __nm_beq(t_30, t_31);
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
v_37 = __f2.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
v_42 = __f2.clone();
v_43 = __f3.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
v_58 = __f2.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_59 = __f0.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_60 = __f0.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
v_65 = __f2.clone();
v_66 = __f3.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
v_69 = __f2.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_70 = __f0.clone();
v_71 = __f1.clone();
v_72 = __f2.clone();
v_73 = __f3.clone();
v_74 = __f4.clone();
r_101 = 1u8;
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
v_77 = __f2.clone();
v_78 = __f3.clone();
v_79 = __f4.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
v_82 = __f2.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_83 = __f0.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_84 = __f0.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_87 = __f0.clone();
v_88 = __f1.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_89 = __f0.clone();
v_90 = __f1.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_91 = __f0.clone();
v_92 = __f1.clone();
v_93 = __f2.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_94 = __f0.clone();
v_95 = __f1.clone();
v_96 = __f2.clone();
v_97 = __f3.clone();
r_101 = 0u8;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_98 = __f0.clone();
v_99 = __f1.clone();
v_100 = __f2.clone();
r_101 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_102 = r_101;
t_103 = t_2.f_5.clone();
t_104 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_105 = t_104;
t_107 = 0u64;
t_108 = (t_103.len() as u64);
'l_L_109: loop {
__nm_tick("strata.kernel.append_only.guard");
if ((((t_107) >= (t_108)) as u8)) != 0 {
break 'l_L_109;
} else {
}
t_106 = t_103[__nm_ix(t_107)].clone();
{ let __nm_s = t_105.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
{ let __nm_s = t_106;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_110 = __f0.clone();
r_155 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_111 = __f0.clone();
r_155 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_112 = __f0.clone();
v_113 = __f1.clone();
r_155 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_114 = __f0.clone();
t_115 = v_114.f_2.clone();
t_116 = (((1u64) < (t_115)) as u8);
t_117 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_118 = v_114.f_1.clone();
t_119 = k_std_set_has_8a7a6b7d_u(t_117, x_29.clone(), t_118);
t_120 = ((t_116) & (t_119));
t_121 = ((x_102) ^ (1u8));
t_122 = ((t_120) & (t_121));
if (t_122) != 0 {
t_123 = v_114.f_1.clone();
t_124 = t_123.f_0.clone();
t_125 = v_114.f_0.clone();
t_126 = t_125.f_0.clone();
t_127 = __nm_bofu(((t_126) as u128));
t_128 = __nm_bdec(t_127);
t_129 = __nm_cat(&*(t_128), &*(Arc::<str>::from(" cannot be updated")));
t_130 = __nm_cat(&*(Arc::<str>::from(" is append-only: record ")), &*(t_129));
t_131 = __nm_cat(&*(t_124), &*(t_130));
t_132 = k_strata_kernel_append_only_refusal_72671436_u(Arc::<str>::from("append_only:no_update"), t_131);
r_133 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_132)) };
} else {
r_133 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
r_155 = r_133;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
t_136 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_137 = k_std_set_has_8a7a6b7d_u(t_136, x_29.clone(), v_134.clone());
if (t_137) != 0 {
t_138 = v_134.f_0.clone();
t_139 = v_135.f_0.clone();
t_140 = __nm_bofu(((t_139) as u128));
t_141 = __nm_bdec(t_140);
t_142 = __nm_cat(&*(t_141), &*(Arc::<str>::from(" cannot be deleted")));
t_143 = __nm_cat(&*(Arc::<str>::from(" is append-only: record ")), &*(t_142));
t_144 = __nm_cat(&*(t_138), &*(t_143));
t_145 = k_strata_kernel_append_only_refusal_72671436_u(Arc::<str>::from("append_only:no_delete"), t_144);
r_146 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_145)) };
} else {
r_146 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
r_155 = r_146;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_147 = __f0.clone();
r_155 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_148 = __f0.clone();
v_149 = __f1.clone();
v_150 = __f2.clone();
r_155 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_151 = __f0.clone();
v_152 = __f1.clone();
r_155 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_153 = __f0.clone();
r_155 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_154 = __f0.clone();
r_155 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
_ => {
__nm_trap();
}
}
}
r_157 = r_155;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_156 = __f0.clone();
r_157 = t_105;
}
_ => {
__nm_trap();
}
}
}
t_105 = r_157;
t_107 = (t_107).wrapping_add(1u64);
}
x_158 = t_105;
if (x_32) != 0 {
r_161 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
} else {
{ let __nm_s = x_158;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_160 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_159 = __f0.clone();
r_160 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_159)) };
}
_ => {
__nm_trap();
}
}
}
r_161 = r_160;
}
r_162 = r_161;
}
_ => {
__nm_trap();
}
}
}
return r_162;
}

pub fn k_strata_kernel_append_only_is_append_only_1ab4676b(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_kernel_append_only_is_append_only_1ab4676b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
}

pub fn k_strata_kernel_append_only_is_append_only_1ab4676b_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_4: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_6: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
let mut r_9: u8 = 0u8;
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = cp_1.f_1.clone();
t_4 = k_std_map_get_72d7be2b_u(t_2, t_3, a0);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_5 = __f0.clone();
t_6 = v_5.f_10.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_8 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_7 = __f0.clone();
r_8 = v_7;
}
_ => {
__nm_trap();
}
}
}
r_9 = r_8;
}
_ => {
__nm_trap();
}
}
}
return r_9;
}

pub fn k_strata_kernel_append_only_is_append_only_1ab4676b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = k_std_map_get_72d7be2b_u(t_0, t_1, a1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_7 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_3 = __f0.clone();
t_4 = v_3.f_10.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_6 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_5 = __f0.clone();
r_6 = v_5;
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

pub fn k_strata_kernel_append_only_refusal_72671436_u(mut a0: Arc<str>, mut a1: Arc<str>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_0 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C37) };
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = Tstrata_types_Check { f_0: a0, f_1: 0u8, f_2: a1.clone() };
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.append_only.refusal", &mut __t, __v); __t };
t_4 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
return Tstrata_types_DomainError { f_0: t_0, f_1: a1, f_2: t_3, f_3: t_4 };
}

pub fn k_strata_kernel_append_only_restore_refusa_b154b650(mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Tstrata_types_TenantState) -> Tstd_Option_ac72a09a> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantState| -> Tstd_Option_ac72a09a { k_strata_kernel_append_only_restore_refusa_b154b650_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantState) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_kernel_append_only_restore_refusa_b154b650_l_0(mut cp_1: Arc<Vec<Tstrata_types_Record>>, mut a0: Tstrata_types_TenantState) -> Tstd_Option_ac72a09a {
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_9: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_11: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_12: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_13: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_15: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut x_16: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_17: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: Big = Big::default();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut v_27: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut t_32: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: Big = Big::default();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: u64 = 0u64;
let mut t_39: Big = Big::default();
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: u64 = 0u64;
let mut t_42: Big = Big::default();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut r_52: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_53: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_54: Arc<str> = Arc::<str>::from("");
let mut r_55: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_2 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (cp_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.append_only.restore_refusal");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = cp_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_8 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_9 = a0.f_7.clone();
t_10 = t_4.f_1.clone();
t_11 = k_std_map_get_c0f25c9a_u(t_8, t_9, t_10);
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_15 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_14 = t_4.f_0.clone();
r_15 = k_std_map_get_2f66a4fd_u(t_13, v_12, t_14);
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
{ let __nm_s = x_16;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_17 = t_4.f_0.clone();
t_18 = t_17.f_0.clone();
t_19 = __nm_bofu(((t_18) as u128));
t_20 = __nm_bdec(t_19);
t_21 = t_4.f_1.clone();
t_22 = t_21.f_0.clone();
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(", which is append-only and is never removed")));
t_24 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_23));
t_25 = __nm_cat(&*(t_20), &*(t_24));
t_26 = __nm_cat(&*(Arc::<str>::from("AppendOnly: the snapshot lacks record ")), &*(t_25));
r_53 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_26)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_27 = __f0.clone();
t_28 = v_27.f_2.clone();
t_29 = t_4.f_2.clone();
t_30 = (((t_28) == (t_29)) as u8);
t_31 = ((t_30) ^ (1u8));
if (t_31) != 0 {
t_32 = t_4.f_0.clone();
t_33 = t_32.f_0.clone();
t_34 = __nm_bofu(((t_33) as u128));
t_35 = __nm_bdec(t_34);
t_36 = t_4.f_1.clone();
t_37 = t_36.f_0.clone();
t_38 = v_27.f_2.clone();
t_39 = __nm_bofu(((t_38) as u128));
t_40 = __nm_bdec(t_39);
t_41 = t_4.f_2.clone();
t_42 = __nm_bofu(((t_41) as u128));
t_43 = __nm_bdec(t_42);
t_44 = __nm_cat(&*(t_43), &*(Arc::<str>::from(", and an append-only record is never rewritten")));
t_45 = __nm_cat(&*(Arc::<str>::from(", not ")), &*(t_44));
t_46 = __nm_cat(&*(t_40), &*(t_45));
t_47 = __nm_cat(&*(Arc::<str>::from(" at version ")), &*(t_46));
t_48 = __nm_cat(&*(t_37), &*(t_47));
t_49 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_48));
t_50 = __nm_cat(&*(t_35), &*(t_49));
t_51 = __nm_cat(&*(Arc::<str>::from("AppendOnly: the snapshot holds record ")), &*(t_50));
r_52 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_51)) };
} else {
r_52 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_53 = r_52;
}
_ => {
__nm_trap();
}
}
}
r_55 = r_53;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_54 = __f0.clone();
r_55 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_55;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_append_only_restore_refusa_b154b650_u(mut a0: Arc<Vec<Tstrata_types_Record>>, mut a1: Tstrata_types_TenantState) -> Tstd_Option_ac72a09a {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_9: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_10: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_13: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut x_14: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_15: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: Big = Big::default();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_31: u64 = 0u64;
let mut t_32: Big = Big::default();
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: u64 = 0u64;
let mut t_37: Big = Big::default();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: u64 = 0u64;
let mut t_40: Big = Big::default();
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut r_50: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_51: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_52: Arc<str> = Arc::<str>::from("");
let mut r_53: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.append_only.restore_refusal");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_7 = a1.f_7.clone();
t_8 = t_2.f_1.clone();
t_9 = k_std_map_get_c0f25c9a_u(t_6, t_7, t_8);
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_13 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_12 = t_2.f_0.clone();
r_13 = k_std_map_get_2f66a4fd_u(t_11, v_10, t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
{ let __nm_s = x_14;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_15 = t_2.f_0.clone();
t_16 = t_15.f_0.clone();
t_17 = __nm_bofu(((t_16) as u128));
t_18 = __nm_bdec(t_17);
t_19 = t_2.f_1.clone();
t_20 = t_19.f_0.clone();
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(", which is append-only and is never removed")));
t_22 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_21));
t_23 = __nm_cat(&*(t_18), &*(t_22));
t_24 = __nm_cat(&*(Arc::<str>::from("AppendOnly: the snapshot lacks record ")), &*(t_23));
r_51 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_24)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_25 = __f0.clone();
t_26 = v_25.f_2.clone();
t_27 = t_2.f_2.clone();
t_28 = (((t_26) == (t_27)) as u8);
t_29 = ((t_28) ^ (1u8));
if (t_29) != 0 {
t_30 = t_2.f_0.clone();
t_31 = t_30.f_0.clone();
t_32 = __nm_bofu(((t_31) as u128));
t_33 = __nm_bdec(t_32);
t_34 = t_2.f_1.clone();
t_35 = t_34.f_0.clone();
t_36 = v_25.f_2.clone();
t_37 = __nm_bofu(((t_36) as u128));
t_38 = __nm_bdec(t_37);
t_39 = t_2.f_2.clone();
t_40 = __nm_bofu(((t_39) as u128));
t_41 = __nm_bdec(t_40);
t_42 = __nm_cat(&*(t_41), &*(Arc::<str>::from(", and an append-only record is never rewritten")));
t_43 = __nm_cat(&*(Arc::<str>::from(", not ")), &*(t_42));
t_44 = __nm_cat(&*(t_38), &*(t_43));
t_45 = __nm_cat(&*(Arc::<str>::from(" at version ")), &*(t_44));
t_46 = __nm_cat(&*(t_35), &*(t_45));
t_47 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_46));
t_48 = __nm_cat(&*(t_33), &*(t_47));
t_49 = __nm_cat(&*(Arc::<str>::from("AppendOnly: the snapshot holds record ")), &*(t_48));
r_50 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_49)) };
} else {
r_50 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_51 = r_50;
}
_ => {
__nm_trap();
}
}
}
r_53 = r_51;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_52 = __f0.clone();
r_53 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_53;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

