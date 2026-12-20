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
use nmk_strata_kernel_ledger_chain::*;
use nmk_strata_kernel_ledger_cyc::*;
use nmk_strata_kernel_ledger_policy::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_schema::*;
use nmk_strata_kernel_scoped::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_ledger_transaction_leg_key_a8ff8339_u(mut a0: Arc<str>, mut a1: Big) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = __nm_bdec(a1);
t_1 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_0));
return __nm_cat(&*(a0), &*(t_1));
}

pub fn k_strata_kernel_ledger_transaction_leg_req_5228a446_u(mut a0: Tstrata_types_LedgerTransaction, mut a1: Big) -> Tstrata_types_LedgerPostingRequest {
let mut t_0: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut r_3: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_5: Big = Big::default();
let mut x_6: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut t_7: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_8: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_9: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_14: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut r_15: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
t_0 = a0.f_4.clone();
x_1 = __nm_bofu((((t_0.len() as u64)) as u128));
t_2 = __nm_ble(x_1, a1.clone());
if (t_2) != 0 {
__nm_fail("strata.kernel.ledger_transaction.leg_request", &*(Arc::<str>::from("index out of bounds")));
r_15 = r_3;
} else {
t_4 = a0.f_4.clone();
t_5 = __nm_bofu((((t_4.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_5, a1.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.leg_request", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_6 = t_4[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
t_7 = x_6.f_0.clone();
t_8 = x_6.f_1.clone();
t_9 = x_6.f_2.clone();
t_10 = a0.f_1.clone();
t_11 = k_strata_kernel_ledger_transaction_leg_key_a8ff8339_u(t_10, a1);
t_12 = a0.f_2.clone();
t_13 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_14 = x_6.f_3.clone();
r_15 = Tstrata_types_LedgerPostingRequest { f_0: t_7, f_1: t_8, f_2: t_9, f_3: t_11, f_4: t_12, f_5: t_13, f_6: t_14 };
}
return r_15;
}

pub fn k_strata_kernel_ledger_transaction_needs_cf09ba1a_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerTransaction) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Big = Big::default();
let mut t_1: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut x_3: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_4: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_5: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_11: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_14: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_0 = Big::S(0i64);
t_1 = a1.f_4.clone();
t_2 = __nm_bofu((((t_1.len() as u64)) as u128));
x_3 = k_std_array_range_b5e8a0dd_u(t_0, t_2);
t_4 = k_std_set_empty_e303dcfe();
t_5 = t_4;
t_7 = 0u64;
t_8 = (x_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.ledger_transaction.needs");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = x_3[__nm_ix(t_7)].clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_11 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_ledger_transaction_leg_req_5228a446_u(a1.clone(), t_6);
t_13 = k_strata_kernel_ledger_posting_needs_ea575041_u(a0.clone(), t_12);
t_14 = k_std_set_of_array_e6506419_u(t_11, t_13);
t_5 = k_std_set_union_14dbc0a2_u(t_10, t_5, t_14);
t_7 = (t_7).wrapping_add(1u64);
}
return k_std_set_elements_51b64cf8(t_5);
}

