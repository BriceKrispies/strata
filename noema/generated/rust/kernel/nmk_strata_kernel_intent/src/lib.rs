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

pub fn k_strata_kernel_intent_Check_fail_a37ca752_u(mut a0: Arc<str>, mut a1: Arc<str>) -> Tstrata_types_Check {
return Tstrata_types_Check { f_0: a0, f_1: 0u8, f_2: a1 };
}

pub fn k_strata_kernel_intent_Check_pass_7f0fbc71_u(mut a0: Arc<str>, mut a1: Arc<str>) -> Tstrata_types_Check {
return Tstrata_types_Check { f_0: a0, f_1: 1u8, f_2: a1 };
}

pub fn k_strata_kernel_intent_DomainError_describ_6f64c79e(mut a0: Tstrata_types_DomainError) -> Arc<str> {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_types_ErrorKind_76831db8(t_0);
t_2 = __nm_cat(&*(t_1), &*(Arc::<str>::from(": ")));
t_3 = a0.f_1.clone();
return __nm_cat(&*(t_2), &*(t_3));
}

pub fn k_strata_kernel_intent_DomainError_new_996df661_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<str>) -> Tstrata_types_DomainError {
let mut t_0: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_1 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
return Tstrata_types_DomainError { f_0: a0, f_1: a1, f_2: t_0, f_3: t_1 };
}

pub fn k_strata_kernel_intent_DomainError_with_f1ef788b(mut a0: Tstrata_types_DomainError) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_DomainError> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Check>>| -> Tstrata_types_DomainError { k_strata_kernel_intent_DomainError_with_f1ef788b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_DomainError>) };
}

pub fn k_strata_kernel_intent_DomainError_with_f1ef788b_l_0(mut cp_1: Tstrata_types_DomainError, mut a0: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_DomainError {
return Tstrata_types_DomainError { f_2: a0, ..cp_1 };
}

pub fn k_strata_kernel_intent_DomainError_with_f1ef788b_u(mut a0: Tstrata_types_DomainError, mut a1: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_DomainError {
return Tstrata_types_DomainError { f_2: a1, ..a0 };
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd(mut a0: Tstrata_types_Intent) -> Arc<str> {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_2: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_3: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_4: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_13: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_26: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_27: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_32: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_33: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_36: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_37: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_38: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_39: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_40: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_41: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_42: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_43: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_44: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_45: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_46: u64 = 0u64;
let mut v_47: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_48: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut v_50: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_51: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_52: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_53: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_58: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_59: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_60: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_61: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_62: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_63: u64 = 0u64;
let mut v_64: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_65: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_66: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_68: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_68 = Arc::<str>::from("create_tenant");
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
v_4 = __f2.clone();
r_68 = Arc::<str>::from("change_schema");
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
r_68 = Arc::<str>::from("assign_role");
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
v_10 = __f3.clone();
r_68 = Arc::<str>::from("assign_scoped_role");
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
r_68 = Arc::<str>::from("revoke_role");
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_68 = Arc::<str>::from("define_team");
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_68 = Arc::<str>::from("assign_team_role");
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_68 = Arc::<str>::from("revoke_team_role");
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_68 = Arc::<str>::from("add_team_member");
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_68 = Arc::<str>::from("remove_team_member");
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
v_25 = __f2.clone();
r_68 = Arc::<str>::from("create_invitation");
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_26 = __f0.clone();
r_68 = Arc::<str>::from("redeem_invitation");
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_27 = __f0.clone();
r_68 = Arc::<str>::from("revoke_invitation");
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_68 = Arc::<str>::from("create_record");
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
v_32 = __f2.clone();
v_33 = __f3.clone();
r_68 = Arc::<str>::from("update_record");
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
v_36 = __f2.clone();
r_68 = Arc::<str>::from("delete_record");
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
v_39 = __f2.clone();
v_40 = __f3.clone();
v_41 = __f4.clone();
r_68 = Arc::<str>::from("erase_subject");
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
v_44 = __f2.clone();
v_45 = __f3.clone();
v_46 = __f4.clone();
r_68 = Arc::<str>::from("write_setting");
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
v_49 = __f2.clone();
r_68 = Arc::<str>::from("invoke_operation");
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_50 = __f0.clone();
r_68 = Arc::<str>::from("post_ledger");
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_51 = __f0.clone();
r_68 = Arc::<str>::from("post_ledger_transaction");
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
r_68 = Arc::<str>::from("expire_ledger");
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_68 = Arc::<str>::from("expire_records");
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
r_68 = Arc::<str>::from("refresh_computed");
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
v_60 = __f2.clone();
r_68 = Arc::<str>::from("file_hold");
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
v_63 = __f2.clone();
v_64 = __f3.clone();
r_68 = Arc::<str>::from("decide_hold");
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
v_67 = __f2.clone();
r_68 = Arc::<str>::from("revoke_scoped_role");
}
_ => {
__nm_trap();
}
}
}
return r_68;
}

