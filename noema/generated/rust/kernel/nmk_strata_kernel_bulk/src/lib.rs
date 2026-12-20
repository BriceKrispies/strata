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
use nmk_strata_kernel_blocks::*;
use nmk_strata_kernel_capabilities::*;
use nmk_strata_kernel_computed_cyc::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_declared_types::*;
use nmk_strata_kernel_definitions::*;
use nmk_strata_kernel_dependencies::*;
use nmk_strata_kernel_duties::*;
use nmk_strata_kernel_erasure::*;
use nmk_strata_kernel_holds::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_ledger_chain::*;
use nmk_strata_kernel_ledger_cyc::*;
use nmk_strata_kernel_ledger_policy::*;
use nmk_strata_kernel_ledger_transaction::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_object_meta::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_retention::*;
use nmk_strata_kernel_rewrite::*;
use nmk_strata_kernel_schema::*;
use nmk_strata_kernel_scoped::*;
use nmk_strata_kernel_search::*;
use nmk_strata_kernel_settings::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_templates::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_bulk_batch_needs_dc04af91(mut a0: Tstd_Option_7beab53f) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Intent>>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_bulk_batch_needs_dc04af91_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_bulk_batch_needs_dc04af91_l_0(mut cp_9: Tstd_Option_7beab53f, mut a0: Arc<Vec<Tstrata_types_Intent>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_1: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_2: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_3: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_8: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_10: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_11: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_1 = k_std_set_empty_e303dcfe();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.bulk.batch_needs");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_transition_needs_dd0853ce_u(cp_9.clone(), t_3);
t_11 = k_std_set_of_array_e6506419_u(t_8, t_10);
t_2 = k_std_set_union_14dbc0a2_u(t_7, t_2, t_11);
t_4 = (t_4).wrapping_add(1u64);
}
return k_std_set_elements_51b64cf8(t_2);
}

pub fn k_strata_kernel_bulk_batch_needs_dc04af91_u(mut a0: Tstd_Option_7beab53f, mut a1: Arc<Vec<Tstrata_types_Intent>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_1: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_2: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_8: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_9: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_0 = k_std_set_empty_e303dcfe();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.bulk.batch_needs");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_7 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_transition_needs_dd0853ce_u(a0.clone(), t_2);
t_9 = k_std_set_of_array_e6506419_u(t_7, t_8);
t_1 = k_std_set_union_14dbc0a2_u(t_6, t_1, t_9);
t_3 = (t_3).wrapping_add(1u64);
}
return k_std_set_elements_51b64cf8(t_1);
}

