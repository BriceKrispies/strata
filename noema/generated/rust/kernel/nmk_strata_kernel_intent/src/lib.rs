#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_model::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_intent_Check_fail_a37ca752_u(mut a0: Arc<String>, mut a1: Arc<String>) -> Tstrata_types_Check {
return Tstrata_types_Check { f_0: a0, f_1: 0u8, f_2: a1 };
}

pub fn k_strata_kernel_intent_Check_pass_7f0fbc71_u(mut a0: Arc<String>, mut a1: Arc<String>) -> Tstrata_types_Check {
return Tstrata_types_Check { f_0: a0, f_1: 1u8, f_2: a1 };
}

pub fn k_strata_kernel_intent_DomainError_describ_6f64c79e(mut a0: Tstrata_types_DomainError) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_ErrorKind_76831db8(a0.f_0);
t_1 = k_strata_kernel_intent_DomainError_describ_6f64c79e_kc1e9a812();
t_2 = __nm_cat(t_0, &*{t_1});
return __nm_cat(t_2, &*{a0.f_1});
}

fn k_strata_kernel_intent_DomainError_describ_6f64c79e_kc1e9a812__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_intent_DomainError_describ_6f64c79e_kc1e9a812() -> Arc<String> { __nm_konst(17722500729279173139u64, "k_strata_kernel_intent_DomainError_describ_6f64c79e_kc1e9a812", k_strata_kernel_intent_DomainError_describ_6f64c79e_kc1e9a812__nm_init) }

pub fn k_strata_kernel_intent_DomainError_new_996df661_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0();
t_1 = k_strata_kernel_intent_DomainError_new_996df661_u_kbf1f9a11();
return Tstrata_types_DomainError { f_0: a0, f_1: a1, f_2: t_0, f_3: t_1 };
}

fn k_strata_kernel_intent_DomainError_new_996df661_u_kbf1f9a11__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_intent_DomainError_new_996df661_u_kbf1f9a11() -> Tstd_Option_d7d56b19 { __nm_konst(2844043452430258186u64, "k_strata_kernel_intent_DomainError_new_996df661_u_kbf1f9a11", k_strata_kernel_intent_DomainError_new_996df661_u_kbf1f9a11__nm_init) }

fn k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(3814608232335062615u64, "k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0", k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0__nm_init) }

pub fn k_strata_kernel_intent_DomainError_with_f1ef788b(mut a0: Tstrata_types_DomainError) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_DomainError> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Check>>| -> Tstrata_types_DomainError { k_strata_kernel_intent_DomainError_with_f1ef788b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_DomainError>) };
}

pub fn k_strata_kernel_intent_DomainError_with_f1ef788b_l_0(mut cp_1: Tstrata_types_DomainError, mut a0: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_DomainError {
return Tstrata_types_DomainError { f_0: cp_1.f_0, f_1: cp_1.f_1, f_2: a0, f_3: cp_1.f_3 };
}

pub fn k_strata_kernel_intent_DomainError_with_f1ef788b_u(mut a0: Tstrata_types_DomainError, mut a1: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_DomainError {
return Tstrata_types_DomainError { f_0: a0.f_0, f_1: a0.f_1, f_2: a1, f_3: a0.f_3 };
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd(mut a0: Tstrata_types_Intent) -> Arc<String> {
let mut v_0: Arc<String> = Arc::new(String::new());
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
let mut v_14: Arc<String> = Arc::new(String::new());
let mut v_15: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_24: Arc<String> = Arc::new(String::new());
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
let mut v_49: Arc<String> = Arc::new(String::new());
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
let mut r_68: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k0138c542();
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_2 = __f0;
v_3 = __f1;
v_4 = __f2;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k7621e65d();
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_kbebe2499();
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
v_10 = __f3;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k7d84412f();
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_11 = __f0;
v_12 = __f1;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k3392be8b();
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k6abb55fc();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_15 = __f0;
v_16 = __f1;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_kd08b8342();
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k346ac576();
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_kb4fa3b1e();
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_21 = __f0;
v_22 = __f1;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_kea5bc6d7();
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_23 = __f0;
v_24 = __f1;
v_25 = __f2;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_ka70acab1();
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_26 = __f0;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k0f6a530d();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_27 = __f0;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_ka6521552();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_28 = __f0;
v_29 = __f1;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k8272d03f();
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_30 = __f0;
v_31 = __f1;
v_32 = __f2;
v_33 = __f3;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k69c8aca1();
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_34 = __f0;
v_35 = __f1;
v_36 = __f2;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k2c4bd1e3();
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_37 = __f0;
v_38 = __f1;
v_39 = __f2;
v_40 = __f3;
v_41 = __f4;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_kc6795ec4();
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_42 = __f0;
v_43 = __f1;
v_44 = __f2;
v_45 = __f3;
v_46 = __f4;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k3f663747();
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_47 = __f0;
v_48 = __f1;
v_49 = __f2;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_kd3b40c5f();
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_50 = __f0;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_ka7427561();
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_51 = __f0;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k366a8616();
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_52 = __f0;
v_53 = __f1;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k2c37c237();
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_54 = __f0;
v_55 = __f1;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k1087082c();
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_56 = __f0;
v_57 = __f1;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k477c6cb8();
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_58 = __f0;
v_59 = __f1;
v_60 = __f2;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k05d51678();
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_61 = __f0;
v_62 = __f1;
v_63 = __f2;
v_64 = __f3;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k31da0557();
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_65 = __f0;
v_66 = __f1;
v_67 = __f2;
r_68 = k_strata_kernel_intent_Intent_name_5451fcbd_k1c3e4a33();
}
_ => {
__nm_trap();
}
}
}
return r_68;
}

fn k_strata_kernel_intent_Intent_name_5451fcbd_k0138c542__nm_init() -> Arc<String> {
return Arc::new(String::from("create_tenant"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k0138c542() -> Arc<String> { __nm_konst(9119639364918652577u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k0138c542", k_strata_kernel_intent_Intent_name_5451fcbd_k0138c542__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k05d51678__nm_init() -> Arc<String> {
return Arc::new(String::from("file_hold"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k05d51678() -> Arc<String> { __nm_konst(6088618067639437504u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k05d51678", k_strata_kernel_intent_Intent_name_5451fcbd_k05d51678__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k0f6a530d__nm_init() -> Arc<String> {
return Arc::new(String::from("redeem_invitation"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k0f6a530d() -> Arc<String> { __nm_konst(17280523783879344098u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k0f6a530d", k_strata_kernel_intent_Intent_name_5451fcbd_k0f6a530d__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k1087082c__nm_init() -> Arc<String> {
return Arc::new(String::from("expire_records"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k1087082c() -> Arc<String> { __nm_konst(9852511495469832101u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k1087082c", k_strata_kernel_intent_Intent_name_5451fcbd_k1087082c__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k1c3e4a33__nm_init() -> Arc<String> {
return Arc::new(String::from("revoke_scoped_role"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k1c3e4a33() -> Arc<String> { __nm_konst(9631061586231470467u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k1c3e4a33", k_strata_kernel_intent_Intent_name_5451fcbd_k1c3e4a33__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k2c37c237__nm_init() -> Arc<String> {
return Arc::new(String::from("expire_ledger"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k2c37c237() -> Arc<String> { __nm_konst(6356824378957141622u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k2c37c237", k_strata_kernel_intent_Intent_name_5451fcbd_k2c37c237__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k2c4bd1e3__nm_init() -> Arc<String> {
return Arc::new(String::from("delete_record"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k2c4bd1e3() -> Arc<String> { __nm_konst(7613014026441707338u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k2c4bd1e3", k_strata_kernel_intent_Intent_name_5451fcbd_k2c4bd1e3__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k31da0557__nm_init() -> Arc<String> {
return Arc::new(String::from("decide_hold"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k31da0557() -> Arc<String> { __nm_konst(763452131441580920u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k31da0557", k_strata_kernel_intent_Intent_name_5451fcbd_k31da0557__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k3392be8b__nm_init() -> Arc<String> {
return Arc::new(String::from("revoke_role"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k3392be8b() -> Arc<String> { __nm_konst(13593969341382075061u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k3392be8b", k_strata_kernel_intent_Intent_name_5451fcbd_k3392be8b__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k346ac576__nm_init() -> Arc<String> {
return Arc::new(String::from("revoke_team_role"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k346ac576() -> Arc<String> { __nm_konst(1495914405272080605u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k346ac576", k_strata_kernel_intent_Intent_name_5451fcbd_k346ac576__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k366a8616__nm_init() -> Arc<String> {
return Arc::new(String::from("post_ledger_transaction"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k366a8616() -> Arc<String> { __nm_konst(852292209487580753u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k366a8616", k_strata_kernel_intent_Intent_name_5451fcbd_k366a8616__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k3f663747__nm_init() -> Arc<String> {
return Arc::new(String::from("write_setting"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k3f663747() -> Arc<String> { __nm_konst(3191826461014164802u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k3f663747", k_strata_kernel_intent_Intent_name_5451fcbd_k3f663747__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k477c6cb8__nm_init() -> Arc<String> {
return Arc::new(String::from("refresh_computed"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k477c6cb8() -> Arc<String> { __nm_konst(4500129988272295064u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k477c6cb8", k_strata_kernel_intent_Intent_name_5451fcbd_k477c6cb8__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k69c8aca1__nm_init() -> Arc<String> {
return Arc::new(String::from("update_record"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k69c8aca1() -> Arc<String> { __nm_konst(15899206172128783096u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k69c8aca1", k_strata_kernel_intent_Intent_name_5451fcbd_k69c8aca1__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k6abb55fc__nm_init() -> Arc<String> {
return Arc::new(String::from("define_team"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k6abb55fc() -> Arc<String> { __nm_konst(500394307941402695u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k6abb55fc", k_strata_kernel_intent_Intent_name_5451fcbd_k6abb55fc__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k7621e65d__nm_init() -> Arc<String> {
return Arc::new(String::from("change_schema"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k7621e65d() -> Arc<String> { __nm_konst(17589440789978467123u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k7621e65d", k_strata_kernel_intent_Intent_name_5451fcbd_k7621e65d__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k7d84412f__nm_init() -> Arc<String> {
return Arc::new(String::from("assign_scoped_role"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k7d84412f() -> Arc<String> { __nm_konst(7092766530815822439u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k7d84412f", k_strata_kernel_intent_Intent_name_5451fcbd_k7d84412f__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_k8272d03f__nm_init() -> Arc<String> {
return Arc::new(String::from("create_record"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_k8272d03f() -> Arc<String> { __nm_konst(9917151655967424496u64, "k_strata_kernel_intent_Intent_name_5451fcbd_k8272d03f", k_strata_kernel_intent_Intent_name_5451fcbd_k8272d03f__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_ka6521552__nm_init() -> Arc<String> {
return Arc::new(String::from("revoke_invitation"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_ka6521552() -> Arc<String> { __nm_konst(11448179438379450510u64, "k_strata_kernel_intent_Intent_name_5451fcbd_ka6521552", k_strata_kernel_intent_Intent_name_5451fcbd_ka6521552__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_ka70acab1__nm_init() -> Arc<String> {
return Arc::new(String::from("create_invitation"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_ka70acab1() -> Arc<String> { __nm_konst(11589613101884890171u64, "k_strata_kernel_intent_Intent_name_5451fcbd_ka70acab1", k_strata_kernel_intent_Intent_name_5451fcbd_ka70acab1__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_ka7427561__nm_init() -> Arc<String> {
return Arc::new(String::from("post_ledger"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_ka7427561() -> Arc<String> { __nm_konst(7665791059805661678u64, "k_strata_kernel_intent_Intent_name_5451fcbd_ka7427561", k_strata_kernel_intent_Intent_name_5451fcbd_ka7427561__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_kb4fa3b1e__nm_init() -> Arc<String> {
return Arc::new(String::from("add_team_member"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_kb4fa3b1e() -> Arc<String> { __nm_konst(9311703679236585848u64, "k_strata_kernel_intent_Intent_name_5451fcbd_kb4fa3b1e", k_strata_kernel_intent_Intent_name_5451fcbd_kb4fa3b1e__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_kbebe2499__nm_init() -> Arc<String> {
return Arc::new(String::from("assign_role"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_kbebe2499() -> Arc<String> { __nm_konst(14500972686664323679u64, "k_strata_kernel_intent_Intent_name_5451fcbd_kbebe2499", k_strata_kernel_intent_Intent_name_5451fcbd_kbebe2499__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_kc6795ec4__nm_init() -> Arc<String> {
return Arc::new(String::from("erase_subject"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_kc6795ec4() -> Arc<String> { __nm_konst(14149131188231782287u64, "k_strata_kernel_intent_Intent_name_5451fcbd_kc6795ec4", k_strata_kernel_intent_Intent_name_5451fcbd_kc6795ec4__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_kd08b8342__nm_init() -> Arc<String> {
return Arc::new(String::from("assign_team_role"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_kd08b8342() -> Arc<String> { __nm_konst(14874726271246035810u64, "k_strata_kernel_intent_Intent_name_5451fcbd_kd08b8342", k_strata_kernel_intent_Intent_name_5451fcbd_kd08b8342__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_kd3b40c5f__nm_init() -> Arc<String> {
return Arc::new(String::from("invoke_operation"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_kd3b40c5f() -> Arc<String> { __nm_konst(16237105464888733779u64, "k_strata_kernel_intent_Intent_name_5451fcbd_kd3b40c5f", k_strata_kernel_intent_Intent_name_5451fcbd_kd3b40c5f__nm_init) }

fn k_strata_kernel_intent_Intent_name_5451fcbd_kea5bc6d7__nm_init() -> Arc<String> {
return Arc::new(String::from("remove_team_member"));
}

pub fn k_strata_kernel_intent_Intent_name_5451fcbd_kea5bc6d7() -> Arc<String> { __nm_konst(9321327906853081446u64, "k_strata_kernel_intent_Intent_name_5451fcbd_kea5bc6d7", k_strata_kernel_intent_Intent_name_5451fcbd_kea5bc6d7__nm_init) }

