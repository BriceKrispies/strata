#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc::*;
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
use nmk_strata_kernel_agents_cyc_8::*;
use nmk_strata_kernel_append_only::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_blocks::*;
use nmk_strata_kernel_canon::*;
use nmk_strata_kernel_capabilities::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_declared_types::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_json_de::*;
use nmk_strata_kernel_json_decodes::*;
use nmk_strata_kernel_json_str::*;
use nmk_strata_kernel_json_types_1::*;
use nmk_strata_kernel_ledger_chain::*;
use nmk_strata_kernel_limits::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_query_plan::*;
use nmk_strata_kernel_search::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_templates::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_rule_reads_balance_1bf90f2c(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bfc7cff4>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bfc7cff4>> { k_strata_kernel_rule_reads_balance_1bf90f2c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bfc7cff4>>>) };
}

fn k_strata_kernel_rule_reads_balance_1bf90f2c_k52ce9a37__nm_init() -> Arc<String> {
return Arc::new(String::from("the tenant declares no ledger unit "));
}

pub fn k_strata_kernel_rule_reads_balance_1bf90f2c_k52ce9a37() -> Arc<String> { __nm_konst(16885453445331433011u64, "k_strata_kernel_rule_reads_balance_1bf90f2c_k52ce9a37", k_strata_kernel_rule_reads_balance_1bf90f2c_k52ce9a37__nm_init) }

fn k_strata_kernel_rule_reads_balance_1bf90f2c_ka955a88e__nm_init() -> Tstrata_types_Result_bfc7cff4 {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C0(t_0)) };
}

pub fn k_strata_kernel_rule_reads_balance_1bf90f2c_ka955a88e() -> Tstrata_types_Result_bfc7cff4 { __nm_konst(1735617189871154782u64, "k_strata_kernel_rule_reads_balance_1bf90f2c_ka955a88e", k_strata_kernel_rule_reads_balance_1bf90f2c_ka955a88e__nm_init) }

fn k_strata_kernel_rule_reads_balance_1bf90f2c_kcda816f2__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_rule_reads_balance_1bf90f2c_kcda816f2() -> Tstrata_types_ErrorKind { __nm_konst(824232471364062584u64, "k_strata_kernel_rule_reads_balance_1bf90f2c_kcda816f2", k_strata_kernel_rule_reads_balance_1bf90f2c_kcda816f2__nm_init) }

pub fn k_strata_kernel_rule_reads_balance_1bf90f2c_l_0(mut cp_63: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bfc7cff4>> {
return { let __c0 = cp_63; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bfc7cff4> { k_strata_kernel_rule_reads_balance_1bf90f2c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bfc7cff4>>) };
}

pub fn k_strata_kernel_rule_reads_balance_1bf90f2c_l_1(mut cp_61: Tstrata_kernel_rules_Lookup, mut cp_62: Tstrata_types_Principal, mut a0: Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bfc7cff4> {
return { let __c0 = cp_61; let __c1 = a0; let __c2 = cp_62; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bfc7cff4 { k_strata_kernel_rule_reads_balance_1bf90f2c_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bfc7cff4>) };
}

pub fn k_strata_kernel_rule_reads_balance_1bf90f2c_l_14(mut a0: u32) -> u8 {
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut r_22: u8 = 0u8;
let mut r_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
t_15 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_15) != 0 {
r_24 = 1u8;
} else {
t_16 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_16) != 0 {
r_23 = 1u8;
} else {
t_17 = k_std_char_code_b1b749bb(a0);
t_18 = Big::S(95i64);
t_19 = __nm_beq(t_17, t_18);
if (t_19) != 0 {
r_22 = 1u8;
} else {
t_20 = k_std_char_code_b1b749bb(a0);
t_21 = Big::S(45i64);
r_22 = __nm_beq(t_20, t_21);
}
r_23 = r_22;
}
r_24 = r_23;
}
return r_24;
}

pub fn k_strata_kernel_rule_reads_balance_1bf90f2c_l_2(mut cp_3: Tstrata_kernel_rules_Lookup, mut cp_4: Arc<String>, mut cp_36: Tstrata_types_Principal, mut a0: Arc<String>) -> Tstrata_types_Result_bfc7cff4 {
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: u32 = 0u32;
let mut t_13: u8 = 0u8;
let mut t_25: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_26: u8 = 0u8;
let mut r_27: u8 = 0u8;
let mut r_28: u8 = 0u8;
let mut t_29: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_30: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_31: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_32: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut r_33: u8 = 0u8;
let mut r_34: u8 = 0u8;
let mut t_35: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_37: Tstd_Option_bf4275f8 = Tstd_Option_bf4275f8::__nm_zero();
let mut v_38: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_39: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_40: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_41: u8 = 0u8;
let mut t_42: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_43: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_44: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_47: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_48: i64 = 0i64;
let mut r_49: i64 = 0i64;
let mut t_50: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_51: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_52: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_54: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
let mut r_55: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
let mut t_56: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_60: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
t_5 = __nm_bofu(((__nm_sblen(&*{cp_4.clone()})) as u128));
t_6 = Big::S(64i64);
t_7 = __nm_ble(t_5, t_6);
if (t_7) != 0 {
t_8 = Big::S(0i64);
t_9 = k_std_str_char_len_96e96389(cp_4.clone());
t_10 = __nm_blt(t_8, t_9);
if (t_10) != 0 {
t_11 = Big::S(0i64);
t_12 = k_std_str_char_at_1cb2f1fd_u(cp_4.clone(), t_11);
t_13 = k_std_char_is_ascii_lower_bf9a6c9e(t_12);
if (t_13) != 0 {
t_25 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_rule_reads_balance_1bf90f2c_l_14(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_26 = k_std_str_all_chars_2cab6ee1_u(cp_4.clone(), t_25);
} else {
r_26 = 0u8;
}
r_27 = r_26;
} else {
r_27 = 0u8;
}
r_28 = r_27;
} else {
r_28 = 0u8;
}
if (r_28) != 0 {
t_29 = cp_3.f_0.f_5.clone();
{ let __nm_s = t_29.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_33 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_30 = __f0;
t_31 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_32 = Tstrata_types_LedgerUnit { f_0: cp_4.clone() };
r_33 = k_std_map_has_cccebae6_u(t_31, v_30.f_0, t_32);
}
_ => {
__nm_trap();
}
}
}
r_34 = r_33;
} else {
r_34 = 0u8;
}
if (r_34) != 0 {
t_35 = cp_3.f_0.f_0.clone();
t_37 = k_strata_kernel_rule_reads_balance_account_3000616e_u(t_35, cp_36, cp_4, a0);
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bf4275f8::C0 => {
r_55 = k_strata_kernel_rule_reads_balance_1bf90f2c_ka955a88e();
}
__nm_Tstd_Option_bf4275f8::C1(__f0) => {
v_38 = __f0;
t_39 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(v_38.clone())) };
t_40 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_39)) };
t_41 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(cp_3.f_1, t_40);
if (t_41) != 0 {
t_42 = cp_3.f_0.f_9;
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7f437f1b::C0 => {
r_49 = (0u64 as i64);
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_43 = __f0;
t_44 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_45 = k_strata_kernel_ledger_account_key_30bdee25(v_38);
t_46 = k_std_map_get_e55d82a7_u(t_44, v_43.f_0, t_45);
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_48 = (0u64 as i64);
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_47 = __f0;
r_48 = v_47.f_4.f_0;
}
_ => {
__nm_trap();
}
}
}
r_49 = r_48;
}
_ => {
__nm_trap();
}
}
}
t_50 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_49)) };
r_54 = Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C0(t_50)) };
} else {
t_51 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(v_38)) };
t_52 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_51)) };
t_53 = k_strata_kernel_rules_insufficient_f1fa08ec(t_52);
r_54 = Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C1(t_53)) };
}
r_55 = r_54;
}
_ => {
__nm_trap();
}
}
}
r_60 = r_55;
} else {
t_56 = k_strata_kernel_rule_reads_balance_1bf90f2c_kcda816f2();
t_57 = k_strata_kernel_rule_reads_balance_1bf90f2c_k52ce9a37();
t_58 = __nm_cat(t_57, &*{cp_4});
t_59 = k_strata_kernel_intent_DomainError_new_996df661_u(t_56, t_58);
r_60 = Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C1(t_59)) };
}
return r_60;
}

pub fn k_strata_kernel_rule_reads_balance_1bf90f2c_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstrata_types_Result_bfc7cff4 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: u32 = 0u32;
let mut t_8: u8 = 0u8;
let mut t_20: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
let mut r_23: u8 = 0u8;
let mut t_24: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_25: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_27: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut r_28: u8 = 0u8;
let mut r_29: u8 = 0u8;
let mut t_30: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_31: Tstd_Option_bf4275f8 = Tstd_Option_bf4275f8::__nm_zero();
let mut v_32: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_33: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_34: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_35: u8 = 0u8;
let mut t_36: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_37: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_41: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_42: i64 = 0i64;
let mut r_43: i64 = 0i64;
let mut t_44: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_45: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_46: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_47: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_48: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
let mut r_49: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
let mut t_50: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_54: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
t_0 = __nm_bofu(((__nm_sblen(&*{a2.clone()})) as u128));
t_1 = Big::S(64i64);
t_2 = __nm_ble(t_0, t_1);
if (t_2) != 0 {
t_3 = Big::S(0i64);
t_4 = k_std_str_char_len_96e96389(a2.clone());
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
t_6 = Big::S(0i64);
t_7 = k_std_str_char_at_1cb2f1fd_u(a2.clone(), t_6);
t_8 = k_std_char_is_ascii_lower_bf9a6c9e(t_7);
if (t_8) != 0 {
t_20 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_rule_reads_balance_1bf90f2c_u_l_9(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_21 = k_std_str_all_chars_2cab6ee1_u(a2.clone(), t_20);
} else {
r_21 = 0u8;
}
r_22 = r_21;
} else {
r_22 = 0u8;
}
r_23 = r_22;
} else {
r_23 = 0u8;
}
if (r_23) != 0 {
t_24 = a0.f_0.f_5.clone();
{ let __nm_s = t_24.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_28 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_25 = __f0;
t_26 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_27 = Tstrata_types_LedgerUnit { f_0: a2.clone() };
r_28 = k_std_map_has_cccebae6_u(t_26, v_25.f_0, t_27);
}
_ => {
__nm_trap();
}
}
}
r_29 = r_28;
} else {
r_29 = 0u8;
}
if (r_29) != 0 {
t_30 = a0.f_0.f_0.clone();
t_31 = k_strata_kernel_rule_reads_balance_account_3000616e_u(t_30, a1, a2, a3);
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bf4275f8::C0 => {
r_49 = k_strata_kernel_rule_reads_balance_1bf90f2c_u_ka063bf01();
}
__nm_Tstd_Option_bf4275f8::C1(__f0) => {
v_32 = __f0;
t_33 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(v_32.clone())) };
t_34 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_33)) };
t_35 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1, t_34);
if (t_35) != 0 {
t_36 = a0.f_0.f_9;
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7f437f1b::C0 => {
r_43 = (0u64 as i64);
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_37 = __f0;
t_38 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_39 = k_strata_kernel_ledger_account_key_30bdee25(v_32);
t_40 = k_std_map_get_e55d82a7_u(t_38, v_37.f_0, t_39);
{ let __nm_s = t_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_42 = (0u64 as i64);
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_41 = __f0;
r_42 = v_41.f_4.f_0;
}
_ => {
__nm_trap();
}
}
}
r_43 = r_42;
}
_ => {
__nm_trap();
}
}
}
t_44 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_43)) };
r_48 = Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C0(t_44)) };
} else {
t_45 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(v_32)) };
t_46 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_45)) };
t_47 = k_strata_kernel_rules_insufficient_f1fa08ec(t_46);
r_48 = Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C1(t_47)) };
}
r_49 = r_48;
}
_ => {
__nm_trap();
}
}
}
r_54 = r_49;
} else {
t_50 = k_strata_kernel_rule_reads_balance_1bf90f2c_u_k2a5b73db();
t_51 = k_strata_kernel_rule_reads_balance_1bf90f2c_u_k6f25ba06();
t_52 = __nm_cat(t_51, &*{a2});
t_53 = k_strata_kernel_intent_DomainError_new_996df661_u(t_50, t_52);
r_54 = Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C1(t_53)) };
}
return r_54;
}

fn k_strata_kernel_rule_reads_balance_1bf90f2c_u_k2a5b73db__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_rule_reads_balance_1bf90f2c_u_k2a5b73db() -> Tstrata_types_ErrorKind { __nm_konst(11457714225403371610u64, "k_strata_kernel_rule_reads_balance_1bf90f2c_u_k2a5b73db", k_strata_kernel_rule_reads_balance_1bf90f2c_u_k2a5b73db__nm_init) }

fn k_strata_kernel_rule_reads_balance_1bf90f2c_u_k6f25ba06__nm_init() -> Arc<String> {
return Arc::new(String::from("the tenant declares no ledger unit "));
}

pub fn k_strata_kernel_rule_reads_balance_1bf90f2c_u_k6f25ba06() -> Arc<String> { __nm_konst(13619349670584073961u64, "k_strata_kernel_rule_reads_balance_1bf90f2c_u_k6f25ba06", k_strata_kernel_rule_reads_balance_1bf90f2c_u_k6f25ba06__nm_init) }

fn k_strata_kernel_rule_reads_balance_1bf90f2c_u_ka063bf01__nm_init() -> Tstrata_types_Result_bfc7cff4 {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C0(t_0)) };
}

pub fn k_strata_kernel_rule_reads_balance_1bf90f2c_u_ka063bf01() -> Tstrata_types_Result_bfc7cff4 { __nm_konst(582092089139408208u64, "k_strata_kernel_rule_reads_balance_1bf90f2c_u_ka063bf01", k_strata_kernel_rule_reads_balance_1bf90f2c_u_ka063bf01__nm_init) }

pub fn k_strata_kernel_rule_reads_balance_1bf90f2c_u_l_9(mut a0: u32) -> u8 {
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
t_10 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_10) != 0 {
r_19 = 1u8;
} else {
t_11 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_11) != 0 {
r_18 = 1u8;
} else {
t_12 = k_std_char_code_b1b749bb(a0);
t_13 = Big::S(95i64);
t_14 = __nm_beq(t_12, t_13);
if (t_14) != 0 {
r_17 = 1u8;
} else {
t_15 = k_std_char_code_b1b749bb(a0);
t_16 = Big::S(45i64);
r_17 = __nm_beq(t_15, t_16);
}
r_18 = r_17;
}
r_19 = r_18;
}
return r_19;
}

pub fn k_strata_kernel_rule_reads_balance_account_3000616e(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_bf4275f8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_bf4275f8>> { k_strata_kernel_rule_reads_balance_account_3000616e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_bf4275f8>>>) };
}

fn k_strata_kernel_rule_reads_balance_account_3000616e_k09cd27f3__nm_init() -> Tstd_Option_bf4275f8 {
return Tstd_Option_bf4275f8 { v: Arc::new(__nm_Tstd_Option_bf4275f8::C0) };
}

pub fn k_strata_kernel_rule_reads_balance_account_3000616e_k09cd27f3() -> Tstd_Option_bf4275f8 { __nm_konst(12991747290285286826u64, "k_strata_kernel_rule_reads_balance_account_3000616e_k09cd27f3", k_strata_kernel_rule_reads_balance_account_3000616e_k09cd27f3__nm_init) }

pub fn k_strata_kernel_rule_reads_balance_account_3000616e_l_0(mut cp_38: Tstrata_types_TenantId, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_bf4275f8>> {
return { let __c0 = a0; let __c1 = cp_38; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_bf4275f8> { k_strata_kernel_rule_reads_balance_account_3000616e_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_bf4275f8>>) };
}

pub fn k_strata_kernel_rule_reads_balance_account_3000616e_l_1(mut cp_36: Tstrata_types_Principal, mut cp_37: Tstrata_types_TenantId, mut a0: Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_bf4275f8> {
return { let __c0 = cp_36; let __c1 = a0; let __c2 = cp_37; (Arc::new(move |_a0: Arc<String>| -> Tstd_Option_bf4275f8 { k_strata_kernel_rule_reads_balance_account_3000616e_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Option_bf4275f8>) };
}

pub fn k_strata_kernel_rule_reads_balance_account_3000616e_l_15(mut a0: u32) -> u8 {
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut r_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
let mut r_25: u8 = 0u8;
t_16 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_16) != 0 {
r_25 = 1u8;
} else {
t_17 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_17) != 0 {
r_24 = 1u8;
} else {
t_18 = k_std_char_code_b1b749bb(a0);
t_19 = Big::S(95i64);
t_20 = __nm_beq(t_18, t_19);
if (t_20) != 0 {
r_23 = 1u8;
} else {
t_21 = k_std_char_code_b1b749bb(a0);
t_22 = Big::S(45i64);
r_23 = __nm_beq(t_21, t_22);
}
r_24 = r_23;
}
r_25 = r_24;
}
return r_25;
}

pub fn k_strata_kernel_rule_reads_balance_account_3000616e_l_2(mut cp_3: Tstrata_types_Principal, mut cp_5: Arc<String>, mut cp_30: Tstrata_types_TenantId, mut a0: Arc<String>) -> Tstd_Option_bf4275f8 {
let mut v_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: u32 = 0u32;
let mut t_14: u8 = 0u8;
let mut t_26: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_27: u8 = 0u8;
let mut r_28: u8 = 0u8;
let mut r_29: u8 = 0u8;
let mut t_31: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_32: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_33: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut r_34: Tstd_Option_bf4275f8 = Tstd_Option_bf4275f8::__nm_zero();
let mut r_35: Tstd_Option_bf4275f8 = Tstd_Option_bf4275f8::__nm_zero();
{ let __nm_s = cp_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_35 = k_strata_kernel_rule_reads_balance_account_3000616e_k09cd27f3();
}
__nm_Tstrata_types_Principal::C1 => {
r_35 = k_strata_kernel_rule_reads_balance_account_3000616e_k09cd27f3();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_4 = __f0;
t_6 = __nm_bofu(((__nm_sblen(&*{cp_5.clone()})) as u128));
t_7 = Big::S(64i64);
t_8 = __nm_ble(t_6, t_7);
if (t_8) != 0 {
t_9 = Big::S(0i64);
t_10 = k_std_str_char_len_96e96389(cp_5.clone());
t_11 = __nm_blt(t_9, t_10);
if (t_11) != 0 {
t_12 = Big::S(0i64);
t_13 = k_std_str_char_at_1cb2f1fd_u(cp_5.clone(), t_12);
t_14 = k_std_char_is_ascii_lower_bf9a6c9e(t_13);
if (t_14) != 0 {
t_26 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_rule_reads_balance_account_3000616e_l_15(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_27 = k_std_str_all_chars_2cab6ee1_u(cp_5.clone(), t_26);
} else {
r_27 = 0u8;
}
r_28 = r_27;
} else {
r_28 = 0u8;
}
r_29 = r_28;
} else {
r_29 = 0u8;
}
if (r_29) != 0 {
t_31 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(v_4)) };
t_32 = Tstrata_types_LedgerUnit { f_0: cp_5 };
t_33 = k_strata_kernel_ledger_account_id_baae09fe_u(cp_30, t_31, t_32, a0);
r_34 = Tstd_Option_bf4275f8 { v: Arc::new(__nm_Tstd_Option_bf4275f8::C1(t_33)) };
} else {
r_34 = k_strata_kernel_rule_reads_balance_account_3000616e_k09cd27f3();
}
r_35 = r_34;
}
_ => {
__nm_trap();
}
}
}
return r_35;
}

pub fn k_strata_kernel_rule_reads_balance_account_3000616e_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_Principal, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstd_Option_bf4275f8 {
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_29 = k_strata_kernel_rule_reads_balance_account_3000616e_u_kb12d37fa();
}
__nm_Tstrata_types_Principal::C1 => {
r_29 = k_strata_kernel_rule_reads_balance_account_3000616e_u_kb12d37fa();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0;
t_1 = __nm_bofu(((__nm_sblen(&*{a2.clone()})) as u128));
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
r_28 = k_strata_kernel_rule_reads_balance_account_3000616e_u_kb12d37fa();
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

fn k_strata_kernel_rule_reads_balance_account_3000616e_u_kb12d37fa__nm_init() -> Tstd_Option_bf4275f8 {
return Tstd_Option_bf4275f8 { v: Arc::new(__nm_Tstd_Option_bf4275f8::C0) };
}

pub fn k_strata_kernel_rule_reads_balance_account_3000616e_u_kb12d37fa() -> Tstd_Option_bf4275f8 { __nm_konst(4518350836744977255u64, "k_strata_kernel_rule_reads_balance_account_3000616e_u_kb12d37fa", k_strata_kernel_rule_reads_balance_account_3000616e_u_kb12d37fa__nm_init) }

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

pub fn k_strata_kernel_rule_reads_balance_need_861697d4(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_d7d56b19>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_d7d56b19>> { k_strata_kernel_rule_reads_balance_need_861697d4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_d7d56b19>>>) };
}

fn k_strata_kernel_rule_reads_balance_need_861697d4_kfa339872__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_rule_reads_balance_need_861697d4_kfa339872() -> Tstd_Option_d7d56b19 { __nm_konst(16443860397731525243u64, "k_strata_kernel_rule_reads_balance_need_861697d4_kfa339872", k_strata_kernel_rule_reads_balance_need_861697d4_kfa339872__nm_init) }

pub fn k_strata_kernel_rule_reads_balance_need_861697d4_l_0(mut cp_13: Tstrata_types_TenantId, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_d7d56b19>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_d7d56b19> { k_strata_kernel_rule_reads_balance_need_861697d4_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_d7d56b19>>) };
}

pub fn k_strata_kernel_rule_reads_balance_need_861697d4_l_1(mut cp_11: Tstrata_types_TenantId, mut cp_12: Tstrata_types_Principal, mut a0: Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_d7d56b19> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Option_d7d56b19 { k_strata_kernel_rule_reads_balance_need_861697d4_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Option_d7d56b19>) };
}

pub fn k_strata_kernel_rule_reads_balance_need_861697d4_l_2(mut cp_3: Tstrata_types_TenantId, mut cp_4: Tstrata_types_Principal, mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstd_Option_d7d56b19 {
let mut t_6: Tstd_Option_bf4275f8 = Tstd_Option_bf4275f8::__nm_zero();
let mut v_7: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_8: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_9: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_10: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_6 = k_strata_kernel_rule_reads_balance_account_3000616e_u(cp_3, cp_4, cp_5, a0);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bf4275f8::C0 => {
r_10 = k_strata_kernel_rule_reads_balance_need_861697d4_kfa339872();
}
__nm_Tstd_Option_bf4275f8::C1(__f0) => {
v_7 = __f0;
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

pub fn k_strata_kernel_rule_reads_balance_need_861697d4_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_Principal, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstd_Option_d7d56b19 {
let mut t_0: Tstd_Option_bf4275f8 = Tstd_Option_bf4275f8::__nm_zero();
let mut v_1: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_2: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_3: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_4: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_0 = k_strata_kernel_rule_reads_balance_account_3000616e_u(a0, a1, a2, a3);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bf4275f8::C0 => {
r_4 = k_strata_kernel_rule_reads_balance_need_861697d4_u_k7efe77cc();
}
__nm_Tstd_Option_bf4275f8::C1(__f0) => {
v_1 = __f0;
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

fn k_strata_kernel_rule_reads_balance_need_861697d4_u_k7efe77cc__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_rule_reads_balance_need_861697d4_u_k7efe77cc() -> Tstd_Option_d7d56b19 { __nm_konst(13241320785821667655u64, "k_strata_kernel_rule_reads_balance_need_861697d4_u_k7efe77cc", k_strata_kernel_rule_reads_balance_need_861697d4_u_k7efe77cc__nm_init) }

pub fn k_strata_kernel_rule_reads_setting_a002ea08(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bfc7cff4>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bfc7cff4> { k_strata_kernel_rule_reads_setting_a002ea08_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bfc7cff4>>) };
}

fn k_strata_kernel_rule_reads_setting_a002ea08_k0a822194__nm_init() -> Arc<String> {
return Arc::new(String::from("no setting "));
}

pub fn k_strata_kernel_rule_reads_setting_a002ea08_k0a822194() -> Arc<String> { __nm_konst(3765674087280271980u64, "k_strata_kernel_rule_reads_setting_a002ea08_k0a822194", k_strata_kernel_rule_reads_setting_a002ea08_k0a822194__nm_init) }

fn k_strata_kernel_rule_reads_setting_a002ea08_k2cdad2c6__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_rule_reads_setting_a002ea08_k2cdad2c6() -> Tstrata_types_ErrorKind { __nm_konst(9863215705501106357u64, "k_strata_kernel_rule_reads_setting_a002ea08_k2cdad2c6", k_strata_kernel_rule_reads_setting_a002ea08_k2cdad2c6__nm_init) }

pub fn k_strata_kernel_rule_reads_setting_a002ea08_l_0(mut cp_34: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bfc7cff4> {
return { let __c0 = cp_34; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bfc7cff4 { k_strata_kernel_rule_reads_setting_a002ea08_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bfc7cff4>) };
}

pub fn k_strata_kernel_rule_reads_setting_a002ea08_l_1(mut cp_2: Tstrata_kernel_rules_Lookup, mut cp_23: Tstrata_types_Principal, mut a0: Arc<String>) -> Tstrata_types_Result_bfc7cff4 {
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: u32 = 0u32;
let mut t_11: u8 = 0u8;
let mut t_19: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
let mut t_24: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_25: Tstrata_types_Result_f4719800 = Tstrata_types_Result_f4719800::__nm_zero();
let mut v_26: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut v_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_28: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
let mut t_29: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_33: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
t_3 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_4 = Big::S(64i64);
t_5 = __nm_ble(t_3, t_4);
if (t_5) != 0 {
t_6 = Big::S(0i64);
t_7 = k_std_str_char_len_96e96389(a0.clone());
t_8 = __nm_blt(t_6, t_7);
if (t_8) != 0 {
t_9 = Big::S(0i64);
t_10 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_9);
t_11 = k_std_char_is_ascii_lower_bf9a6c9e(t_10);
if (t_11) != 0 {
t_19 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_rule_reads_setting_a002ea08_l_12(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_20 = k_std_str_all_chars_2cab6ee1_u(a0.clone(), t_19);
} else {
r_20 = 0u8;
}
r_21 = r_20;
} else {
r_21 = 0u8;
}
r_22 = r_21;
} else {
r_22 = 0u8;
}
if (r_22) != 0 {
t_24 = Tstrata_types_SettingId { f_0: a0 };
t_25 = k_strata_kernel_settings_resolve_93b8e592_u(cp_2.f_0, cp_23, t_24);
{ let __nm_s = t_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f4719800::C0(__f0) => {
v_26 = __f0;
r_28 = Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C0(v_26.f_1)) };
}
__nm_Tstrata_types_Result_f4719800::C1(__f0) => {
v_27 = __f0;
r_28 = Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
r_33 = r_28;
} else {
t_29 = k_strata_kernel_rule_reads_setting_a002ea08_k2cdad2c6();
t_30 = k_strata_kernel_rule_reads_setting_a002ea08_k0a822194();
t_31 = __nm_cat(t_30, &*{a0});
t_32 = k_strata_kernel_intent_DomainError_new_996df661_u(t_29, t_31);
r_33 = Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C1(t_32)) };
}
return r_33;
}

pub fn k_strata_kernel_rule_reads_setting_a002ea08_l_12(mut a0: u32) -> u8 {
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
t_13 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_13) != 0 {
r_18 = 1u8;
} else {
t_14 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_14) != 0 {
r_17 = 1u8;
} else {
t_15 = k_std_char_code_b1b749bb(a0);
t_16 = Big::S(95i64);
r_17 = __nm_beq(t_15, t_16);
}
r_18 = r_17;
}
return r_18;
}

pub fn k_strata_kernel_rule_reads_setting_a002ea08_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Arc<String>) -> Tstrata_types_Result_bfc7cff4 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: u32 = 0u32;
let mut t_8: u8 = 0u8;
let mut t_16: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
let mut t_20: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_21: Tstrata_types_Result_f4719800 = Tstrata_types_Result_f4719800::__nm_zero();
let mut v_22: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut v_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_24: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
let mut t_25: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_29: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
t_0 = __nm_bofu(((__nm_sblen(&*{a2.clone()})) as u128));
t_1 = Big::S(64i64);
t_2 = __nm_ble(t_0, t_1);
if (t_2) != 0 {
t_3 = Big::S(0i64);
t_4 = k_std_str_char_len_96e96389(a2.clone());
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
t_6 = Big::S(0i64);
t_7 = k_std_str_char_at_1cb2f1fd_u(a2.clone(), t_6);
t_8 = k_std_char_is_ascii_lower_bf9a6c9e(t_7);
if (t_8) != 0 {
t_16 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_rule_reads_setting_a002ea08_u_l_9(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_17 = k_std_str_all_chars_2cab6ee1_u(a2.clone(), t_16);
} else {
r_17 = 0u8;
}
r_18 = r_17;
} else {
r_18 = 0u8;
}
r_19 = r_18;
} else {
r_19 = 0u8;
}
if (r_19) != 0 {
t_20 = Tstrata_types_SettingId { f_0: a2 };
t_21 = k_strata_kernel_settings_resolve_93b8e592_u(a0.f_0, a1, t_20);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f4719800::C0(__f0) => {
v_22 = __f0;
r_24 = Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C0(v_22.f_1)) };
}
__nm_Tstrata_types_Result_f4719800::C1(__f0) => {
v_23 = __f0;
r_24 = Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_24;
} else {
t_25 = k_strata_kernel_rule_reads_setting_a002ea08_u_kafc22321();
t_26 = k_strata_kernel_rule_reads_setting_a002ea08_u_kfa6a8393();
t_27 = __nm_cat(t_26, &*{a2});
t_28 = k_strata_kernel_intent_DomainError_new_996df661_u(t_25, t_27);
r_29 = Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C1(t_28)) };
}
return r_29;
}

fn k_strata_kernel_rule_reads_setting_a002ea08_u_kafc22321__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_rule_reads_setting_a002ea08_u_kafc22321() -> Tstrata_types_ErrorKind { __nm_konst(17398300724597284380u64, "k_strata_kernel_rule_reads_setting_a002ea08_u_kafc22321", k_strata_kernel_rule_reads_setting_a002ea08_u_kafc22321__nm_init) }

fn k_strata_kernel_rule_reads_setting_a002ea08_u_kfa6a8393__nm_init() -> Arc<String> {
return Arc::new(String::from("no setting "));
}

pub fn k_strata_kernel_rule_reads_setting_a002ea08_u_kfa6a8393() -> Arc<String> { __nm_konst(10564356097357613393u64, "k_strata_kernel_rule_reads_setting_a002ea08_u_kfa6a8393", k_strata_kernel_rule_reads_setting_a002ea08_u_kfa6a8393__nm_init) }

pub fn k_strata_kernel_rule_reads_setting_a002ea08_u_l_9(mut a0: u32) -> u8 {
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut r_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
t_10 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_10) != 0 {
r_15 = 1u8;
} else {
t_11 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_11) != 0 {
r_14 = 1u8;
} else {
t_12 = k_std_char_code_b1b749bb(a0);
t_13 = Big::S(95i64);
r_14 = __nm_beq(t_12, t_13);
}
r_15 = r_14;
}
return r_15;
}

