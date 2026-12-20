#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_strata_kernel_automation::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_expr_cyc::*;
use nms_strata_kernel_intent::*;
use nms_strata_kernel_limits::*;
use nms_strata_kernel_model::*;
use nms_strata_kernel_schema::*;
use nms_strata_kernel_scoped::*;
use nms_strata_kernel_state::*;
use nms_strata_kernel_types::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

pub fn k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab(mut a0: u8) -> Arc<String> {
return k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab_ke7b03d83();
}

fn k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab_ke7b03d83__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger"));
}

pub fn k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab_ke7b03d83() -> Arc<String> { __nm_konst(4619643640481265423u64, "k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab_ke7b03d83", k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab_ke7b03d83__nm_init) }

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstd_Option_fa0a2375, mut a4: Tstrata_types_LedgerUnit, mut a5: Arc<String>) -> u8 {
let mut v_0: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_3: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(a1.clone(), a3.clone());
t_2 = k_strata_kernel_ledger_policy_account_perm_667cf088_u_k1613f4b9();
x_3 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(a3, a4.clone(), a5, t_2);
t_4 = k_strata_kernel_ledger_policy_permitted_b49f4633_u(a0, a1, a2, a4, x_3);
r_5 = ((t_1) | (t_4));
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_ledger_policy_account_perm_667cf088_u_k1613f4b9__nm_init() -> Tstd_Option_7a827052 {
return Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_u_k1613f4b9() -> Tstd_Option_7a827052 { __nm_konst(8072330449867501376u64, "k_strata_kernel_ledger_policy_account_perm_667cf088_u_k1613f4b9", k_strata_kernel_ledger_policy_account_perm_667cf088_u_k1613f4b9__nm_init) }

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> u8 {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_12: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8> = (Arc::new(|_p0: Tstrata_types_PolicyDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>);
let mut t_13: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1);
t_12 = { let __c0 = x_0; (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_ledger_policy_bounded_285f5a72_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
t_13 = a0.f_5.f_6;
t_14 = k_std_map_values_8f64977d(t_13);
return k_std_array_any_44989b9c_u(t_12, t_14);
}

fn k_strata_kernel_ledger_policy_bounded_285f5a72_u_k466f2a76__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72_u_k466f2a76() -> Tstrata_types_Action { __nm_konst(8463219485019204697u64, "k_strata_kernel_ledger_policy_bounded_285f5a72_u_k466f2a76", k_strata_kernel_ledger_policy_bounded_285f5a72_u_k466f2a76__nm_init) }

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72_u_l_1(mut cp_9: Tstd_Set_a4e5261e, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_2 = __f0;
r_4 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_4 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_4 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_4 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_3 = __f0;
r_4 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_5 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_ledger_policy_bounded_285f5a72_u_k466f2a76();
t_7 = k_std_set_has_996aac9e_u(t_5, a0.f_3, t_6);
t_8 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_10 = k_std_set_has_4580e789_u(t_8, cp_9, a0.f_1);
t_11 = ((t_7) & (t_10));
return ((r_4) & (t_11));
}

pub fn k_strata_kernel_ledger_policy_owns_9299a1e5_u(mut a0: Tstrata_types_Principal, mut a1: Tstd_Option_fa0a2375) -> u8 {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_1: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_3: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_1 = __f0;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_2 = __f0;
r_4 = k_strata_types_PrincipalId_eq_f32e258b_u(v_0, v_2);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_3 = __f0;
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_5 = r_4;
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
return r_6;
}

pub fn k_strata_kernel_ledger_policy_permitted_b49f4633_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_LedgerUnit, mut a4: Tstrata_types_Record) -> u8 {
let mut x_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_2: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut t_3: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_4: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_5: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_6: Tstd_Tuple2_2c640bef = Tstd_Tuple2_2c640bef::__nm_zero();
let mut t_7: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_8: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_9: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_10: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_11: Tstd_Tuple2_2c640bef = Tstd_Tuple2_2c640bef::__nm_zero();
x_0 = a0.f_5.clone();
t_1 = k_strata_kernel_ledger_policy_permitted_b49f4633_u_k0dcfcc48();
t_2 = Tstd_Option_1e37c2cf { v: Arc::new(__nm_Tstd_Option_1e37c2cf::C1(a3)) };
t_3 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C4(t_2)) };
t_4 = k_strata_kernel_rules_Subject_stored_2b30de6e(a4.clone());
t_5 = k_strata_kernel_ledger_policy_permitted_b49f4633_u_kfae456ac();
t_6 = k_strata_kernel_rules_authorize_6067ffab_u(a0.clone(), x_0.clone(), a1.clone(), a2.clone(), t_1, t_3, t_4, t_5);
t_7 = k_strata_kernel_ledger_policy_permitted_b49f4633_u_k0dcfcc48();
t_8 = k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464();
t_9 = k_strata_kernel_rules_Subject_stored_2b30de6e(a4);
t_10 = k_strata_kernel_ledger_policy_permitted_b49f4633_u_kfae456ac();
t_11 = k_strata_kernel_rules_authorize_6067ffab_u(a0, x_0, a1, a2, t_7, t_8, t_9, t_10);
return ((t_6.f_0) | (t_11.f_0));
}

fn k_strata_kernel_ledger_policy_permitted_b49f4633_u_k0dcfcc48__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_ledger_policy_permitted_b49f4633_u_k0dcfcc48() -> Tstrata_types_Action { __nm_konst(3584388074928599717u64, "k_strata_kernel_ledger_policy_permitted_b49f4633_u_k0dcfcc48", k_strata_kernel_ledger_policy_permitted_b49f4633_u_k0dcfcc48__nm_init) }

fn k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464__nm_init() -> Tstrata_types_Resource {
let mut t_0: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
t_0 = Tstd_Option_1e37c2cf { v: Arc::new(__nm_Tstd_Option_1e37c2cf::C0) };
return Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C4(t_0)) };
}

pub fn k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464() -> Tstrata_types_Resource { __nm_konst(501351454029019671u64, "k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464", k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464__nm_init) }

fn k_strata_kernel_ledger_policy_permitted_b49f4633_u_kfae456ac__nm_init() -> Tstd_Option_af2ab5ca {
return Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
}

pub fn k_strata_kernel_ledger_policy_permitted_b49f4633_u_kfae456ac() -> Tstd_Option_af2ab5ca { __nm_konst(8107343232937582068u64, "k_strata_kernel_ledger_policy_permitted_b49f4633_u_kfae456ac", k_strata_kernel_ledger_policy_permitted_b49f4633_u_kfae456ac__nm_init) }

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(mut a0: Tstd_Option_fa0a2375, mut a1: Tstrata_types_LedgerUnit, mut a2: Arc<String>, mut a3: Tstd_Option_7a827052) -> Tstrata_types_Record {
let mut t_0: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_3: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_4: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_5: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_8: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_10: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_14: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_17: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_18: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_19: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_20: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_21: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_22: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_25: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_26: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_27: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_28: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_29: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_30: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_31: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_32: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_33: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_34: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_35: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_36: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_37: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_39: i64 = 0i64;
let mut t_40: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_41: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_42: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_43: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_44: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_45: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_46: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_47: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_48: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_49: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_50: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_51: i64 = 0i64;
let mut t_52: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_53: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
t_0 = Tstrata_types_RecordId { f_0: 0u64 };
t_1 = k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab(0u8);
t_2 = Tstrata_types_ObjectTypeId { f_0: t_1 };
t_3 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k43f12fc9();
t_4 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_5 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_7 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_10 = k_std_map_empty_4af37d18();
t_11 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke66b7e92();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_16 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k73c1a128();
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_12 = __f0.clone();
{ let __nm_s = v_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_13 = __f0;
r_15 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_13.f_0)) };
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_14 = __f0;
r_15 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k73c1a128();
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
t_17 = k_strata_kernel_ledger_policy_text_or_null_20ec376e(r_16);
t_18 = k_std_map_insert_a112722b_u(t_9, t_10, t_11, t_17);
t_19 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kd1c5b077();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_24 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k73c1a128();
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_20 = __f0;
{ let __nm_s = v_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_21 = __f0;
r_23 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k73c1a128();
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_22 = __f0;
r_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_22.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_24 = r_23;
}
_ => {
__nm_trap();
}
}
}
t_25 = k_strata_kernel_ledger_policy_text_or_null_20ec376e(r_24);
t_26 = k_std_map_insert_a112722b_u(t_8, t_18, t_19, t_25);
t_27 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k39aef810();
t_28 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(a1.f_0)) };
t_29 = k_std_map_insert_a112722b_u(t_7, t_26, t_27, t_28);
t_30 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k0928c69b();
t_31 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(a2)) };
x_32 = k_std_map_insert_a112722b_u(t_6, t_29, t_30, t_31);
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7a827052::C0 => {
r_53 = x_32;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_33 = __f0;
t_34 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_35 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_36 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_37 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kb20e6444();
t_39 = v_33.f_2.f_0;
t_40 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_39)) };
t_41 = k_std_map_insert_a112722b_u(t_37, x_32, t_38, t_40);
t_42 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke3c69ef8();
t_43 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_33.f_4)) };
t_44 = k_std_map_insert_a112722b_u(t_36, t_41, t_42, t_43);
t_45 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kbcdcbafc();
{ let __nm_s = v_33.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_47 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k73c1a128();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_46 = __f0;
r_47 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_46.f_0)) };
}
_ => {
__nm_trap();
}
}
}
t_48 = k_strata_kernel_ledger_policy_text_or_null_20ec376e(r_47);
t_49 = k_std_map_insert_a112722b_u(t_35, t_44, t_45, t_48);
t_50 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k6c758ec5();
t_51 = v_33.f_6.f_0;
t_52 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_51)) };
r_53 = k_std_map_insert_a112722b_u(t_34, t_49, t_50, t_52);
}
_ => {
__nm_trap();
}
}
}
return Tstrata_types_Record { f_0: t_0, f_1: t_2, f_2: 0u64, f_3: t_3, f_4: t_4, f_5: t_5, f_6: r_53 };
}

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k0928c69b__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: Arc::new(String::from("scope")) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k0928c69b() -> Tstrata_types_FieldId { __nm_konst(12798453200139901962u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k0928c69b", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k0928c69b__nm_init) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k39aef810__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: Arc::new(String::from("unit")) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k39aef810() -> Tstrata_types_FieldId { __nm_konst(12130721829773168505u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k39aef810", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k39aef810__nm_init) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k43f12fc9__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k43f12fc9() -> Tstd_Option_1e1b3699 { __nm_konst(15045080242735646842u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k43f12fc9", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k43f12fc9__nm_init) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k6c758ec5__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: Arc::new(String::from("at")) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k6c758ec5() -> Tstrata_types_FieldId { __nm_konst(6615021974672603169u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k6c758ec5", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k6c758ec5__nm_init) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k73c1a128__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k73c1a128() -> Tstd_Option_ac72a09a { __nm_konst(8813748465357197604u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k73c1a128", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k73c1a128__nm_init) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kb20e6444__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: Arc::new(String::from("amount")) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kb20e6444() -> Tstrata_types_FieldId { __nm_konst(14016871469050494323u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kb20e6444", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kb20e6444__nm_init) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kbcdcbafc__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: Arc::new(String::from("caused_by")) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kbcdcbafc() -> Tstrata_types_FieldId { __nm_konst(406930503957924284u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kbcdcbafc", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kbcdcbafc__nm_init) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kd1c5b077__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: Arc::new(String::from("pool")) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kd1c5b077() -> Tstrata_types_FieldId { __nm_konst(4689442015243905249u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kd1c5b077", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kd1c5b077__nm_init) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke3c69ef8__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: Arc::new(String::from("reason")) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke3c69ef8() -> Tstrata_types_FieldId { __nm_konst(1324429101043633431u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke3c69ef8", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke3c69ef8__nm_init) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke66b7e92__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: Arc::new(String::from("owner")) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke66b7e92() -> Tstrata_types_FieldId { __nm_konst(6727885358570665906u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke66b7e92", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke66b7e92__nm_init) }

pub fn k_strata_kernel_ledger_policy_text_or_null_20ec376e(mut a0: Tstd_Option_ac72a09a) -> Tstrata_types_Value {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut r_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1 = k_strata_kernel_ledger_policy_text_or_null_20ec376e_k95427b46();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_0 = __f0;
r_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_0)) };
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_ledger_policy_text_or_null_20ec376e_k95427b46__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_kernel_ledger_policy_text_or_null_20ec376e_k95427b46() -> Tstrata_types_Value { __nm_konst(17114191642144189289u64, "k_strata_kernel_ledger_policy_text_or_null_20ec376e_k95427b46", k_strata_kernel_ledger_policy_text_or_null_20ec376e_k95427b46__nm_init) }

