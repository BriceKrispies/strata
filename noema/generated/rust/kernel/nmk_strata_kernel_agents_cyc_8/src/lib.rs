#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_char_cyc_2::*;
use nmk_std_char_cyc_3::*;
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_f64::*;
use nmk_std_int::*;
use nmk_std_json::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_fn::*;
use nmk_strata_kernel_activation::*;
use nmk_strata_kernel_agents_cyc_1::*;
use nmk_strata_kernel_agents_cyc_2::*;
use nmk_strata_kernel_agents_cyc_3::*;
use nmk_strata_kernel_agents_cyc_4::*;
use nmk_strata_kernel_agents_cyc_5::*;
use nmk_strata_kernel_agents_cyc_6::*;
use nmk_strata_kernel_agents_cyc_7::*;
use nmk_strata_kernel_append_only::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_ledger_expiry_life_end_697901f2(mut a0: Tstrata_types_LedgerExpiry) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Timestamp> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Timestamp { k_strata_kernel_ledger_expiry_life_end_697901f2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Timestamp>) };
}

pub fn k_strata_kernel_ledger_expiry_life_end_697901f2_l_0(mut cp_1: Tstrata_types_LedgerExpiry, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
return k_strata_kernel_ledger_expiry_life_end_697901f2_u(cp_1, a0);
}

pub fn k_strata_kernel_ledger_expiry_needs_eeb9dc85(mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_ledger_expiry_needs_eeb9dc85_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_ledger_expiry_needs_eeb9dc85_l_0(mut cp_1: Tstrata_types_LedgerUnit, mut a0: Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_ledger_expiry_needs_eeb9dc85_u(cp_1, a0);
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>>> { k_strata_kernel_ledger_policy_account_perm_667cf088_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>>>>) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_0(mut cp_19: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>>> {
return { let __c0 = cp_19; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>> { k_strata_kernel_ledger_policy_account_perm_667cf088_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>>>) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_1(mut cp_17: Tstrata_types_TenantState, mut cp_18: Tstrata_types_Principal, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>> {
return { let __c0 = cp_17; let __c1 = cp_18; let __c2 = a0; (Arc::new(move |_a0: Tstd_Option_fa0a2375| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>> { k_strata_kernel_ledger_policy_account_perm_667cf088_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>>) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_2(mut cp_14: Tstrata_types_TenantState, mut cp_15: Tstrata_types_Principal, mut cp_16: Tstrata_types_Timestamp, mut a0: Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>> {
return { let __c0 = cp_14; let __c1 = cp_15; let __c2 = cp_16; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<String>) -> u8> { k_strata_kernel_ledger_policy_account_perm_667cf088_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_3(mut cp_10: Tstrata_types_TenantState, mut cp_11: Tstrata_types_Principal, mut cp_12: Tstrata_types_Timestamp, mut cp_13: Tstd_Option_fa0a2375, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> u8> {
return { let __c0 = cp_10; let __c1 = cp_11; let __c2 = cp_12; let __c3 = cp_13; let __c4 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_ledger_policy_account_perm_667cf088_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_4(mut cp_5: Tstrata_types_TenantState, mut cp_6: Tstrata_types_Principal, mut cp_7: Tstrata_types_Timestamp, mut cp_8: Tstd_Option_fa0a2375, mut cp_9: Tstrata_types_LedgerUnit, mut a0: Arc<String>) -> u8 {
return k_strata_kernel_ledger_policy_account_perm_667cf088_u(cp_5, cp_6, cp_7, cp_8, cp_9, a0);
}

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_kernel_ledger_policy_bounded_285f5a72_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
}

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72_l_0(mut cp_1: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> u8 {
return k_strata_kernel_ledger_policy_bounded_285f5a72_u(cp_1, a0);
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_0(mut cp_26: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>> {
return { let __c0 = cp_26; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_1(mut cp_24: Tstrata_types_TenantState, mut cp_25: Tstrata_types_Principal, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>> {
return { let __c0 = cp_24; let __c1 = cp_25; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_2(mut cp_21: Tstrata_types_TenantState, mut cp_22: Tstrata_types_Principal, mut cp_23: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>> {
return { let __c0 = cp_21; let __c1 = cp_22; let __c2 = cp_23; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_3(mut cp_17: Tstrata_types_TenantState, mut cp_18: Tstrata_types_Principal, mut cp_19: Tstrata_types_Timestamp, mut cp_20: Tstrata_types_LedgerOwner, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>> {
return { let __c0 = cp_17; let __c1 = cp_18; let __c2 = cp_19; let __c3 = cp_20; let __c4 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_4(mut cp_12: Tstrata_types_TenantState, mut cp_13: Tstrata_types_Principal, mut cp_14: Tstrata_types_Timestamp, mut cp_15: Tstrata_types_LedgerOwner, mut cp_16: Tstrata_types_LedgerUnit, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> {
return { let __c0 = cp_12; let __c1 = cp_13; let __c2 = cp_14; let __c3 = cp_15; let __c4 = cp_16; let __c5 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_policy_entry_permit_90159879_l_5(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_5(mut cp_6: Tstrata_types_TenantState, mut cp_7: Tstrata_types_Principal, mut cp_8: Tstrata_types_Timestamp, mut cp_9: Tstrata_types_LedgerOwner, mut cp_10: Tstrata_types_LedgerUnit, mut cp_11: Arc<String>, mut a0: Tstrata_types_LedgerEntry) -> u8 {
return k_strata_kernel_ledger_policy_entry_permit_90159879_u(cp_6, cp_7, cp_8, cp_9, cp_10, cp_11, a0);
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>> { k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_0(mut cp_13: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>> { k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_1(mut cp_11: Tstrata_types_TenantState, mut cp_12: Tstrata_types_Principal, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> { k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_2(mut cp_8: Tstrata_types_TenantState, mut cp_9: Tstrata_types_Principal, mut cp_10: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> {
return { let __c0 = cp_8; let __c1 = cp_9; let __c2 = cp_10; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_3(mut cp_4: Tstrata_types_TenantState, mut cp_5: Tstrata_types_Principal, mut cp_6: Tstrata_types_Timestamp, mut cp_7: Tstrata_types_LedgerAccount, mut a0: Tstrata_types_LedgerEntry) -> u8 {
return k_strata_kernel_ledger_policy_entry_permit_dfd4e427_u(cp_4, cp_5, cp_6, cp_7, a0);
}

pub fn k_strata_kernel_ledger_policy_owns_9299a1e5(mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_fa0a2375| -> u8 { k_strata_kernel_ledger_policy_owns_9299a1e5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fa0a2375) -> u8>) };
}

pub fn k_strata_kernel_ledger_policy_owns_9299a1e5_l_0(mut cp_1: Tstrata_types_Principal, mut a0: Tstd_Option_fa0a2375) -> u8 {
return k_strata_kernel_ledger_policy_owns_9299a1e5_u(cp_1, a0);
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>> { k_strata_kernel_ledger_read_ranked_ee486932_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>>>) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_0(mut cp_26: Tstrata_types_State, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>> {
return { let __c0 = cp_26; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>> { k_strata_kernel_ledger_read_ranked_ee486932_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>>) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_1(mut cp_24: Tstrata_types_State, mut cp_25: Tstrata_types_LedgerUnit, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>> {
return { let __c0 = cp_24; let __c1 = cp_25; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOrder| -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>> { k_strata_kernel_ledger_read_ranked_ee486932_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>> { k_strata_kernel_ledger_read_tree_balance_5274675e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>>) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_l_0(mut cp_13: Tstrata_types_State, mut a0: Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>> { k_strata_kernel_ledger_read_tree_balance_5274675e_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_l_1(mut cp_11: Tstrata_types_State, mut cp_12: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6> { k_strata_kernel_ledger_read_tree_balance_5274675e_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_l_2(mut cp_8: Tstrata_types_State, mut cp_9: Tstrata_types_LedgerPoolName, mut cp_10: Tstrata_types_LedgerUnit, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6> {
return { let __c0 = cp_8; let __c1 = cp_9; let __c2 = cp_10; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_18778fd6 { k_strata_kernel_ledger_read_tree_balance_5274675e_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_l_3(mut cp_4: Tstrata_types_State, mut cp_5: Tstrata_types_LedgerPoolName, mut cp_6: Tstrata_types_LedgerUnit, mut cp_7: Arc<String>, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_18778fd6 {
return k_strata_kernel_ledger_read_tree_balance_5274675e_u(cp_4, cp_5, cp_6, cp_7, a0);
}

pub fn k_strata_kernel_ledger_transaction_needs_cf09ba1a(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_LedgerTransaction) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerTransaction| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_ledger_transaction_needs_cf09ba1a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerTransaction) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_ledger_transaction_needs_cf09ba1a_l_0(mut cp_1: Tstrata_types_TenantId, mut a0: Tstrata_types_LedgerTransaction) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_ledger_transaction_needs_cf09ba1a_u(cp_1, a0);
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>>> { k_strata_kernel_ledger_tree_needs_288dc18c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>>>>) };
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_l_0(mut cp_8: Tstrata_types_TenantState, mut a0: Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_ledger_tree_needs_288dc18c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_l_1(mut cp_6: Tstrata_types_TenantState, mut cp_7: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_ledger_tree_needs_288dc18c_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_4: Tstrata_types_LedgerPoolName, mut cp_5: Tstrata_types_LedgerUnit, mut a0: Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_ledger_tree_needs_288dc18c_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_kernel_ledger_verify_access_1f2060d4(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_bf6b37d9 { k_strata_kernel_ledger_verify_access_1f2060d4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9>) };
}

pub fn k_strata_kernel_ledger_verify_access_1f2060d4_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9 {
return k_strata_kernel_ledger_verify_access_1f2060d4_u(cp_1, a0);
}

pub fn k_strata_kernel_object_meta_removal_needs_b74e1e80(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Set_434a496e| -> Tstd_Set_434a496e { k_strata_kernel_object_meta_removal_needs_b74e1e80_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>) };
}

pub fn k_strata_kernel_object_meta_removal_needs_b74e1e80_l_0(mut cp_1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a0: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
return k_strata_kernel_object_meta_removal_needs_b74e1e80_u(cp_1, a0);
}

pub fn k_strata_kernel_operations_needs_ab004dea(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>> { k_strata_kernel_operations_needs_ab004dea_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>>>) };
}

pub fn k_strata_kernel_operations_needs_ab004dea_l_0(mut cp_8: Tstrata_types_TenantSchema, mut a0: Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_7ba94ddd| -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e> { k_strata_kernel_operations_needs_ab004dea_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>>) };
}

pub fn k_strata_kernel_operations_needs_ab004dea_l_1(mut cp_6: Tstrata_types_TenantSchema, mut cp_7: Tstrata_types_TenantOperationId, mut a0: Tstd_Map_7ba94ddd) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Tstd_Set_434a496e| -> Tstd_Set_434a496e { k_strata_kernel_operations_needs_ab004dea_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>) };
}

pub fn k_strata_kernel_operations_needs_ab004dea_l_2(mut cp_3: Tstrata_types_TenantSchema, mut cp_4: Tstrata_types_TenantOperationId, mut cp_5: Tstd_Map_7ba94ddd, mut a0: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
return k_strata_kernel_operations_needs_ab004dea_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_kernel_operations_refine_needs_94e8277f(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_operations_refine_needs_94e8277f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_operations_refine_needs_94e8277f_l_0(mut cp_4: Tstrata_types_TenantState, mut a0: Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_7ba94ddd| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_operations_refine_needs_94e8277f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_operations_refine_needs_94e8277f_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_TenantOperationId, mut a0: Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_operations_refine_needs_94e8277f_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_operations_result_of_f030807f(mut a0: Tstrata_types_Output) -> Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u8) -> Tstd_Option_e1203502>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<dyn Fn(u8) -> Tstd_Option_e1203502> { k_strata_kernel_operations_result_of_f030807f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u8) -> Tstd_Option_e1203502>>) };
}

pub fn k_strata_kernel_operations_result_of_f030807f_l_0(mut cp_4: Tstrata_types_Output, mut a0: Tstrata_types_StateRevision) -> Arc<dyn Fn(u8) -> Tstd_Option_e1203502> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: u8| -> Tstd_Option_e1203502 { k_strata_kernel_operations_result_of_f030807f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u8) -> Tstd_Option_e1203502>) };
}

pub fn k_strata_kernel_operations_result_of_f030807f_l_1(mut cp_2: Tstrata_types_Output, mut cp_3: Tstrata_types_StateRevision, mut a0: u8) -> Tstd_Option_e1203502 {
return k_strata_kernel_operations_result_of_f030807f_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4>> { k_strata_kernel_query_plan_explain_query_6f15d3a1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4>>>) };
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1_l_0(mut cp_8: Tstrata_types_State, mut a0: Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4> { k_strata_kernel_query_plan_explain_query_6f15d3a1_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4>>) };
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1_l_1(mut cp_6: Tstrata_types_State, mut cp_7: Tstrata_types_QueryId, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Tstd_Option_bb81b09c| -> Tstrata_types_Result_31667ca4 { k_strata_kernel_query_plan_explain_query_6f15d3a1_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4>) };
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1_l_2(mut cp_3: Tstrata_types_State, mut cp_4: Tstrata_types_QueryId, mut cp_5: Tstrata_types_Principal, mut a0: Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4 {
return k_strata_kernel_query_plan_explain_query_6f15d3a1_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_kernel_query_plan_field_stats_0de41159(mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_kernel_query_plan_FieldStats> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_kernel_query_plan_FieldStats { k_strata_kernel_query_plan_field_stats_0de41159_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_kernel_query_plan_FieldStats>) };
}

pub fn k_strata_kernel_query_plan_field_stats_0de41159_l_0(mut cp_1: Arc<Vec<Tstrata_types_Record>>, mut a0: Tstrata_types_FieldId) -> Tstrata_kernel_query_plan_FieldStats {
return k_strata_kernel_query_plan_field_stats_0de41159_u(cp_1, a0);
}

pub fn k_strata_kernel_query_plan_field_stats_of_7a6356cc(mut a0: u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats>>> {
return { let __c0 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats>> { k_strata_kernel_query_plan_field_stats_of_7a6356cc_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats>>>) };
}

pub fn k_strata_kernel_query_plan_field_stats_of_7a6356cc_l_0(mut cp_8: u64, mut a0: u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats> { k_strata_kernel_query_plan_field_stats_of_7a6356cc_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats>>) };
}

pub fn k_strata_kernel_query_plan_field_stats_of_7a6356cc_l_1(mut cp_6: u64, mut cp_7: u64, mut a0: u64) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Arc<Vec<Tstd_Tuple2_761eea02>>| -> Tstrata_kernel_query_plan_FieldStats { k_strata_kernel_query_plan_field_stats_of_7a6356cc_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats>) };
}

pub fn k_strata_kernel_query_plan_field_stats_of_7a6356cc_l_2(mut cp_3: u64, mut cp_4: u64, mut cp_5: u64, mut a0: Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats {
return k_strata_kernel_query_plan_field_stats_of_7a6356cc_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_kernel_query_plan_plan_name_dc20b6cf(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_QueryDef) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<String>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_QueryDef| -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<String>> { k_strata_kernel_query_plan_plan_name_dc20b6cf_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_QueryDef) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<String>>>) };
}

pub fn k_strata_kernel_query_plan_plan_name_dc20b6cf_l_0(mut cp_4: Tstrata_types_TenantSchema, mut a0: Tstrata_types_QueryDef) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<String>> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstd_Option_bb81b09c| -> Arc<String> { k_strata_kernel_query_plan_plan_name_dc20b6cf_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<String>>) };
}

pub fn k_strata_kernel_query_plan_plan_name_dc20b6cf_l_1(mut cp_2: Tstrata_types_TenantSchema, mut cp_3: Tstrata_types_QueryDef, mut a0: Tstd_Option_bb81b09c) -> Arc<String> {
return k_strata_kernel_query_plan_plan_name_dc20b6cf_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_query_plan_query_stats_9b6602b8(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_QueryDef) -> Tstrata_kernel_query_plan_TypeStats> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_QueryDef| -> Tstrata_kernel_query_plan_TypeStats { k_strata_kernel_query_plan_query_stats_9b6602b8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_QueryDef) -> Tstrata_kernel_query_plan_TypeStats>) };
}

pub fn k_strata_kernel_query_plan_query_stats_9b6602b8_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_QueryDef) -> Tstrata_kernel_query_plan_TypeStats {
return k_strata_kernel_query_plan_query_stats_9b6602b8_u(cp_1, a0);
}

pub fn k_strata_kernel_query_plan_read_missing_b3dc81c3(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ReadRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_query_plan_read_missing_b3dc81c3_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_query_plan_read_missing_b3dc81c3_l_0(mut cp_4: Tstrata_types_State, mut a0: Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_query_plan_read_missing_b3dc81c3_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_query_plan_read_missing_b3dc81c3_l_1(mut cp_2: Tstrata_types_State, mut cp_3: Tstrata_types_ReadRequest, mut a0: Tstrata_types_Context) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_query_plan_read_missing_b3dc81c3_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_query_plan_read_missing_wi_0147f859(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ReadRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>>> { k_strata_kernel_query_plan_read_missing_wi_0147f859_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>>>>) };
}

pub fn k_strata_kernel_query_plan_read_missing_wi_0147f859_l_0(mut cp_8: Tstrata_types_State, mut a0: Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_query_plan_read_missing_wi_0147f859_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_query_plan_read_missing_wi_0147f859_l_1(mut cp_6: Tstrata_types_State, mut cp_7: Tstrata_types_ReadRequest, mut a0: Tstrata_types_Context) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Tstd_Option_bb81b09c| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_query_plan_read_missing_wi_0147f859_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_query_plan_read_missing_wi_0147f859_l_2(mut cp_3: Tstrata_types_State, mut cp_4: Tstrata_types_ReadRequest, mut cp_5: Tstrata_types_Context, mut a0: Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_query_plan_read_missing_wi_0147f859_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_kernel_query_plan_read_named_plan_62c80ec7(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> Tstrata_types_Result_65680078>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ReadRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> Tstrata_types_Result_65680078>> { k_strata_kernel_query_plan_read_named_plan_62c80ec7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> Tstrata_types_Result_65680078>>>) };
}

pub fn k_strata_kernel_query_plan_read_named_plan_62c80ec7_l_0(mut cp_8: Tstrata_types_State, mut a0: Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> Tstrata_types_Result_65680078>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> Tstrata_types_Result_65680078> { k_strata_kernel_query_plan_read_named_plan_62c80ec7_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> Tstrata_types_Result_65680078>>) };
}

pub fn k_strata_kernel_query_plan_read_named_plan_62c80ec7_l_1(mut cp_6: Tstrata_types_State, mut cp_7: Tstrata_types_ReadRequest, mut a0: Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> Tstrata_types_Result_65680078> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Tstrata_kernel_query_plan_QueryPlan| -> Tstrata_types_Result_65680078 { k_strata_kernel_query_plan_read_named_plan_62c80ec7_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> Tstrata_types_Result_65680078>) };
}

pub fn k_strata_kernel_query_plan_read_named_plan_62c80ec7_l_2(mut cp_3: Tstrata_types_State, mut cp_4: Tstrata_types_ReadRequest, mut cp_5: Tstrata_types_Context, mut a0: Tstrata_kernel_query_plan_QueryPlan) -> Tstrata_types_Result_65680078 {
return k_strata_kernel_query_plan_read_named_plan_62c80ec7_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_kernel_read_audience_needs_3570adbd(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_read_audience_needs_3570adbd_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_Record) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_read_audience_needs_3570adbd_u(cp_1, a0);
}

pub fn k_strata_kernel_read_read_needs_155572f4(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ReadRequest| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_read_read_needs_155572f4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_read_read_needs_155572f4_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_ReadRequest) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_read_read_needs_155572f4_u(cp_1, a0);
}

pub fn k_strata_kernel_read_read_needs_with_stats_2c4a0045(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ReadRequest| -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_read_read_needs_with_stats_2c4a0045_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_read_read_needs_with_stats_2c4a0045_l_0(mut cp_4: Tstrata_types_TenantSchema, mut a0: Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstd_Option_bb81b09c| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_read_read_needs_with_stats_2c4a0045_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_read_read_needs_with_stats_2c4a0045_l_1(mut cp_2: Tstrata_types_TenantSchema, mut cp_3: Tstrata_types_ReadRequest, mut a0: Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_read_read_needs_with_stats_2c4a0045_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_retention_due_need_2ab47f41(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19> { k_strata_kernel_retention_due_need_2ab47f41_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19>>) };
}

pub fn k_strata_kernel_retention_due_need_2ab47f41_l_0(mut cp_4: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstd_Option_7793767e| -> Tstd_Option_d7d56b19 { k_strata_kernel_retention_due_need_2ab47f41_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19>) };
}

pub fn k_strata_kernel_retention_due_need_2ab47f41_l_1(mut cp_2: Tstrata_types_ObjectTypeDef, mut cp_3: Tstrata_types_Timestamp, mut a0: Tstd_Option_7793767e) -> Tstd_Option_d7d56b19 {
return k_strata_kernel_retention_due_need_2ab47f41_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_retention_due_page_182e01fb(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeDef| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>> { k_strata_kernel_retention_due_page_182e01fb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>>>) };
}

pub fn k_strata_kernel_retention_due_page_182e01fb_l_0(mut cp_8: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf> { k_strata_kernel_retention_due_page_182e01fb_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>>) };
}

pub fn k_strata_kernel_retention_due_page_182e01fb_l_1(mut cp_6: Tstrata_kernel_rules_Lookup, mut cp_7: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Tstd_Option_7793767e| -> Tstrata_types_Result_faa702cf { k_strata_kernel_retention_due_page_182e01fb_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>) };
}

pub fn k_strata_kernel_retention_due_page_182e01fb_l_2(mut cp_3: Tstrata_kernel_rules_Lookup, mut cp_4: Tstrata_types_ObjectTypeDef, mut cp_5: Tstrata_types_Timestamp, mut a0: Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf {
return k_strata_kernel_retention_due_page_182e01fb_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_kernel_retention_needs_28aea3e9(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Intent| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_retention_needs_28aea3e9_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_retention_needs_28aea3e9_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_retention_needs_28aea3e9_u(cp_1, a0);
}

pub fn k_strata_kernel_rewrite_new_cells_04ff42d5(mut a0: Tstrata_types_SchemaChange) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Tstd_Tuple2_8f02d251>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<Vec<Tstd_Tuple2_8f02d251>> { k_strata_kernel_rewrite_new_cells_04ff42d5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Tstd_Tuple2_8f02d251>>>) };
}

pub fn k_strata_kernel_rewrite_new_cells_04ff42d5_l_0(mut cp_1: Tstrata_types_SchemaChange, mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstd_Tuple2_8f02d251>> {
return k_strata_kernel_rewrite_new_cells_04ff42d5_u(cp_1, a0);
}

pub fn k_strata_kernel_rules_held_capabilities_53793ef5(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstd_Set_284063f7> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Tstd_Set_284063f7 { k_strata_kernel_rules_held_capabilities_53793ef5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Tstd_Set_284063f7>) };
}

pub fn k_strata_kernel_rules_held_capabilities_53793ef5_l_0(mut cp_1: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Tstd_Set_284063f7 {
return k_strata_kernel_rules_held_capabilities_53793ef5_u(cp_1, a0);
}

pub fn k_strata_kernel_search_candidates_in_b331c903(mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_kernel_search_Probe) -> Arc<Vec<Tstrata_kernel_search_Candidate>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeDef| -> Arc<dyn Fn(Tstrata_kernel_search_Probe) -> Arc<Vec<Tstrata_kernel_search_Candidate>>> { k_strata_kernel_search_candidates_in_b331c903_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_kernel_search_Probe) -> Arc<Vec<Tstrata_kernel_search_Candidate>>>>) };
}

pub fn k_strata_kernel_search_candidates_in_b331c903_l_0(mut cp_4: Arc<Vec<Tstrata_types_Record>>, mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_kernel_search_Probe) -> Arc<Vec<Tstrata_kernel_search_Candidate>>> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_search_Probe| -> Arc<Vec<Tstrata_kernel_search_Candidate>> { k_strata_kernel_search_candidates_in_b331c903_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_search_Probe) -> Arc<Vec<Tstrata_kernel_search_Candidate>>>) };
}

pub fn k_strata_kernel_search_candidates_in_b331c903_l_1(mut cp_2: Arc<Vec<Tstrata_types_Record>>, mut cp_3: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_kernel_search_Probe) -> Arc<Vec<Tstrata_kernel_search_Candidate>> {
return k_strata_kernel_search_candidates_in_b331c903_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_search_entries_of_821c06e8(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<Vec<Tstd_Tuple2_98a2d717>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<Vec<Tstd_Tuple2_98a2d717>> { k_strata_kernel_search_entries_of_821c06e8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<Vec<Tstd_Tuple2_98a2d717>>>) };
}

pub fn k_strata_kernel_search_entries_of_821c06e8_l_0(mut cp_1: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_Record) -> Arc<Vec<Tstd_Tuple2_98a2d717>> {
return k_strata_kernel_search_entries_of_821c06e8_u(cp_1, a0);
}

pub fn k_strata_kernel_segments_Reads_field_names_aed2ab3f(mut a0: Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<Vec<Arc<String>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<Vec<Arc<String>>> { k_strata_kernel_segments_Reads_field_names_aed2ab3f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<Vec<Arc<String>>>>) };
}

pub fn k_strata_kernel_segments_Reads_field_names_aed2ab3f_l_0(mut cp_1: Tstrata_kernel_segments_Reads, mut a0: Tstrata_types_ObjectTypeId) -> Arc<Vec<Arc<String>>> {
return k_strata_kernel_segments_Reads_field_names_aed2ab3f_u(cp_1, a0);
}

pub fn k_strata_kernel_segments_Reads_objects_2d4b8dc0(mut a0: Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Set_ea0251ef> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstd_Set_ea0251ef { k_strata_kernel_segments_Reads_objects_2d4b8dc0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Set_ea0251ef>) };
}

pub fn k_strata_kernel_segments_Reads_objects_2d4b8dc0_l_0(mut cp_1: Tstrata_kernel_segments_Reads, mut a0: Tstrata_types_ObjectTypeId) -> Tstd_Set_ea0251ef {
return k_strata_kernel_segments_Reads_objects_2d4b8dc0_u(cp_1, a0);
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentWrite) -> Tstd_Tuple2_f875893f> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_SegmentWrite| -> Tstd_Tuple2_f875893f { k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_SegmentWrite) -> Tstd_Tuple2_f875893f>) };
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0(mut cp_1: Tstrata_kernel_segments_SegmentTables, mut a0: Tstrata_kernel_segments_SegmentWrite) -> Tstd_Tuple2_f875893f {
return k_strata_kernel_segments_SegmentTables_app_ee9100c2_u(cp_1, a0);
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentWrite) -> Tstrata_types_Result_8b9d1c78> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_SegmentWrite| -> Tstrata_types_Result_8b9d1c78 { k_strata_kernel_segments_SegmentTables_che_8a2f0b22_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_SegmentWrite) -> Tstrata_types_Result_8b9d1c78>) };
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_l_0(mut cp_1: Tstrata_kernel_segments_SegmentTables, mut a0: Tstrata_kernel_segments_SegmentWrite) -> Tstrata_types_Result_8b9d1c78 {
return k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u(cp_1, a0);
}

pub fn k_strata_kernel_segments_SegmentTables_due_39d139b2(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>>> { k_strata_kernel_segments_SegmentTables_due_39d139b2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_due_39d139b2_l_0(mut cp_8: Tstrata_kernel_segments_SegmentTables, mut a0: Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>> { k_strata_kernel_segments_SegmentTables_due_39d139b2_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_due_39d139b2_l_1(mut cp_6: Tstrata_kernel_segments_SegmentTables, mut cp_7: Tstrata_types_SegmentId, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Big| -> Arc<Vec<Tstrata_kernel_segments_Wake>> { k_strata_kernel_segments_SegmentTables_due_39d139b2_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_due_39d139b2_l_2(mut cp_3: Tstrata_kernel_segments_SegmentTables, mut cp_4: Tstrata_types_SegmentId, mut cp_5: Tstrata_types_Timestamp, mut a0: Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>> {
return k_strata_kernel_segments_SegmentTables_due_39d139b2_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_kernel_segments_SegmentTables_eve_0615ee61(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstd_Tuple2_38149f98>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Big) -> Arc<Vec<Tstd_Tuple2_38149f98>>> { k_strata_kernel_segments_SegmentTables_eve_0615ee61_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstd_Tuple2_38149f98>>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_eve_0615ee61_l_0(mut cp_4: Tstrata_kernel_segments_SegmentTables, mut a0: u64) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstd_Tuple2_38149f98>>> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Big| -> Arc<Vec<Tstd_Tuple2_38149f98>> { k_strata_kernel_segments_SegmentTables_eve_0615ee61_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<Vec<Tstd_Tuple2_38149f98>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_eve_0615ee61_l_1(mut cp_2: Tstrata_kernel_segments_SegmentTables, mut cp_3: u64, mut a0: Big) -> Arc<Vec<Tstd_Tuple2_38149f98>> {
return k_strata_kernel_segments_SegmentTables_eve_0615ee61_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_segments_SegmentTables_mem_74f366df(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_kernel_segments_Membership>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<Vec<Tstrata_kernel_segments_Membership>> { k_strata_kernel_segments_SegmentTables_mem_74f366df_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_mem_74f366df_l_0(mut cp_1: Tstrata_kernel_segments_SegmentTables, mut a0: Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_kernel_segments_Membership>> {
return k_strata_kernel_segments_SegmentTables_mem_74f366df_u(cp_1, a0);
}

pub fn k_strata_kernel_segments_SegmentTables_mem_ccf07813(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>> { k_strata_kernel_segments_SegmentTables_mem_ccf07813_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_mem_ccf07813_l_0(mut cp_8: Tstrata_kernel_segments_SegmentTables, mut a0: Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Tstd_Option_1e1b3699| -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>> { k_strata_kernel_segments_SegmentTables_mem_ccf07813_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_mem_ccf07813_l_1(mut cp_6: Tstrata_kernel_segments_SegmentTables, mut cp_7: Tstrata_types_SegmentId, mut a0: Tstd_Option_1e1b3699) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Big| -> Arc<Vec<Tstrata_kernel_segments_Membership>> { k_strata_kernel_segments_SegmentTables_mem_ccf07813_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_mem_ccf07813_l_2(mut cp_3: Tstrata_kernel_segments_SegmentTables, mut cp_4: Tstrata_types_SegmentId, mut cp_5: Tstd_Option_1e1b3699, mut a0: Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>> {
return k_strata_kernel_segments_SegmentTables_mem_ccf07813_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_kernel_segments_SegmentTables_row_862ec45c(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_8b48a8ec>>) -> Tstrata_kernel_segments_Rows> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstd_Tuple2_8b48a8ec>>| -> Tstrata_kernel_segments_Rows { k_strata_kernel_segments_SegmentTables_row_862ec45c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_8b48a8ec>>) -> Tstrata_kernel_segments_Rows>) };
}

pub fn k_strata_kernel_segments_SegmentTables_row_862ec45c_l_0(mut cp_1: Tstrata_kernel_segments_SegmentTables, mut a0: Arc<Vec<Tstd_Tuple2_8b48a8ec>>) -> Tstrata_kernel_segments_Rows {
return k_strata_kernel_segments_SegmentTables_row_862ec45c_u(cp_1, a0);
}

pub fn k_strata_kernel_segments_SegmentWrite_merg_8f21a5c4(mut a0: Tstrata_kernel_segments_SegmentWrite) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentWrite) -> Tstrata_kernel_segments_SegmentWrite> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_SegmentWrite| -> Tstrata_kernel_segments_SegmentWrite { k_strata_kernel_segments_SegmentWrite_merg_8f21a5c4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_SegmentWrite) -> Tstrata_kernel_segments_SegmentWrite>) };
}

pub fn k_strata_kernel_segments_SegmentWrite_merg_8f21a5c4_l_0(mut cp_1: Tstrata_kernel_segments_SegmentWrite, mut a0: Tstrata_kernel_segments_SegmentWrite) -> Tstrata_kernel_segments_SegmentWrite {
return k_strata_kernel_segments_SegmentWrite_merg_8f21a5c4_u(cp_1, a0);
}

pub fn k_strata_kernel_segments_analyze_3fa0f092(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_971ee488>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_971ee488> { k_strata_kernel_segments_analyze_3fa0f092_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_971ee488>>) };
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_l_0(mut cp_4: Tstrata_types_TenantSchema, mut a0: Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_971ee488> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Result_971ee488 { k_strata_kernel_segments_analyze_3fa0f092_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_971ee488>) };
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_l_1(mut cp_2: Tstrata_types_TenantSchema, mut cp_3: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_Expr) -> Tstrata_types_Result_971ee488 {
return k_strata_kernel_segments_analyze_3fa0f092_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_segments_batch_current_c095229c(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> u8 { k_strata_kernel_segments_batch_current_c095229c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>) };
}

pub fn k_strata_kernel_segments_batch_current_c095229c_l_0(mut cp_1: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Batch) -> u8 {
return k_strata_kernel_segments_batch_current_c095229c_u(cp_1, a0);
}

pub fn k_strata_kernel_segments_batch_load_f921f36f(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad> { k_strata_kernel_segments_batch_load_f921f36f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad>>) };
}

pub fn k_strata_kernel_segments_batch_load_f921f36f_l_0(mut cp_4: Tstrata_kernel_segments_Segment, mut a0: Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_kernel_segments_BatchLoad { k_strata_kernel_segments_batch_load_f921f36f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad>) };
}

pub fn k_strata_kernel_segments_batch_load_f921f36f_l_1(mut cp_2: Tstrata_kernel_segments_Segment, mut cp_3: Tstrata_kernel_segments_Batch, mut a0: Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad {
return k_strata_kernel_segments_batch_load_f921f36f_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>> { k_strata_kernel_segments_batch_targets_3dd986bb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>>>) };
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_0(mut cp_13: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Record>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>> { k_strata_kernel_segments_batch_targets_3dd986bb_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>>) };
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_1(mut cp_11: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_12: Tstrata_kernel_segments_Batch, mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Wake>>| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75> { k_strata_kernel_segments_batch_targets_3dd986bb_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>) };
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_2(mut cp_8: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_9: Tstrata_kernel_segments_Batch, mut cp_10: Arc<Vec<Tstrata_types_Record>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75> {
return { let __c0 = cp_8; let __c1 = cp_9; let __c2 = cp_10; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Tuple2_ad799d75 { k_strata_kernel_segments_batch_targets_3dd986bb_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>) };
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_3(mut cp_4: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_5: Tstrata_kernel_segments_Batch, mut cp_6: Arc<Vec<Tstrata_types_Record>>, mut cp_7: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut a0: Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75 {
return k_strata_kernel_segments_batch_targets_3dd986bb_u(cp_4, cp_5, cp_6, cp_7, a0);
}

pub fn k_strata_kernel_segments_count_3d91d0a9(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>>> { k_strata_kernel_segments_count_3d91d0a9_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>>>>) };
}

pub fn k_strata_kernel_segments_count_3d91d0a9_l_0(mut cp_13: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>> { k_strata_kernel_segments_count_3d91d0a9_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>>>) };
}

pub fn k_strata_kernel_segments_count_3d91d0a9_l_1(mut cp_11: Tstrata_types_State, mut cp_12: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Tstd_Option_2613afbc| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3> { k_strata_kernel_segments_count_3d91d0a9_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>>) };
}

pub fn k_strata_kernel_segments_count_3d91d0a9_l_2(mut cp_8: Tstrata_types_State, mut cp_9: Tstrata_types_Principal, mut cp_10: Tstrata_kernel_segments_Segment, mut a0: Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3> {
return { let __c0 = cp_8; let __c1 = cp_9; let __c2 = cp_10; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_7d86acb3 { k_strata_kernel_segments_count_3d91d0a9_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>) };
}

pub fn k_strata_kernel_segments_count_3d91d0a9_l_3(mut cp_4: Tstrata_types_State, mut cp_5: Tstrata_types_Principal, mut cp_6: Tstrata_kernel_segments_Segment, mut cp_7: Tstd_Option_2613afbc, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3 {
return k_strata_kernel_segments_count_3d91d0a9_u(cp_4, cp_5, cp_6, cp_7, a0);
}

pub fn k_strata_kernel_segments_count_plan_f0a52508(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan> { k_strata_kernel_segments_count_plan_f0a52508_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan>>) };
}

pub fn k_strata_kernel_segments_count_plan_f0a52508_l_0(mut cp_4: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Tstrata_kernel_segments_CountPlan { k_strata_kernel_segments_count_plan_f0a52508_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan>) };
}

pub fn k_strata_kernel_segments_count_plan_f0a52508_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan {
return k_strata_kernel_segments_count_plan_f0a52508_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_segments_decide_targets_b0650388(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>> { k_strata_kernel_segments_decide_targets_b0650388_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>>>) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_0(mut cp_13: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Target>>| -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>> { k_strata_kernel_segments_decide_targets_b0650388_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>>) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_1(mut cp_11: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_12: Tstrata_types_State, mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Rows| -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73> { k_strata_kernel_segments_decide_targets_b0650388_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_2(mut cp_8: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_9: Tstrata_types_State, mut cp_10: Arc<Vec<Tstrata_kernel_segments_Target>>, mut a0: Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73> {
return { let __c0 = cp_8; let __c1 = cp_9; let __c2 = cp_10; let __c3 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Occasion| -> Tstrata_types_Result_3861bb73 { k_strata_kernel_segments_decide_targets_b0650388_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3(mut cp_4: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_5: Tstrata_types_State, mut cp_6: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_7: Tstrata_kernel_segments_Rows, mut a0: Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73 {
return k_strata_kernel_segments_decide_targets_b0650388_u(cp_4, cp_5, cp_6, cp_7, a0);
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>> { k_strata_kernel_segments_decide_write_7e44a47d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_0(mut cp_19: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>> {
return { let __c0 = cp_19; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Target>>| -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>> { k_strata_kernel_segments_decide_write_7e44a47d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_1(mut cp_17: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_18: Tstrata_types_State, mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>> {
return { let __c0 = cp_17; let __c1 = cp_18; let __c2 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Rows| -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>> { k_strata_kernel_segments_decide_write_7e44a47d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_2(mut cp_14: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_15: Tstrata_types_State, mut cp_16: Arc<Vec<Tstrata_kernel_segments_Target>>, mut a0: Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>> {
return { let __c0 = cp_14; let __c1 = cp_15; let __c2 = cp_16; let __c3 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Occasion| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73> { k_strata_kernel_segments_decide_write_7e44a47d_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_3(mut cp_10: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_11: Tstrata_types_State, mut cp_12: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_13: Tstrata_kernel_segments_Rows, mut a0: Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73> {
return { let __c0 = cp_10; let __c1 = cp_11; let __c2 = cp_12; let __c3 = cp_13; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_3861bb73 { k_strata_kernel_segments_decide_write_7e44a47d_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_4(mut cp_5: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_6: Tstrata_types_State, mut cp_7: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_8: Tstrata_kernel_segments_Rows, mut cp_9: Tstrata_kernel_segments_Occasion, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3861bb73 {
return k_strata_kernel_segments_decide_write_7e44a47d_u(cp_5, cp_6, cp_7, cp_8, cp_9, a0);
}

pub fn k_strata_kernel_segments_define_33ed1fd6(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Segment>>| -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>> { k_strata_kernel_segments_define_33ed1fd6_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>>>) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_0(mut cp_8: Tstrata_types_TenantState, mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Definition| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026> { k_strata_kernel_segments_define_33ed1fd6_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>>) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_1(mut cp_6: Tstrata_types_TenantState, mut cp_7: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_af620026 { k_strata_kernel_segments_define_33ed1fd6_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_4: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_5: Tstrata_kernel_segments_Definition, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_af620026 {
return k_strata_kernel_segments_define_33ed1fd6_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_kernel_segments_definer_problems_777608ef(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>>> { k_strata_kernel_segments_definer_problems_777608ef_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>>>>) };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_0(mut cp_13: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>> { k_strata_kernel_segments_definer_problems_777608ef_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>>>) };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_1(mut cp_11: Tstrata_types_TenantState, mut cp_12: Tstrata_types_Principal, mut a0: Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>> { k_strata_kernel_segments_definer_problems_777608ef_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>>) };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_2(mut cp_8: Tstrata_types_TenantState, mut cp_9: Tstrata_types_Principal, mut cp_10: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>> {
return { let __c0 = cp_8; let __c1 = cp_9; let __c2 = cp_10; let __c3 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Reads| -> Arc<Vec<Arc<String>>> { k_strata_kernel_segments_definer_problems_777608ef_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>) };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_3(mut cp_4: Tstrata_types_TenantState, mut cp_5: Tstrata_types_Principal, mut cp_6: Tstrata_types_ObjectTypeId, mut cp_7: Tstrata_types_FieldId, mut a0: Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>> {
return k_strata_kernel_segments_definer_problems_777608ef_u(cp_4, cp_5, cp_6, cp_7, a0);
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentKey| -> Tstrata_types_SegmentId { k_strata_kernel_segments_derive_segment_id_5a47b808_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId>) };
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_l_0(mut cp_1: Tstrata_types_TenantId, mut a0: Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId {
return k_strata_kernel_segments_derive_segment_id_5a47b808_u(cp_1, a0);
}

pub fn k_strata_kernel_segments_draft_875a5cd2(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>> { k_strata_kernel_segments_draft_875a5cd2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>>>) };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_l_0(mut cp_13: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>> { k_strata_kernel_segments_draft_875a5cd2_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>>) };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_l_1(mut cp_11: Tstrata_types_TenantState, mut cp_12: Tstrata_types_Principal, mut a0: Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3> { k_strata_kernel_segments_draft_875a5cd2_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>) };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_l_2(mut cp_8: Tstrata_types_TenantState, mut cp_9: Tstrata_types_Principal, mut cp_10: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3> {
return { let __c0 = cp_8; let __c1 = cp_9; let __c2 = cp_10; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Result_ed72a8d3 { k_strata_kernel_segments_draft_875a5cd2_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>) };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_l_3(mut cp_4: Tstrata_types_TenantState, mut cp_5: Tstrata_types_Principal, mut cp_6: Tstrata_types_ObjectTypeId, mut cp_7: Tstrata_types_FieldId, mut a0: Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3 {
return k_strata_kernel_segments_draft_875a5cd2_u(cp_4, cp_5, cp_6, cp_7, a0);
}

pub fn k_strata_kernel_segments_erase_1b633f24(mut a0: Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Wake>>| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>> { k_strata_kernel_segments_erase_1b633f24_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>>>) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_0(mut cp_13: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>> { k_strata_kernel_segments_erase_1b633f24_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>>) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_1(mut cp_11: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut cp_12: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744> { k_strata_kernel_segments_erase_1b633f24_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_2(mut cp_8: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut cp_9: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut cp_10: Tstrata_types_PrincipalId, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744> {
return { let __c0 = cp_8; let __c1 = cp_9; let __c2 = cp_10; let __c3 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Occasion| -> Tstd_Tuple2_13c9c744 { k_strata_kernel_segments_erase_1b633f24_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_3(mut cp_4: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut cp_5: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut cp_6: Tstrata_types_PrincipalId, mut cp_7: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744 {
return k_strata_kernel_segments_erase_1b633f24_u(cp_4, cp_5, cp_6, cp_7, a0);
}

pub fn k_strata_kernel_segments_evaluate_4531040b(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80>>> { k_strata_kernel_segments_evaluate_4531040b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80>>>>) };
}

pub fn k_strata_kernel_segments_evaluate_4531040b_l_0(mut cp_13: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80>>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80>> { k_strata_kernel_segments_evaluate_4531040b_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80>>>) };
}

pub fn k_strata_kernel_segments_evaluate_4531040b_l_1(mut cp_11: Tstrata_kernel_segments_Segment, mut cp_12: Tstrata_types_State, mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80>> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80> { k_strata_kernel_segments_evaluate_4531040b_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80>>) };
}

pub fn k_strata_kernel_segments_evaluate_4531040b_l_2(mut cp_8: Tstrata_kernel_segments_Segment, mut cp_9: Tstrata_types_State, mut cp_10: Tstrata_types_Record, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80> {
return { let __c0 = cp_8; let __c1 = cp_9; let __c2 = cp_10; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_472c5b80 { k_strata_kernel_segments_evaluate_4531040b_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80>) };
}

pub fn k_strata_kernel_segments_evaluate_4531040b_l_3(mut cp_4: Tstrata_kernel_segments_Segment, mut cp_5: Tstrata_types_State, mut cp_6: Tstrata_types_Record, mut cp_7: Tstrata_types_PrincipalId, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80 {
return k_strata_kernel_segments_evaluate_4531040b_u(cp_4, cp_5, cp_6, cp_7, a0);
}

pub fn k_strata_kernel_segments_evaluate_all_905573ac(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Set_129b97bf) -> Tstd_Set_129b97bf>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Set_129b97bf) -> Tstd_Set_129b97bf>> { k_strata_kernel_segments_evaluate_all_905573ac_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Set_129b97bf) -> Tstd_Set_129b97bf>>>) };
}

pub fn k_strata_kernel_segments_evaluate_all_905573ac_l_0(mut cp_8: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Set_129b97bf) -> Tstd_Set_129b97bf>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstd_Set_129b97bf) -> Tstd_Set_129b97bf> { k_strata_kernel_segments_evaluate_all_905573ac_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Set_129b97bf) -> Tstd_Set_129b97bf>>) };
}

pub fn k_strata_kernel_segments_evaluate_all_905573ac_l_1(mut cp_6: Tstrata_kernel_segments_Segment, mut cp_7: Tstrata_types_State, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Set_129b97bf) -> Tstd_Set_129b97bf> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Tstd_Set_129b97bf| -> Tstd_Set_129b97bf { k_strata_kernel_segments_evaluate_all_905573ac_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_129b97bf) -> Tstd_Set_129b97bf>) };
}

pub fn k_strata_kernel_segments_evaluate_all_905573ac_l_2(mut cp_3: Tstrata_kernel_segments_Segment, mut cp_4: Tstrata_types_State, mut cp_5: Tstrata_types_Timestamp, mut a0: Tstd_Set_129b97bf) -> Tstd_Set_129b97bf {
return k_strata_kernel_segments_evaluate_all_905573ac_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_kernel_segments_from_decl_aa20516d(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentKey| -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>> { k_strata_kernel_segments_from_decl_aa20516d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>>>) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_0(mut cp_13: Tstrata_types_TenantId, mut a0: Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentDecl| -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>> { k_strata_kernel_segments_from_decl_aa20516d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>>) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_1(mut cp_11: Tstrata_types_TenantId, mut cp_12: Tstrata_types_SegmentKey, mut a0: Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Tstd_Option_e67dac91| -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2> { k_strata_kernel_segments_from_decl_aa20516d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_2(mut cp_8: Tstrata_types_TenantId, mut cp_9: Tstrata_types_SegmentKey, mut cp_10: Tstrata_types_SegmentDecl, mut a0: Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2> {
return { let __c0 = cp_8; let __c1 = cp_9; let __c2 = cp_10; let __c3 = a0; (Arc::new(move |_a0: u8| -> Tstrata_types_Result_c4b92de2 { k_strata_kernel_segments_from_decl_aa20516d_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_3(mut cp_4: Tstrata_types_TenantId, mut cp_5: Tstrata_types_SegmentKey, mut cp_6: Tstrata_types_SegmentDecl, mut cp_7: Tstd_Option_e67dac91, mut a0: u8) -> Tstrata_types_Result_c4b92de2 {
return k_strata_kernel_segments_from_decl_aa20516d_u(cp_4, cp_5, cp_6, cp_7, a0);
}

pub fn k_strata_kernel_segments_holds_capability_2de2fb15(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Arc<String>) -> u8> { k_strata_kernel_segments_holds_capability_2de2fb15_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
}

pub fn k_strata_kernel_segments_holds_capability_2de2fb15_l_0(mut cp_4: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> u8> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_segments_holds_capability_2de2fb15_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
}

pub fn k_strata_kernel_segments_holds_capability_2de2fb15_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_Principal, mut a0: Arc<String>) -> u8 {
return k_strata_kernel_segments_holds_capability_2de2fb15_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_segments_locate_b6f1ef24(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_rules_Lookup| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60> { k_strata_kernel_segments_locate_b6f1ef24_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60>>) };
}

pub fn k_strata_kernel_segments_locate_b6f1ef24_l_0(mut cp_4: Tstrata_kernel_segments_Segment, mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Tstrata_types_Result_0fb4ac60 { k_strata_kernel_segments_locate_b6f1ef24_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60>) };
}

pub fn k_strata_kernel_segments_locate_b6f1ef24_l_1(mut cp_2: Tstrata_kernel_segments_Segment, mut cp_3: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60 {
return k_strata_kernel_segments_locate_b6f1ef24_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb> { k_strata_kernel_segments_may_read_members_0d65a689_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb>>) };
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_l_0(mut cp_4: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Tstrata_types_Result_c7820ccb { k_strata_kernel_segments_may_read_members_0d65a689_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb>) };
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb {
return k_strata_kernel_segments_may_read_members_0d65a689_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_segments_member_visible_1e130fae(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>> { k_strata_kernel_segments_member_visible_1e130fae_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>>>) };
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_l_0(mut cp_13: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>> { k_strata_kernel_segments_member_visible_1e130fae_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>>) };
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_l_1(mut cp_11: Tstrata_kernel_rules_Lookup, mut cp_12: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7> { k_strata_kernel_segments_member_visible_1e130fae_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>) };
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_l_2(mut cp_8: Tstrata_kernel_rules_Lookup, mut cp_9: Tstrata_types_Principal, mut cp_10: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7> {
return { let __c0 = cp_8; let __c1 = cp_9; let __c2 = cp_10; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_c4a3b3f7 { k_strata_kernel_segments_member_visible_1e130fae_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>) };
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_l_3(mut cp_4: Tstrata_kernel_rules_Lookup, mut cp_5: Tstrata_types_Principal, mut cp_6: Tstrata_kernel_segments_Segment, mut cp_7: Tstrata_types_Record, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7 {
return k_strata_kernel_segments_member_visible_1e130fae_u(cp_4, cp_5, cp_6, cp_7, a0);
}

pub fn k_strata_kernel_segments_members_page_2520b934(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>> { k_strata_kernel_segments_members_page_2520b934_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>>>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_0(mut cp_19: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>> {
return { let __c0 = cp_19; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>> { k_strata_kernel_segments_members_page_2520b934_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_1(mut cp_17: Tstrata_types_State, mut cp_18: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>> {
return { let __c0 = cp_17; let __c1 = cp_18; let __c2 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Membership>>| -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>> { k_strata_kernel_segments_members_page_2520b934_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_2(mut cp_14: Tstrata_types_State, mut cp_15: Tstrata_types_Principal, mut cp_16: Tstrata_kernel_segments_Segment, mut a0: Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>> {
return { let __c0 = cp_14; let __c1 = cp_15; let __c2 = cp_16; let __c3 = a0; (Arc::new(move |_a0: Big| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206> { k_strata_kernel_segments_members_page_2520b934_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_3(mut cp_10: Tstrata_types_State, mut cp_11: Tstrata_types_Principal, mut cp_12: Tstrata_kernel_segments_Segment, mut cp_13: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut a0: Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206> {
return { let __c0 = cp_10; let __c1 = cp_11; let __c2 = cp_12; let __c3 = cp_13; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_693af206 { k_strata_kernel_segments_members_page_2520b934_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_4(mut cp_5: Tstrata_types_State, mut cp_6: Tstrata_types_Principal, mut cp_7: Tstrata_kernel_segments_Segment, mut cp_8: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut cp_9: Big, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206 {
return k_strata_kernel_segments_members_page_2520b934_u(cp_5, cp_6, cp_7, cp_8, cp_9, a0);
}

pub fn k_strata_kernel_segments_my_segments_b2816875(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1> { k_strata_kernel_segments_my_segments_b2816875_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1>>) };
}

pub fn k_strata_kernel_segments_my_segments_b2816875_l_0(mut cp_4: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Membership>>| -> Tstrata_types_Result_62aa3ec1 { k_strata_kernel_segments_my_segments_b2816875_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1>) };
}

pub fn k_strata_kernel_segments_my_segments_b2816875_l_1(mut cp_2: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_3: Tstrata_types_Principal, mut a0: Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1 {
return k_strata_kernel_segments_my_segments_b2816875_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_segments_needs_for_3c15394f(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_segments_needs_for_3c15394f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_segments_needs_for_3c15394f_l_0(mut cp_4: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Target>>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_segments_needs_for_3c15394f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_segments_needs_for_3c15394f_l_1(mut cp_2: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_3: Tstrata_types_State, mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_segments_needs_for_3c15394f_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_segments_next_wake_42d6cef9(mut a0: Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_kernel_expr_Env) -> Tstd_Option_b2614e51> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_expr_Env| -> Tstd_Option_b2614e51 { k_strata_kernel_segments_next_wake_42d6cef9_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_expr_Env) -> Tstd_Option_b2614e51>) };
}

pub fn k_strata_kernel_segments_next_wake_42d6cef9_l_0(mut cp_1: Tstrata_types_Expr, mut a0: Tstrata_kernel_expr_Env) -> Tstd_Option_b2614e51 {
return k_strata_kernel_segments_next_wake_42d6cef9_u(cp_1, a0);
}

pub fn k_strata_kernel_segments_overlay_e74f38f0(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_6da49e2a>>) -> Tstrata_types_State> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstd_Tuple2_6da49e2a>>| -> Tstrata_types_State { k_strata_kernel_segments_overlay_e74f38f0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_6da49e2a>>) -> Tstrata_types_State>) };
}

pub fn k_strata_kernel_segments_overlay_e74f38f0_l_0(mut cp_1: Tstrata_types_State, mut a0: Arc<Vec<Tstd_Tuple2_6da49e2a>>) -> Tstrata_types_State {
return k_strata_kernel_segments_overlay_e74f38f0_u(cp_1, a0);
}

pub fn k_strata_kernel_segments_person_of_a0ed6d69(mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Option_1e1b3699> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Option_1e1b3699 { k_strata_kernel_segments_person_of_a0ed6d69_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Option_1e1b3699>) };
}

pub fn k_strata_kernel_segments_person_of_a0ed6d69_l_0(mut cp_1: Tstrata_types_Record, mut a0: Tstrata_types_FieldId) -> Tstd_Option_1e1b3699 {
return k_strata_kernel_segments_person_of_a0ed6d69_u(cp_1, a0);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan> { k_strata_kernel_segments_plan_change_7c6bc03f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan>>) };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_0(mut cp_4: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_DomainEvent>>| -> Tstrata_kernel_segments_ChangePlan { k_strata_kernel_segments_plan_change_7c6bc03f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan>) };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_1(mut cp_2: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_3: Tstrata_types_TenantSchema, mut a0: Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan {
return k_strata_kernel_segments_plan_change_7c6bc03f_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_segments_preview_d431df6f(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>> { k_strata_kernel_segments_preview_d431df6f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_0(mut cp_19: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>> {
return { let __c0 = cp_19; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>> { k_strata_kernel_segments_preview_d431df6f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_1(mut cp_17: Tstrata_types_State, mut cp_18: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>> {
return { let __c0 = cp_17; let __c1 = cp_18; let __c2 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Record>>| -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>> { k_strata_kernel_segments_preview_d431df6f_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_2(mut cp_14: Tstrata_types_State, mut cp_15: Tstrata_types_Principal, mut cp_16: Tstrata_kernel_segments_Segment, mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>> {
return { let __c0 = cp_14; let __c1 = cp_15; let __c2 = cp_16; let __c3 = a0; (Arc::new(move |_a0: u32| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d> { k_strata_kernel_segments_preview_d431df6f_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_3(mut cp_10: Tstrata_types_State, mut cp_11: Tstrata_types_Principal, mut cp_12: Tstrata_kernel_segments_Segment, mut cp_13: Arc<Vec<Tstrata_types_Record>>, mut a0: u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d> {
return { let __c0 = cp_10; let __c1 = cp_11; let __c2 = cp_12; let __c3 = cp_13; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_81a8c75d { k_strata_kernel_segments_preview_d431df6f_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_4(mut cp_5: Tstrata_types_State, mut cp_6: Tstrata_types_Principal, mut cp_7: Tstrata_kernel_segments_Segment, mut cp_8: Arc<Vec<Tstrata_types_Record>>, mut cp_9: u32, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d {
return k_strata_kernel_segments_preview_d431df6f_u(cp_5, cp_6, cp_7, cp_8, cp_9, a0);
}

pub fn k_strata_kernel_segments_principal_field_p_ce588556(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>>> { k_strata_kernel_segments_principal_field_p_ce588556_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>>>>) };
}

pub fn k_strata_kernel_segments_principal_field_p_ce588556_l_0(mut cp_4: Tstrata_types_TenantSchema, mut a0: Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>>> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<Vec<Arc<String>>> { k_strata_kernel_segments_principal_field_p_ce588556_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>>>) };
}

pub fn k_strata_kernel_segments_principal_field_p_ce588556_l_1(mut cp_2: Tstrata_types_TenantSchema, mut cp_3: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>> {
return k_strata_kernel_segments_principal_field_p_ce588556_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_segments_reads_of_21f88d02(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_Reads> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Tstrata_kernel_segments_Reads { k_strata_kernel_segments_reads_of_21f88d02_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_Reads>) };
}

pub fn k_strata_kernel_segments_reads_of_21f88d02_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_Reads {
return k_strata_kernel_segments_reads_of_21f88d02_u(cp_1, a0);
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_segments_record_needs_61eed0a7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7_l_0(mut cp_4: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Record>>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_segments_record_needs_61eed0a7_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7_l_1(mut cp_2: Tstrata_kernel_segments_Segment, mut cp_3: Tstrata_types_State, mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_segments_record_needs_61eed0a7_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_segments_remove_68458c0f(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Segment>>| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>> { k_strata_kernel_segments_remove_68458c0f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>>>) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_l_0(mut cp_8: Tstrata_types_TenantState, mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef> { k_strata_kernel_segments_remove_68458c0f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>>) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_l_1(mut cp_6: Tstrata_types_TenantState, mut cp_7: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_f114a8ef { k_strata_kernel_segments_remove_68458c0f_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_4: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_5: Tstrata_types_SegmentId, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef {
return k_strata_kernel_segments_remove_68458c0f_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>>> { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>>>>) };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_0(mut cp_4: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>>> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<Vec<Arc<String>>> { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>>>) };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_1(mut cp_2: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_3: Tstrata_types_TenantSchema, mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>> {
return k_strata_kernel_segments_schema_change_pro_41fe6d64_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_kernel_segments_SegmentWrite { k_strata_kernel_segments_skip_refresh_01351cbc_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite>) };
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_l_0(mut cp_1: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite {
return k_strata_kernel_segments_skip_refresh_01351cbc_u(cp_1, a0);
}

pub fn k_strata_kernel_segments_stamp_cc652fbc(mut a0: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> { k_strata_kernel_segments_stamp_cc652fbc_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>>) };
}

pub fn k_strata_kernel_segments_stamp_cc652fbc_l_0(mut cp_1: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>, mut a0: Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> {
return k_strata_kernel_segments_stamp_cc652fbc_u(cp_1, a0);
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Batch>>| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8> { k_strata_kernel_segments_start_refresh_5da8e833_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8>>) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_l_0(mut cp_4: Tstrata_kernel_segments_Segment, mut a0: Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Option_c96297e8 { k_strata_kernel_segments_start_refresh_5da8e833_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8>) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_l_1(mut cp_2: Tstrata_kernel_segments_Segment, mut cp_3: Arc<Vec<Tstrata_kernel_segments_Batch>>, mut a0: Tstrata_types_Timestamp) -> Tstd_Option_c96297e8 {
return k_strata_kernel_segments_start_refresh_5da8e833_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_segments_suspended_c659b527(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_suspended_c659b527_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
}

pub fn k_strata_kernel_segments_suspended_c659b527_l_0(mut cp_1: Tstrata_types_TenantState, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
return k_strata_kernel_segments_suspended_c659b527_u(cp_1, a0);
}

pub fn k_strata_kernel_segments_targets_99f1badf(mut a0: Tstrata_kernel_segments_ChangePlan) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Segment>>| -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>> { k_strata_kernel_segments_targets_99f1badf_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_0(mut cp_19: Tstrata_kernel_segments_ChangePlan, mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>> {
return { let __c0 = cp_19; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstd_Tuple2_9c80922e>>| -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>> { k_strata_kernel_segments_targets_99f1badf_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_1(mut cp_17: Tstrata_kernel_segments_ChangePlan, mut cp_18: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>> {
return { let __c0 = cp_17; let __c1 = cp_18; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_3aa39e81| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>> { k_strata_kernel_segments_targets_99f1badf_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_2(mut cp_14: Tstrata_kernel_segments_ChangePlan, mut cp_15: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_16: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut a0: Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>> {
return { let __c0 = cp_14; let __c1 = cp_15; let __c2 = cp_16; let __c3 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9> { k_strata_kernel_segments_targets_99f1badf_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_3(mut cp_10: Tstrata_kernel_segments_ChangePlan, mut cp_11: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_12: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut cp_13: Tstd_Map_3aa39e81, mut a0: u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9> {
return { let __c0 = cp_10; let __c1 = cp_11; let __c2 = cp_12; let __c3 = cp_13; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Tuple2_9fae6ad9 { k_strata_kernel_segments_targets_99f1badf_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_4(mut cp_5: Tstrata_kernel_segments_ChangePlan, mut cp_6: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_7: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut cp_8: Tstd_Map_3aa39e81, mut cp_9: u64, mut a0: Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9 {
return k_strata_kernel_segments_targets_99f1badf_u(cp_5, cp_6, cp_7, cp_8, cp_9, a0);
}

pub fn k_strata_kernel_segments_test_predicate_29f63135(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>> { k_strata_kernel_segments_test_predicate_29f63135_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_0(mut cp_19: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>> {
return { let __c0 = cp_19; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>> { k_strata_kernel_segments_test_predicate_29f63135_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_1(mut cp_17: Tstrata_types_State, mut cp_18: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>> {
return { let __c0 = cp_17; let __c1 = cp_18; let __c2 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Reads| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>> { k_strata_kernel_segments_test_predicate_29f63135_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_2(mut cp_14: Tstrata_types_State, mut cp_15: Tstrata_types_Principal, mut cp_16: Tstrata_kernel_segments_Segment, mut a0: Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>> {
return { let __c0 = cp_14; let __c1 = cp_15; let __c2 = cp_16; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c> { k_strata_kernel_segments_test_predicate_29f63135_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_3(mut cp_10: Tstrata_types_State, mut cp_11: Tstrata_types_Principal, mut cp_12: Tstrata_kernel_segments_Segment, mut cp_13: Tstrata_kernel_segments_Reads, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c> {
return { let __c0 = cp_10; let __c1 = cp_11; let __c2 = cp_12; let __c3 = cp_13; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_c7f8ac6c { k_strata_kernel_segments_test_predicate_29f63135_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_4(mut cp_5: Tstrata_types_State, mut cp_6: Tstrata_types_Principal, mut cp_7: Tstrata_kernel_segments_Segment, mut cp_8: Tstrata_kernel_segments_Reads, mut cp_9: Tstrata_types_PrincipalId, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c {
return k_strata_kernel_segments_test_predicate_29f63135_u(cp_5, cp_6, cp_7, cp_8, cp_9, a0);
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>> { k_strata_kernel_settings_copy_dependencies_b1d0a440_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>>>) };
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_l_0(mut cp_4: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstd_Set_d0358b3b| -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> { k_strata_kernel_settings_copy_dependencies_b1d0a440_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>>) };
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_Principal, mut a0: Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> {
return k_strata_kernel_settings_copy_dependencies_b1d0a440_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_settings_may_read_effbd5bd(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_kernel_settings_may_read_effbd5bd_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
}

pub fn k_strata_kernel_settings_may_read_effbd5bd_l_0(mut cp_1: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> u8 {
return k_strata_kernel_settings_may_read_effbd5bd_u(cp_1, a0);
}

pub fn k_strata_kernel_settings_resolve_all_c2a7e261(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<Vec<Tstrata_types_SettingResolution>> { k_strata_kernel_settings_resolve_all_c2a7e261_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>>>) };
}

pub fn k_strata_kernel_settings_resolve_all_c2a7e261_l_0(mut cp_1: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>> {
return k_strata_kernel_settings_resolve_all_c2a7e261_u(cp_1, a0);
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>> { k_strata_kernel_settings_resolve_all_with_edc3588b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>>>) };
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_l_0(mut cp_4: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_86853304| -> Arc<Vec<Tstrata_types_SettingResolution>> { k_strata_kernel_settings_resolve_all_with_edc3588b_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>>) };
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_Principal, mut a0: Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>> {
return k_strata_kernel_settings_resolve_all_with_edc3588b_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800> { k_strata_kernel_settings_resolve_for_ea5a0c0f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800>>) };
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f_l_0(mut cp_4: Tstrata_types_TenantState, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SettingId| -> Tstrata_types_Result_f4719800 { k_strata_kernel_settings_resolve_for_ea5a0c0f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800>) };
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_PrincipalId, mut a0: Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800 {
return k_strata_kernel_settings_resolve_for_ea5a0c0f_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>> { k_strata_kernel_settings_resolve_for_with_10a75151_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>>>) };
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_0(mut cp_8: Tstrata_types_TenantState, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800> { k_strata_kernel_settings_resolve_for_with_10a75151_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>>) };
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_1(mut cp_6: Tstrata_types_TenantState, mut cp_7: Tstrata_types_PrincipalId, mut a0: Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_86853304| -> Tstrata_types_Result_f4719800 { k_strata_kernel_settings_resolve_for_with_10a75151_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>) };
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_4: Tstrata_types_PrincipalId, mut cp_5: Tstrata_types_SettingId, mut a0: Tstd_Map_86853304) -> Tstrata_types_Result_f4719800 {
return k_strata_kernel_settings_resolve_for_with_10a75151_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_kernel_settings_views_for_044f5176(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>> { k_strata_kernel_settings_views_for_044f5176_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>>>) };
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_0(mut cp_4: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_86853304| -> Arc<Vec<Tstrata_kernel_settings_SettingView>> { k_strata_kernel_settings_views_for_044f5176_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>>) };
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_Principal, mut a0: Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>> {
return k_strata_kernel_settings_views_for_044f5176_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_summary_answer_94a35133(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c> { k_strata_kernel_summary_answer_94a35133_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c>>) };
}

pub fn k_strata_kernel_summary_answer_94a35133_l_0(mut cp_4: Tstrata_types_State, mut a0: Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstd_Option_a43afa2c { k_strata_kernel_summary_answer_94a35133_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c>) };
}

pub fn k_strata_kernel_summary_answer_94a35133_l_1(mut cp_2: Tstrata_types_State, mut cp_3: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Tstd_Option_a43afa2c {
return k_strata_kernel_summary_answer_94a35133_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_summary_differences_fdc31a59(mut a0: Tstrata_types_SummaryState) -> Arc<dyn Fn(Tstrata_types_SummaryState) -> Arc<Vec<Arc<String>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryState| -> Arc<Vec<Arc<String>>> { k_strata_kernel_summary_differences_fdc31a59_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryState) -> Arc<Vec<Arc<String>>>>) };
}

pub fn k_strata_kernel_summary_differences_fdc31a59_l_0(mut cp_1: Tstrata_types_SummaryState, mut a0: Tstrata_types_SummaryState) -> Arc<Vec<Arc<String>>> {
return k_strata_kernel_summary_differences_fdc31a59_u(cp_1, a0);
}

pub fn k_strata_kernel_summary_in_audience_17598c2d(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryDecl| -> Arc<dyn Fn(Tstrata_types_Principal) -> u8> { k_strata_kernel_summary_in_audience_17598c2d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8>>) };
}

pub fn k_strata_kernel_summary_in_audience_17598c2d_l_0(mut cp_4: Tstrata_types_TenantState, mut a0: Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_kernel_summary_in_audience_17598c2d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
}

pub fn k_strata_kernel_summary_in_audience_17598c2d_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_SummaryDecl, mut a0: Tstrata_types_Principal) -> u8 {
return k_strata_kernel_summary_in_audience_17598c2d_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_summary_may_see_f194e755(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067> { k_strata_kernel_summary_may_see_f194e755_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067>>) };
}

pub fn k_strata_kernel_summary_may_see_f194e755_l_0(mut cp_4: Tstrata_types_TenantState, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Tstrata_types_Result_6525f067 { k_strata_kernel_summary_may_see_f194e755_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067>) };
}

pub fn k_strata_kernel_summary_may_see_f194e755_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Arc<String>, mut a0: Tstrata_types_Principal) -> Tstrata_types_Result_6525f067 {
return k_strata_kernel_summary_may_see_f194e755_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_summary_merge_group_93fb00f1(mut a0: Tstd_Option_bf1896d2) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Option_bf1896d2> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Tstd_Option_bf1896d2 { k_strata_kernel_summary_merge_group_93fb00f1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Option_bf1896d2>) };
}

pub fn k_strata_kernel_summary_merge_group_93fb00f1_l_0(mut cp_1: Tstd_Option_bf1896d2, mut a0: Tstrata_types_SummaryGroup) -> Tstd_Option_bf1896d2 {
return k_strata_kernel_summary_merge_group_93fb00f1_u(cp_1, a0);
}

pub fn k_strata_kernel_summary_plan_bceb590f(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<String>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<String>>>> { k_strata_kernel_summary_plan_bceb590f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<String>>>>>) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_l_0(mut cp_4: Tstrata_types_State, mut a0: Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<String>>>> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<Vec<Arc<String>>> { k_strata_kernel_summary_plan_bceb590f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<String>>>>) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_l_1(mut cp_2: Tstrata_types_State, mut cp_3: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Arc<Vec<Arc<String>>> {
return k_strata_kernel_summary_plan_bceb590f_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_summary_same_groups_7db59c8d(mut a0: Tstrata_types_SummaryState) -> Arc<dyn Fn(Tstrata_types_SummaryState) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryState| -> u8 { k_strata_kernel_summary_same_groups_7db59c8d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryState) -> u8>) };
}

pub fn k_strata_kernel_summary_same_groups_7db59c8d_l_0(mut cp_1: Tstrata_types_SummaryState, mut a0: Tstrata_types_SummaryState) -> u8 {
return k_strata_kernel_summary_same_groups_7db59c8d_u(cp_1, a0);
}

pub fn k_strata_kernel_summary_schema_change_need_46481072(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e> { k_strata_kernel_summary_schema_change_need_46481072_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>>) };
}

pub fn k_strata_kernel_summary_schema_change_need_46481072_l_0(mut cp_4: Tstrata_types_TenantSchema, mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstd_Set_434a496e| -> Tstd_Set_434a496e { k_strata_kernel_summary_schema_change_need_46481072_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>) };
}

pub fn k_strata_kernel_summary_schema_change_need_46481072_l_1(mut cp_2: Tstrata_types_TenantSchema, mut cp_3: Tstrata_types_TenantSchema, mut a0: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
return k_strata_kernel_summary_schema_change_need_46481072_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_summary_served_key_98acb0bd(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Tstd_Option_ac72a09a> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Tstd_Option_ac72a09a { k_strata_kernel_summary_served_key_98acb0bd_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_kernel_summary_served_key_98acb0bd_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_AggregateRequest) -> Tstd_Option_ac72a09a {
return k_strata_kernel_summary_served_key_98acb0bd_u(cp_1, a0);
}

pub fn k_strata_kernel_transition_needs_dd0853ce(mut a0: Tstd_Option_7beab53f) -> Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Intent| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_transition_needs_dd0853ce_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_transition_needs_dd0853ce_l_0(mut cp_1: Tstd_Option_7beab53f, mut a0: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_transition_needs_dd0853ce_u(cp_1, a0);
}

pub fn k_strata_kernel_transition_refine_needs_69ac52d8(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Intent| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_transition_refine_needs_69ac52d8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_transition_refine_needs_69ac52d8_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_transition_refine_needs_69ac52d8_u(cp_1, a0);
}

pub fn k_strata_kernel_world_World_aggregate_6bc9652f(mut a0: Tstrata_kernel_world_World) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24> { k_strata_kernel_world_World_aggregate_6bc9652f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>>) };
}

pub fn k_strata_kernel_world_World_aggregate_6bc9652f_l_0(mut cp_4: Tstrata_kernel_world_World, mut a0: Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_3a3c1d24 { k_strata_kernel_world_World_aggregate_6bc9652f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>) };
}

pub fn k_strata_kernel_world_World_aggregate_6bc9652f_l_1(mut cp_2: Tstrata_kernel_world_World, mut cp_3: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
return k_strata_kernel_world_World_aggregate_6bc9652f_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_world_World_search_aef1885a(mut a0: Tstrata_kernel_world_World) -> Arc<dyn Fn(Tstrata_kernel_search_SearchRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_cafd5406>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_search_SearchRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_cafd5406> { k_strata_kernel_world_World_search_aef1885a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_search_SearchRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_cafd5406>>) };
}

pub fn k_strata_kernel_world_World_search_aef1885a_l_0(mut cp_4: Tstrata_kernel_world_World, mut a0: Tstrata_kernel_search_SearchRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_cafd5406> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_cafd5406 { k_strata_kernel_world_World_search_aef1885a_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_cafd5406>) };
}

pub fn k_strata_kernel_world_World_search_aef1885a_l_1(mut cp_2: Tstrata_kernel_world_World, mut cp_3: Tstrata_kernel_search_SearchRequest, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_cafd5406 {
return k_strata_kernel_world_World_search_aef1885a_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_world_World_tenant_hash_a419df17(mut a0: Tstrata_kernel_world_World) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<String>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<String> { k_strata_kernel_world_World_tenant_hash_a419df17_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<String>>) };
}

pub fn k_strata_kernel_world_World_tenant_hash_a419df17_l_0(mut cp_1: Tstrata_kernel_world_World, mut a0: Tstrata_types_TenantId) -> Arc<String> {
return k_strata_kernel_world_World_tenant_hash_a419df17_u(cp_1, a0);
}

