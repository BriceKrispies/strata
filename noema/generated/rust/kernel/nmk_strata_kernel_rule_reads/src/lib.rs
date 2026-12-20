#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char::*;
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_int::*;
use nmk_std_set::*;
use nmk_std_str_cyc_1::*;
use nmk_std_str_cyc_2::*;
use nmk_std_str_cyc_3::*;
use nmk_std_str_cyc_4::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_canon_cyc::*;
use nmk_strata_kernel_debug_cyc::*;
use nmk_strata_kernel_expr_cyc::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_ledger_chain::*;
use nmk_strata_kernel_ledger_cyc::*;
use nmk_strata_kernel_ledger_policy::*;
use nmk_strata_kernel_limits::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_schema::*;
use nmk_strata_kernel_scoped::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;

pub fn k_strata_kernel_rule_reads_balance_account_3000616e_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_Principal, mut a2: Arc<str>, mut a3: Arc<str>) -> Tstd_Option_bf4275f8 {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: u32 = 0u32;
let mut t_9: u8 = 0u8;
let mut t_21: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_22: u8 = 0u8;
let mut r_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
let mut t_25: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_26: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_27: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut r_28: Tstd_Option_bf4275f8 = Tstd_Option_bf4275f8::__nm_zero();
let mut r_29: Tstd_Option_bf4275f8 = Tstd_Option_bf4275f8::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_29 = Tstd_Option_bf4275f8 { v: Arc::new(__nm_Tstd_Option_bf4275f8::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_29 = Tstd_Option_bf4275f8 { v: Arc::new(__nm_Tstd_Option_bf4275f8::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0.clone();
t_1 = __nm_bofu(((__nm_sblen(&*(a2.clone()))) as u128));
t_2 = Big::S(64i64);
t_3 = __nm_ble(t_1, t_2);
if (t_3) != 0 {
t_4 = Big::S(0i64);
t_5 = k_std_str_char_len_96e96389(a2.clone());
t_6 = __nm_blt(t_4, t_5);
if (t_6) != 0 {
t_7 = Big::S(0i64);
t_8 = k_std_str_char_at_1cb2f1fd_u(a2.clone(), t_7);
t_9 = k_std_char_is_ascii_lower_bf9a6c9e(t_8);
if (t_9) != 0 {
t_21 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_rule_reads_balance_account_3000616e_u_l_10(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_22 = k_std_str_all_chars_2cab6ee1_u(a2.clone(), t_21);
} else {
r_22 = 0u8;
}
r_23 = r_22;
} else {
r_23 = 0u8;
}
r_24 = r_23;
} else {
r_24 = 0u8;
}
if (r_24) != 0 {
t_25 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(v_0)) };
t_26 = Tstrata_types_LedgerUnit { f_0: a2 };
t_27 = k_strata_kernel_ledger_account_id_baae09fe_u(a0, t_25, t_26, a3);
r_28 = Tstd_Option_bf4275f8 { v: Arc::new(__nm_Tstd_Option_bf4275f8::C1(t_27)) };
} else {
r_28 = Tstd_Option_bf4275f8 { v: Arc::new(__nm_Tstd_Option_bf4275f8::C0) };
}
r_29 = r_28;
}
_ => {
__nm_trap();
}
}
}
return r_29;
}

pub fn k_strata_kernel_rule_reads_balance_account_3000616e_u_l_10(mut a0: u32) -> u8 {
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
t_11 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_11) != 0 {
r_20 = 1u8;
} else {
t_12 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_12) != 0 {
r_19 = 1u8;
} else {
t_13 = k_std_char_code_b1b749bb(a0);
t_14 = Big::S(95i64);
t_15 = __nm_beq(t_13, t_14);
if (t_15) != 0 {
r_18 = 1u8;
} else {
t_16 = k_std_char_code_b1b749bb(a0);
t_17 = Big::S(45i64);
r_18 = __nm_beq(t_16, t_17);
}
r_19 = r_18;
}
r_20 = r_19;
}
return r_20;
}

pub fn k_strata_kernel_rule_reads_balance_need_861697d4(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Option_d7d56b19>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Option_d7d56b19>> { k_strata_kernel_rule_reads_balance_need_861697d4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Option_d7d56b19>>>) };
}

pub fn k_strata_kernel_rule_reads_balance_need_861697d4_l_0(mut cp_13: Tstrata_types_TenantId, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Option_d7d56b19>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Option_d7d56b19> { k_strata_kernel_rule_reads_balance_need_861697d4_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Option_d7d56b19>>) };
}

pub fn k_strata_kernel_rule_reads_balance_need_861697d4_l_1(mut cp_11: Tstrata_types_TenantId, mut cp_12: Tstrata_types_Principal, mut a0: Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Option_d7d56b19> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstd_Option_d7d56b19 { k_strata_kernel_rule_reads_balance_need_861697d4_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstd_Option_d7d56b19>) };
}

pub fn k_strata_kernel_rule_reads_balance_need_861697d4_l_2(mut cp_3: Tstrata_types_TenantId, mut cp_4: Tstrata_types_Principal, mut cp_5: Arc<str>, mut a0: Arc<str>) -> Tstd_Option_d7d56b19 {
let mut t_6: Tstd_Option_bf4275f8 = Tstd_Option_bf4275f8::__nm_zero();
let mut v_7: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_8: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_9: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_10: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_6 = k_strata_kernel_rule_reads_balance_account_3000616e_u(cp_3, cp_4, cp_5, a0);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_bf4275f8::C0 => {
r_10 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstd_Option_bf4275f8::C1(__f0) => {
v_7 = __f0.clone();
t_8 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(v_7)) };
t_9 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_8)) };
r_10 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(t_9)) };
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

pub fn k_strata_kernel_rule_reads_balance_need_861697d4_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_Principal, mut a2: Arc<str>, mut a3: Arc<str>) -> Tstd_Option_d7d56b19 {
let mut t_0: Tstd_Option_bf4275f8 = Tstd_Option_bf4275f8::__nm_zero();
let mut v_1: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_2: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_3: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_4: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_0 = k_strata_kernel_rule_reads_balance_account_3000616e_u(a0, a1, a2, a3);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_bf4275f8::C0 => {
r_4 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstd_Option_bf4275f8::C1(__f0) => {
v_1 = __f0.clone();
t_2 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(v_1)) };
t_3 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_2)) };
r_4 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(t_3)) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

