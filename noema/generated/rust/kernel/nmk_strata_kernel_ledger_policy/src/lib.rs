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
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_int::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_aggregates_cyc_1::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_schema::*;
use nmk_strata_kernel_scoped::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("ledger");
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>> { k_strata_kernel_ledger_policy_account_perm_667cf088_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>>>) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_0(mut cp_25: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>> {
return { let __c0 = a0; let __c1 = cp_25; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>> { k_strata_kernel_ledger_policy_account_perm_667cf088_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>>) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_1(mut cp_23: Tstrata_types_Principal, mut cp_24: Tstrata_types_TenantState, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>> {
return { let __c0 = cp_23; let __c1 = cp_24; let __c2 = a0; (Arc::new(move |_a0: Tstd_Option_fa0a2375| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>> { k_strata_kernel_ledger_policy_account_perm_667cf088_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_2(mut cp_20: Tstrata_types_Principal, mut cp_21: Tstrata_types_TenantState, mut cp_22: Tstrata_types_Timestamp, mut a0: Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>> {
return { let __c0 = a0; let __c1 = cp_20; let __c2 = cp_21; let __c3 = cp_22; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> u8> { k_strata_kernel_ledger_policy_account_perm_667cf088_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_3(mut cp_16: Tstd_Option_fa0a2375, mut cp_17: Tstrata_types_Principal, mut cp_18: Tstrata_types_TenantState, mut cp_19: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8> {
return { let __c0 = cp_16; let __c1 = cp_17; let __c2 = a0; let __c3 = cp_18; let __c4 = cp_19; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_ledger_policy_account_perm_667cf088_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_4(mut cp_5: Tstd_Option_fa0a2375, mut cp_7: Tstrata_types_Principal, mut cp_9: Tstrata_types_LedgerUnit, mut cp_12: Tstrata_types_TenantState, mut cp_13: Tstrata_types_Timestamp, mut a0: Arc<str>) -> u8 {
let mut v_6: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_10: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_11: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
{ let __nm_s = cp_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_15 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_6 = __f0.clone();
t_8 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(cp_7.clone(), cp_5.clone());
t_10 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
x_11 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(cp_5, cp_9.clone(), a0, t_10);
t_14 = k_strata_kernel_ledger_policy_permitted_b49f4633_u(cp_12, cp_7, cp_13, cp_9, x_11);
r_15 = ((t_8) | (t_14));
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstd_Option_fa0a2375, mut a4: Tstrata_types_LedgerUnit, mut a5: Arc<str>) -> u8 {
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
t_2 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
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

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_kernel_ledger_policy_bounded_285f5a72_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
}

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72_l_0(mut cp_1: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> u8 {
let mut x_2: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_18: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8> = (Arc::new(|_p0: Tstrata_types_PolicyDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>);
let mut t_19: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
x_2 = k_strata_kernel_rules_roles_of_b70b3808_u(cp_1.clone(), a0);
t_3 = cp_1.f_5.clone();
t_18 = { let __c0 = x_2; (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_ledger_policy_bounded_285f5a72_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
t_19 = t_3.f_6.clone();
t_20 = k_std_map_values_8f64977d(t_19);
return k_std_array_any_44989b9c_u(t_18, t_20);
}

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72_l_4(mut cp_14: Tstd_Set_a4e5261e, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut t_5: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_8: u8 = 0u8;
let mut t_9: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_10: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_11: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_15: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
t_5 = a0.f_2.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_6 = __f0.clone();
r_8 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_8 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_8 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_8 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_7 = __f0.clone();
r_8 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_9 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_10 = a0.f_3.clone();
t_11 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_12 = k_std_set_has_996aac9e_u(t_9, t_10, t_11);
t_13 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_15 = a0.f_1.clone();
t_16 = k_std_set_has_4580e789_u(t_13, cp_14, t_15);
t_17 = ((t_12) & (t_16));
return ((r_8) & (t_17));
}

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> u8 {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_16: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8> = (Arc::new(|_p0: Tstrata_types_PolicyDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>);
let mut t_17: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1);
t_1 = a0.f_5.clone();
t_16 = { let __c0 = x_0; (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_ledger_policy_bounded_285f5a72_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
t_17 = t_1.f_6.clone();
t_18 = k_std_map_values_8f64977d(t_17);
return k_std_array_any_44989b9c_u(t_16, t_18);
}

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72_u_l_2(mut cp_12: Tstd_Set_a4e5261e, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut t_3: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_6: u8 = 0u8;
let mut t_7: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_8: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_9: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_13: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
t_3 = a0.f_2.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_4 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_5 = __f0.clone();
r_6 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_7 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_8 = a0.f_3.clone();
t_9 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_10 = k_std_set_has_996aac9e_u(t_7, t_8, t_9);
t_11 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_13 = a0.f_1.clone();
t_14 = k_std_set_has_4580e789_u(t_11, cp_12, t_13);
t_15 = ((t_10) & (t_14));
return ((r_6) & (t_15));
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_0(mut cp_32: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>> {
return { let __c0 = a0; let __c1 = cp_32; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_1(mut cp_30: Tstrata_types_Principal, mut cp_31: Tstrata_types_TenantState, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>> {
return { let __c0 = cp_30; let __c1 = cp_31; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_2(mut cp_27: Tstrata_types_Principal, mut cp_28: Tstrata_types_TenantState, mut cp_29: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>> {
return { let __c0 = cp_27; let __c1 = a0; let __c2 = cp_28; let __c3 = cp_29; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_3(mut cp_23: Tstrata_types_Principal, mut cp_24: Tstrata_types_LedgerOwner, mut cp_25: Tstrata_types_TenantState, mut cp_26: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>> {
return { let __c0 = cp_23; let __c1 = cp_24; let __c2 = a0; let __c3 = cp_25; let __c4 = cp_26; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_4(mut cp_18: Tstrata_types_Principal, mut cp_19: Tstrata_types_LedgerOwner, mut cp_20: Tstrata_types_LedgerUnit, mut cp_21: Tstrata_types_TenantState, mut cp_22: Tstrata_types_Timestamp, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> {
return { let __c0 = cp_18; let __c1 = cp_19; let __c2 = cp_20; let __c3 = a0; let __c4 = cp_21; let __c5 = cp_22; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_policy_entry_permit_90159879_l_5(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_5(mut cp_6: Tstrata_types_Principal, mut cp_7: Tstrata_types_LedgerOwner, mut cp_11: Tstrata_types_LedgerUnit, mut cp_12: Arc<str>, mut cp_15: Tstrata_types_TenantState, mut cp_16: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_8: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_13: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_14: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_17: u8 = 0u8;
t_8 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_7.clone())) };
t_9 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(cp_6.clone(), t_8);
t_10 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_7)) };
t_13 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(a0)) };
x_14 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(t_10, cp_11.clone(), cp_12, t_13);
t_17 = k_strata_kernel_ledger_policy_permitted_b49f4633_u(cp_15, cp_6, cp_16, cp_11, x_14);
return ((t_9) | (t_17));
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_LedgerOwner, mut a4: Tstrata_types_LedgerUnit, mut a5: Arc<str>, mut a6: Tstrata_types_LedgerEntry) -> u8 {
let mut t_0: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_3: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_4: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_5: u8 = 0u8;
t_0 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a3.clone())) };
t_1 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(a1.clone(), t_0);
t_2 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a3)) };
t_3 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(a6)) };
x_4 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(t_2, a4.clone(), a5, t_3);
t_5 = k_strata_kernel_ledger_policy_permitted_b49f4633_u(a0, a1, a2, a4, x_4);
return ((t_1) | (t_5));
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>> { k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_0(mut cp_23: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>> {
return { let __c0 = a0; let __c1 = cp_23; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>> { k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_1(mut cp_21: Tstrata_types_Principal, mut cp_22: Tstrata_types_TenantState, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>> {
return { let __c0 = cp_21; let __c1 = cp_22; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> { k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_2(mut cp_18: Tstrata_types_Principal, mut cp_19: Tstrata_types_TenantState, mut cp_20: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> {
return { let __c0 = a0; let __c1 = cp_18; let __c2 = cp_19; let __c3 = cp_20; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_3(mut cp_4: Tstrata_types_LedgerAccount, mut cp_7: Tstrata_types_Principal, mut cp_14: Tstrata_types_TenantState, mut cp_15: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_5: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_11: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_12: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_13: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_16: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_17: u8 = 0u8;
t_5 = cp_4.f_3.clone();
x_6 = t_5.f_0.clone();
t_8 = cp_4.f_1.clone();
t_9 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(cp_7.clone(), t_8);
t_10 = cp_4.f_1.clone();
t_11 = cp_4.f_2.clone();
t_12 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(a0)) };
x_13 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(t_10, t_11, x_6, t_12);
t_16 = cp_4.f_2.clone();
t_17 = k_strata_kernel_ledger_policy_permitted_b49f4633_u(cp_14, cp_7, cp_15, t_16, x_13);
return ((t_9) | (t_17));
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_LedgerAccount, mut a4: Tstrata_types_LedgerEntry) -> u8 {
let mut t_0: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_5: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_6: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_7: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_8: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_9: u8 = 0u8;
t_0 = a3.f_3.clone();
x_1 = t_0.f_0.clone();
t_2 = a3.f_1.clone();
t_3 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(a1.clone(), t_2);
t_4 = a3.f_1.clone();
t_5 = a3.f_2.clone();
t_6 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(a4)) };
x_7 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(t_4, t_5, x_1, t_6);
t_8 = a3.f_2.clone();
t_9 = k_strata_kernel_ledger_policy_permitted_b49f4633_u(a0, a1, a2, t_8, x_7);
return ((t_3) | (t_9));
}

pub fn k_strata_kernel_ledger_policy_owns_9299a1e5(mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_fa0a2375| -> u8 { k_strata_kernel_ledger_policy_owns_9299a1e5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fa0a2375) -> u8>) };
}

pub fn k_strata_kernel_ledger_policy_owns_9299a1e5_l_0(mut cp_1: Tstrata_types_Principal, mut a0: Tstd_Option_fa0a2375) -> u8 {
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_3: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_5: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_8 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_8 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_2 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_7 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_3 = __f0.clone();
{ let __nm_s = v_3;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_4 = __f0.clone();
r_6 = k_strata_types_PrincipalId_eq_f32e258b_u(v_2, v_4);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_5 = __f0.clone();
r_6 = 0u8;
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
r_8 = r_7;
}
_ => {
__nm_trap();
}
}
}
return r_8;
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
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_1 = __f0.clone();
{ let __nm_s = v_1;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_2 = __f0.clone();
r_4 = k_strata_types_PrincipalId_eq_f32e258b_u(v_0, v_2);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_3 = __f0.clone();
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
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_9: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut t_10: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_11: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_12: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_13: Tstd_Tuple2_2c640bef = Tstd_Tuple2_2c640bef::__nm_zero();
let mut t_14: u8 = 0u8;
x_0 = a0.f_5.clone();
t_1 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_2 = Tstd_Option_1e37c2cf { v: Arc::new(__nm_Tstd_Option_1e37c2cf::C1(a3)) };
t_3 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C4(t_2)) };
t_4 = k_strata_kernel_rules_Subject_stored_2b30de6e(a4.clone());
t_5 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
t_6 = k_strata_kernel_rules_authorize_6067ffab_u(a0.clone(), x_0.clone(), a1.clone(), a2.clone(), t_1, t_3, t_4, t_5);
t_7 = t_6.f_0.clone();
t_8 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_9 = Tstd_Option_1e37c2cf { v: Arc::new(__nm_Tstd_Option_1e37c2cf::C0) };
t_10 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C4(t_9)) };
t_11 = k_strata_kernel_rules_Subject_stored_2b30de6e(a4);
t_12 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
t_13 = k_strata_kernel_rules_authorize_6067ffab_u(a0, x_0, a1, a2, t_8, t_10, t_11, t_12);
t_14 = t_13.f_0.clone();
return ((t_7) | (t_14));
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(mut a0: Tstd_Option_fa0a2375, mut a1: Tstrata_types_LedgerUnit, mut a2: Arc<str>, mut a3: Tstd_Option_7a827052) -> Tstrata_types_Record {
let mut t_0: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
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
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_17: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_18: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_19: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_21: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut r_25: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_26: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_28: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_29: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_32: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_33: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_34: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_35: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_36: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_37: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_38: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_39: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_40: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_41: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_42: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_43: i64 = 0i64;
let mut t_44: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_45: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_46: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_49: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_50: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_51: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_52: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut r_54: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_55: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_56: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_57: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_58: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_59: i64 = 0i64;
let mut t_60: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_61: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
t_0 = Tstrata_types_RecordId { f_0: 0u64 };
t_1 = k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab(0u8);
t_2 = Tstrata_types_ObjectTypeId { f_0: t_1 };
t_3 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
t_4 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_5 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_7 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_10 = k_std_map_empty_4af37d18();
t_11 = Tstrata_types_FieldId { f_0: Arc::<str>::from("owner") };
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_12 = __f0.clone();
{ let __nm_s = v_12;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_13 = __f0.clone();
t_14 = v_13.f_0.clone();
r_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_14)) };
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_15 = __f0.clone();
r_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_16;
}
_ => {
__nm_trap();
}
}
}
t_18 = k_strata_kernel_ledger_policy_text_or_null_20ec376e(r_17);
t_19 = k_std_map_insert_a112722b_u(t_9, t_10, t_11, t_18);
t_20 = Tstrata_types_FieldId { f_0: Arc::<str>::from("pool") };
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_26 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_21 = __f0.clone();
{ let __nm_s = v_21;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_22 = __f0.clone();
r_25 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_23 = __f0.clone();
t_24 = v_23.f_0.clone();
r_25 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_24)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_25;
}
_ => {
__nm_trap();
}
}
}
t_27 = k_strata_kernel_ledger_policy_text_or_null_20ec376e(r_26);
t_28 = k_std_map_insert_a112722b_u(t_8, t_19, t_20, t_27);
t_29 = Tstrata_types_FieldId { f_0: Arc::<str>::from("unit") };
t_30 = a1.f_0.clone();
t_31 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_30)) };
t_32 = k_std_map_insert_a112722b_u(t_7, t_28, t_29, t_31);
t_33 = Tstrata_types_FieldId { f_0: Arc::<str>::from("scope") };
t_34 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(a2)) };
x_35 = k_std_map_insert_a112722b_u(t_6, t_32, t_33, t_34);
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
r_61 = x_35;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_36 = __f0.clone();
t_37 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_38 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_39 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_40 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_41 = Tstrata_types_FieldId { f_0: Arc::<str>::from("amount") };
t_42 = v_36.f_2.clone();
t_43 = t_42.f_0.clone();
t_44 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_43)) };
t_45 = k_std_map_insert_a112722b_u(t_40, x_35, t_41, t_44);
t_46 = Tstrata_types_FieldId { f_0: Arc::<str>::from("reason") };
t_47 = v_36.f_4.clone();
t_48 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_47)) };
t_49 = k_std_map_insert_a112722b_u(t_39, t_45, t_46, t_48);
t_50 = Tstrata_types_FieldId { f_0: Arc::<str>::from("caused_by") };
t_51 = v_36.f_5.clone();
{ let __nm_s = t_51;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_54 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_52 = __f0.clone();
t_53 = v_52.f_0.clone();
r_54 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_53)) };
}
_ => {
__nm_trap();
}
}
}
t_55 = k_strata_kernel_ledger_policy_text_or_null_20ec376e(r_54);
t_56 = k_std_map_insert_a112722b_u(t_38, t_49, t_50, t_55);
t_57 = Tstrata_types_FieldId { f_0: Arc::<str>::from("at") };
t_58 = v_36.f_6.clone();
t_59 = t_58.f_0.clone();
t_60 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_59)) };
r_61 = k_std_map_insert_a112722b_u(t_37, t_56, t_57, t_60);
}
_ => {
__nm_trap();
}
}
}
return Tstrata_types_Record { f_0: t_0, f_1: t_2, f_2: 0u64, f_3: t_3, f_4: t_4, f_5: t_5, f_6: r_61 };
}

pub fn k_strata_kernel_ledger_policy_text_or_null_20ec376e(mut a0: Tstd_Option_ac72a09a) -> Tstrata_types_Value {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut r_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_0)) };
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

